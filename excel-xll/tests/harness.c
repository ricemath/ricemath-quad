#include "xll_abi.h"
#include "ricemath_quad.h"
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <math.h>
#include <winnls.h>
#include <stringapiset.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int registrations;
static int failures;
static int frees;
static int coerce_failure;
static void check(int condition, const char *message) {
    if (!condition) { fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static void set_cell(XLOPER12 *cell, uint32_t type, double value) {
    cell->xltype = type; cell->val.num = value;
}
static int text_is(const XLOPER12 *value, const wchar_t *text) {
    size_t length = wcslen(text);
    return value->xltype == xltypeStr && value->val.str != NULL &&
           value->val.str[0] == length &&
           memcmp(value->val.str + 1, text, length * sizeof(XCHAR)) == 0;
}
/* Replay of the fixture results file through the UDF exports. */
#define REPLAY_MAX_POINTS 65536
#define REPLAY_LINE_SIZE (1U << 20)
#define REPLAY_MAX_FIELDS 16
#define REPLAY_SHOWN 10
#define SHAPE_ID_sampled 0
#define SHAPE_ID_sampled_x 1
#define SHAPE_ID_vec_x 2
#define SHAPE_ID_vec_xy 3
#define SHAPE_ID_vec_ydx 4
#define SHAPE_ID_vec_xab 5
#define SHAPE_ID_unc_xyu 6
#define SHAPE_ID_unc_xyu_work 7
#define SHAPE_ID_unc_cov 8
#define SHAPE_ID_unc_common 9
#define SHAPE_ID_unc_xyxy 10
#define SHAPE_ID_unc_peak 11

typedef struct ReplayRow { const char *name; int shape; } ReplayRow;
static const ReplayRow replay_rows[] = {
#define UDF(name, id, shape, help) {#name, SHAPE_ID_##shape},
#include "udf_list.h"
#undef UDF
};
typedef XLOPER12 *(WINAPI *ReplaySampled)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *ReplaySampledX)(XLOPER12 *, XLOPER12 *);
typedef struct ReplayCounts { int replayed; int unregistered; int single; int differences; int end_seen; } ReplayCounts;
typedef struct ReplayLine {
    const char *name; const char *x; const char *y; const char *dx; const char *code; const char *value;
} ReplayLine;

static char replay_text[REPLAY_LINE_SIZE];
static double replay_x[REPLAY_MAX_POINTS];
static double replay_y[REPLAY_MAX_POINTS];
static XLOPER12 replay_x_cells[REPLAY_MAX_POINTS];
static XLOPER12 replay_y_cells[REPLAY_MAX_POINTS];

static uint64_t bits_of(double value) {
    uint64_t bits = 0; memcpy(&bits, &value, sizeof bits); return bits;
}
static double double_of(uint64_t bits) {
    double value = 0; memcpy(&value, &bits, sizeof value); return value;
}
/* A "-" field is none; every other field is hexadecimal bits. Returns the count, or SIZE_MAX on a bad field. */
static size_t parse_list(const char *text, double *out) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; const char *position = text;
    while (*position != '\0') {
        char *end = NULL;
        unsigned long long bits = strtoull(position, &end, 16);
        if (end == position || count >= REPLAY_MAX_POINTS) { return SIZE_MAX; }
        out[count++] = double_of((uint64_t)bits);
        position = end;
        if (*position == ',') { ++position; }
    }
    return count;
}
static void make_range(XLOPER12 *range, XLOPER12 *cells, const double *values, size_t count) {
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    range->val.array.lparray = cells; range->val.array.rows = (int32_t)count; range->val.array.columns = 1;
    range->xltype = xltypeMulti;
}
static int outcome_matches(const XLOPER12 *answer, const char *code, const char *value) {
    if (strtol(code, NULL, 10) == 0) {
        return answer->xltype == xltypeNum && bits_of(answer->val.num) == (uint64_t)strtoull(value, NULL, 16);
    }
    int expected = strtol(code, NULL, 10) == 3 ? xlerrNum : xlerrValue;
    return answer->xltype == xltypeErr && answer->val.err == expected;
}
static XLOPER12 *call_udf(FARPROC address, int shape, const ReplayLine *line) {
    static XLOPER12 x_range; static XLOPER12 y_range;
    size_t y_count = parse_list(line->y, replay_y);
    if (shape >= SHAPE_ID_vec_x) { return NULL; } /* the fixtures hold no line of these functions; check_new_udfs compares them with the C library */
    if (shape == SHAPE_ID_sampled_x) {
        size_t x_count = parse_list(line->x, replay_x);
        if (x_count == SIZE_MAX || y_count == SIZE_MAX) { return NULL; }
        make_range(&x_range, replay_x_cells, replay_x, x_count); make_range(&y_range, replay_y_cells, replay_y, y_count);
        ReplaySampledX function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function);
        return function(&x_range, &y_range);
    }
    if (y_count == SIZE_MAX) { return NULL; }
    make_range(&y_range, replay_y_cells, replay_y, y_count);
    ReplaySampled function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function);
    return function(&y_range, strcmp(line->dx, "-") == 0 ? 0.0 : double_of((uint64_t)strtoull(line->dx, NULL, 16)));
}
static void replay_difference(ReplayCounts *counts, int number, const ReplayLine *line) {
    if (counts->differences < REPLAY_SHOWN) {
        fprintf(stderr, "replay difference: line %d, %s, code %s\n", number, line->name, line->code);
    }
    ++counts->differences; ++failures;
}
static void replay_one(HMODULE library, ReplayCounts *counts, int number, const ReplayLine *line) {
    const ReplayRow *row = NULL;
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
        if (strcmp(replay_rows[i].name, line->name) == 0) { row = &replay_rows[i]; }
    }
    if (row == NULL) { ++counts->unregistered; return; }
    char symbol[96];
    if (snprintf(symbol, sizeof symbol, "xll_%s", line->name) <= 0) { return; }
    FARPROC address = GetProcAddress(library, symbol);
    const XLOPER12 *answer = address == NULL ? NULL : call_udf(address, row->shape, line);
    if (answer == NULL || !outcome_matches(answer, line->code, line->value)) { replay_difference(counts, number, line); return; }
    ++counts->replayed;
}
static size_t split_fields(char *line, char **fields) {
    size_t end = strcspn(line, "\r\n");
    if (end < REPLAY_LINE_SIZE) { line[end] = '\0'; }
    size_t count = 0; char *position = line;
    for (size_t i = 0; i < REPLAY_MAX_FIELDS; ++i) { fields[i] = line + strlen(line); }
    while (count < REPLAY_MAX_FIELDS) {
        fields[count++] = position;
        char *tab = strchr(position, '\t');
        if (tab == NULL) { break; }
        *tab = '\0'; position = tab + 1;
    }
    return count;
}
/* R line: tag, precision, name, args (x|y or y|dx), code, value. S line: tag, precision, rule, spacing, xs, ys, code, value. */
static void replay_text_line(HMODULE library, ReplayCounts *counts, int number) {
    char *fields[REPLAY_MAX_FIELDS]; size_t count = split_fields(replay_text, fields);
    if (strcmp(fields[0], "END") == 0) { counts->end_seen = 1; return; }
    ReplayLine line = {0};
    if (strcmp(fields[0], "R") == 0 && count >= 6) {
        char *bar = strchr(fields[3], '|'); if (bar != NULL) { *bar = '\0'; }
        const char *second = bar == NULL ? "-" : bar + 1;
        line = (ReplayLine){fields[2], fields[3], second, second, fields[4], fields[5]};
        if (strcmp(line.name, "trapezoid_x") != 0) { line.y = fields[3]; }
    } else if (strcmp(fields[0], "S") == 0 && count >= 8) {
        line = (ReplayLine){fields[2], fields[4], fields[5], fields[3], fields[6], fields[7]};
    } else { return; }
    if (strcmp(fields[1], "f64") != 0) { ++counts->single; return; }
    replay_one(library, counts, number, &line);
}
static void replay_results(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    check(file != NULL, "results file opens");
    if (file == NULL) { return; }
    ReplayCounts counts = {0}; int number = 0;
    while (fgets(replay_text, (int)sizeof replay_text, file) != NULL) {
        ++number;
        if (strchr(replay_text, '\n') == NULL && !feof(file)) { check(0, "results line too long"); break; }
        replay_text_line(library, &counts, number);
    }
    (void)fclose(file);
    check(counts.end_seen, "results file ends with END");
    check(counts.replayed > 0, "results file has replayed lines");
    printf("replay: %d lines replayed, %d lines of functions not registered yet, %d f32 lines skipped, %d differences\n",
           counts.replayed, counts.unregistered, counts.single, counts.differences);
}
#define HARNESS_TYPES_sampled L"QQB$"
#define HARNESS_TYPES_sampled_x L"QQQ$"
#define HARNESS_TYPES_vec_x L"QQ$"
#define HARNESS_TYPES_vec_xy L"QQQ$"
#define HARNESS_TYPES_vec_ydx L"QQB$"
#define HARNESS_TYPES_vec_xab L"QQBB$"
#define HARNESS_TYPES_unc_xyu L"QQQQ$"
#define HARNESS_TYPES_unc_xyu_work L"QQQQ$"
#define HARNESS_TYPES_unc_cov L"QQQQ$"
#define HARNESS_TYPES_unc_common L"QQQQB$"
#define HARNESS_TYPES_unc_xyxy L"QQQQQ$"
#define HARNESS_TYPES_unc_peak L"QQQQBBB$"
typedef struct Expected { const wchar_t *name; const wchar_t *id; const wchar_t *types; const wchar_t *help; } Expected;
static size_t argument_count(const wchar_t *types) { return wcslen(types) - 2U; }
static const Expected expected_rows[] = {
#define UDF(name, id, shape, help) {L"xll_" WIDE(#name), L"QUAD." WIDE(#id), HARNESS_TYPES_##shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
};
#define ROW_COUNT (sizeof expected_rows / sizeof expected_rows[0])
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result,
                                             int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (function == xlGetName) {
        result->xltype = xltypeStr; result->val.str = module;
    } else if (function == xlfRegister) {
        ++registrations;
        const Expected *row = &expected_rows[registrations <= (int)ROW_COUNT ? registrations - 1 : 0];
        check(count >= 11 && (size_t)count == 10U + argument_count(row->types), "registration argument count");
        if (count >= 11) {
            check(registrations <= (int)ROW_COUNT, "registration count within rows");
            check(text_is(args[1], row->name), "export name");
            check(text_is(args[2], row->types), "thread safe type text");
            check(text_is(args[3], row->id), "Excel name");
            check(text_is(args[6], L"ricemath quad"), "category");
            check(text_is(args[9], row->help), "function help");
        }
        result->xltype = xltypeNum; result->val.num = 1;
    } else if (function == xlCoerce) {
        check(count == 2 && args[1]->val.w == xltypeMulti, "coerce multi");
        if (coerce_failure != 0) { return 1; }
        *result = *args[0];
    } else if (function == xlFree) { ++frees;
    } else if (function != xlfUnregister) { check(0, "unexpected callback"); }
    return xlretSuccess;
}
static FARPROC export_of(HMODULE library, const char *name) {
    char symbol[96];
    if (snprintf(symbol, sizeof symbol, "xll_%s", name) <= 0) { return NULL; }
    return GetProcAddress(library, symbol);
}
/* C functions with no UDF. A function that takes a callback cannot be called from a cell. */
typedef struct Exception { const char *name; const char *reason; } Exception;
static const Exception exceptions[] = {
    {"options_default", "setting helper for callers of the C library; a cell has no options struct"},
    {"gauss_legendre_order_count", "table lookup for callers of the C library; no worksheet use"},
    {"gauss_legendre_order", "table lookup for callers of the C library; no worksheet use"},
    {"pair_points", "table lookup for callers of the C library; no worksheet use"},
    {"code_name", "text lookup for callers of the C library; Excel shows its own error values"},
    {"error_kind", "status lookup for callers of the C library; Excel shows its own error values"},
    {"error_kind_name", "status lookup for callers of the C library; Excel shows its own error values"},
    {"status_name", "status lookup for callers of the C library; Excel shows its own error values"},
    {"version", "library version text; the add-in file has its own version"},
    {"epsilon_limit", "takes a list of series terms, not a sample grid; no cell shape for its struct result"},
};
static int has_exception(const char *name) {
    for (size_t i = 0; i < sizeof exceptions / sizeof exceptions[0]; ++i) {
        if (strcmp(exceptions[i].name, name) == 0 && exceptions[i].reason[0] != '\0') { return 1; }
    }
    return 0;
}
/* Reads the C header into buffer. Returns 0 when it does not open. */
static int read_header(char *header, size_t capacity) {
    FILE *file = fopen("capi/include/ricemath_quad.h", "rb");
    check(file != NULL, "C header opens");
    if (file == NULL) { return 0; }
    const size_t length = fread(header, 1, capacity - 1, file);
    (void)fclose(file);
    header[length] = '\0';
    return 1;
}
/* Copies the function name at cursor into name. Returns 0 when the declaration is skipped
 * (no end, bad length, or a _f32 form). */
static int declared_name(const char *cursor, char *name, size_t size) {
    const size_t name_length = strcspn(cursor, "(");
    if (strchr(cursor, ';') == NULL || name_length == 0 || name_length >= size) { return 0; }
    (void)memcpy(name, cursor, name_length); name[name_length] = '\0';
    return !(name_length > 4 && strcmp(name + name_length - 4, "_f32") == 0);
}
static int takes_callback(const char *cursor) {
    const char *end = strchr(cursor, ';');
    for (const char *p = cursor; p + 10 < end; ++p) {
        if (strncmp(p, "rm_quad_fn", 10) == 0) { return 1; }
    }
    return 0;
}
static int is_gap(HMODULE library, const char *hidden, const char *name) {
    if (hidden != NULL && strcmp(hidden, name) == 0) { return 1; }
    return export_of(library, name) == NULL;
}
/* Reads the declarations of the C header. Counts each function that has no UDF, has no exception and takes no callback.
 * hidden names one export to treat as absent (a copy of the folder without it); first receives the first gap. */
static int coverage_gaps(HMODULE library, const char *hidden, char *first, size_t size) {
    static char header[1U << 20];
    first[0] = '\0';
    if (read_header(header, sizeof header) == 0) { return -1; }
    int gaps = 0; int found_any = 0;
    const char *const starts[] = {"\nint32_t rm_quad_", "\nuint32_t rm_quad_", "\nconst char *rm_quad_"};
    for (size_t k = 0; k < sizeof starts / sizeof starts[0]; ++k) {
        const char *cursor = header;
        while ((cursor = strstr(cursor, starts[k])) != NULL) {
            cursor += strlen(starts[k]);
            char name[96];
            if (declared_name(cursor, name, sizeof name) == 0) { continue; }
            found_any = 1;
            if (takes_callback(cursor) || has_exception(name) || !is_gap(library, hidden, name)) { continue; }
            if (gaps == 0) { (void)snprintf(first, size, "%s", name); }
            ++gaps;
        }
    }
    check(found_any, "C header lists functions");
    return gaps;
}
static void check_coverage(HMODULE library) {
    char first[96];
    const int gaps = coverage_gaps(library, NULL, first, sizeof first);
    if (gaps != 0) { fprintf(stderr, "missing UDF row for export rm_quad_%s\n", first); }
    check(gaps == 0, "every C export has a UDF row or an exception with a reason");
    const int hidden = coverage_gaps(library, "cumulative_simpson_x", first, sizeof first);
    check(hidden == 1 && strcmp(first, "cumulative_simpson_x") == 0, "coverage test names a missing function");
}
static void check_bits(const XLOPER12 *answer, double expected, const char *message) {
    check(answer->xltype == xltypeNum && bits_of(answer->val.num) == bits_of(expected), message);
}
/* Document check of the XLL harness: the example block and the Excel ids of docs/excel-xll.md. */
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 4
#define DOC_WIDTH 160
#define DOC_TEXT_MAX 65536

static void doc_format(char *line, const char *label, const XLOPER12 *answer) {
    if (answer->xltype == xltypeNum) {
        (void)snprintf(line, DOC_WIDTH, "%s = %.12g", label, answer->val.num);
    } else if (answer->xltype == xltypeErr && answer->val.err == xlerrNum) {
        (void)snprintf(line, DOC_WIDTH, "%s = #NUM!", label);
    } else {
        (void)snprintf(line, DOC_WIDTH, "%s = unexpected result type %u", label, (unsigned)answer->xltype);
    }
}
/* Fills DOC_LINES example lines from the exported UDFs. Returns 0 when an export is missing. */
static int doc_example_lines(HMODULE library, char lines[DOC_LINES][DOC_WIDTH]) {
    ReplaySampled trapezoid = NULL; ReplaySampledX trapezoid_x = NULL; ReplaySampled simpson = NULL;
    FARPROC address = export_of(library, "trapezoid"); memcpy((void *)&trapezoid, (const void *)&address, sizeof address);
    address = export_of(library, "trapezoid_x"); memcpy((void *)&trapezoid_x, (const void *)&address, sizeof address);
    address = export_of(library, "simpson"); memcpy((void *)&simpson, (const void *)&address, sizeof address);
    if (trapezoid == NULL || trapezoid_x == NULL || simpson == NULL) { return 0; }
    const double xs[] = {0, 1, 3, 4, 6}; const double ys[] = {1, -3, 7, 2, 5};
    XLOPER12 x_cells[5] = {0}; XLOPER12 y_cells[5] = {0}; XLOPER12 x_range = {0}; XLOPER12 y_range = {0};
    make_range(&x_range, x_cells, xs, 5); make_range(&y_range, y_cells, ys, 5);
    doc_format(lines[0], "QUAD.TRAPEZOID({1;-3;7;2;5}, 0.5)", trapezoid(&y_range, 0.5));
    doc_format(lines[1], "QUAD.TRAPEZOID_X({0;1;3;4;6}, {1;-3;7;2;5})", trapezoid_x(&x_range, &y_range));
    doc_format(lines[2], "QUAD.SIMPSON({1;-3;7;2;5}, 0.5)", simpson(&y_range, 0.5));
    doc_format(lines[3], "QUAD.SIMPSON({1;-3;7;2;5}, NaN)", simpson(&y_range, NAN));
    return 1;
}
/* Returns the next line (without the newline), or NULL at the end of the text. */
static char *doc_next_line(char **cursor) {
    char *start = *cursor;
    if (start == NULL || *start == '\0') { return NULL; }
    char *end = strchr(start, '\n');
    if (end != NULL) { *end = '\0'; *cursor = end + 1; } else { *cursor = start + strlen(start); }
    size_t length = strlen(start);
    if (length > 0 && start[length - 1] == '\r') { start[length - 1] = '\0'; }
    return start;
}
static void check_docs(HMODULE library) {
    static char text[DOC_TEXT_MAX];
    FILE *file = fopen(DOC_PATH, "rb");
    check(file != NULL, "docs/excel-xll.md exists");
    if (file == NULL) { fprintf(stderr, "FAIL: cannot open %s\n", DOC_PATH); return; }
    size_t size = fread(text, 1, sizeof text - 1, file);
    (void)fclose(file);
    text[size] = '\0';
    for (size_t i = 0; i < ROW_COUNT; ++i) {
        char id[64]; size_t length = 0;
        for (const wchar_t *c = expected_rows[i].id; *c != 0 && length + 1 < sizeof id; ++c) { id[length++] = (char)*c; }
        id[length] = '\0';
        int found = strstr(text, id) != NULL;
        if (!found) { fprintf(stderr, "FAIL: %s does not name %s\n", DOC_PATH, id); }
        check(found, "document names every registered Excel id");
    }
    char lines[DOC_LINES][DOC_WIDTH];
    check(doc_example_lines(library, lines) != 0, "example exports");
    char *marker = strstr(text, DOC_MARKER);
    check(marker != NULL, "document has the example marker");
    if (marker == NULL) { return; }
    char *cursor = marker;
    (void)doc_next_line(&cursor);
    const char *fence = doc_next_line(&cursor);
    check(fence != NULL && strcmp(fence, "```text") == 0, "text block after the marker");
    if (fence == NULL) { return; }
    for (int i = 0; i < DOC_LINES; ++i) {
        const char *line = doc_next_line(&cursor);
        if (line == NULL || strcmp(line, lines[i]) != 0) {
            fprintf(stderr, "FAIL: example line %d differs\n  document: %s\n  harness:  %s\n",
                    i + 1, line == NULL ? "(missing)" : line, lines[i]);
            check(0, "example line equals the document");
            return;
        }
    }
    const char *closing = doc_next_line(&cursor);
    check(closing != NULL && strcmp(closing, "```") == 0, "example block has exactly the harness lines");
}
static void check_new_udfs(HMODULE library) {
    ReplaySampledX trapezoid_x = NULL; ReplaySampled simpson = NULL;
    FARPROC address = export_of(library, "trapezoid_x"); memcpy((void *)&trapezoid_x, (const void *)&address, sizeof address);
    address = export_of(library, "simpson"); memcpy((void *)&simpson, (const void *)&address, sizeof address);
    check(trapezoid_x != NULL && simpson != NULL, "new exports");
    if (trapezoid_x == NULL || simpson == NULL) { return; }
    const double xs[] = {0, 1, 3, 4, 6}; const double ys[] = {1, -3, 7, 2, 5};
    XLOPER12 x_cells[5] = {0}; XLOPER12 y_cells[5] = {0}; XLOPER12 x_range = {0}; XLOPER12 y_range = {0};
    make_range(&x_range, x_cells, xs, 5); make_range(&y_range, y_cells, ys, 5);
    double expected = 0;
    check(rm_quad_trapezoid_x(xs, ys, 5, &expected, NULL) == RM_QUAD_OK, "C reference trapezoid_x");
    check_bits(trapezoid_x(&x_range, &y_range), expected, "trapezoid_x equal bits");
    check(rm_quad_simpson(ys, 5, 0.5, &expected, NULL) == RM_QUAD_OK, "C reference simpson");
    check_bits(simpson(&y_range, 0.5), expected, "simpson equal bits");
    const XLOPER12 *answer = simpson(&y_range, NAN);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "simpson invalid spacing");
    y_range.val.array.rows = 4;
    answer = trapezoid_x(&x_range, &y_range);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "trapezoid_x count mismatch");
}
typedef XLOPER12 *(WINAPI *Fn1)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fn2)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fn3)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fn4)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnYDx)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnXAB)(XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *FnCommon)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnPeak)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
static FARPROC need(HMODULE library, const char *name) {
    FARPROC address = export_of(library, name);
    if (address == NULL) { fprintf(stderr, "FAIL: export %s missing\n", name); ++failures; }
    return address;
}
#define FETCH(type, variable, name) type variable = NULL; { FARPROC found = need(library, name); memcpy((void *)&(variable), (const void *)&found, sizeof found); }
static void check_vector(const XLOPER12 *answer, const double *expected, size_t count, const char *message) {
    int same = answer->xltype == xltypeMulti && (size_t)answer->val.array.rows == count && answer->val.array.columns == 1;
    for (size_t i = 0; same && i < count; ++i) {
        same = answer->val.array.lparray[i].xltype == xltypeNum && bits_of(answer->val.array.lparray[i].val.num) == bits_of(expected[i]);
    }
    check(same, message);
}
static void check_pair(const XLOPER12 *answer, const rm_quad_uncertain *expected, const char *message) {
    int same = answer->xltype == xltypeMulti && answer->val.array.rows == 1 && answer->val.array.columns == 3;
    same = same && answer->val.array.lparray[0].xltype == xltypeNum && bits_of(answer->val.array.lparray[0].val.num) == bits_of(expected->value);
    same = same && answer->val.array.lparray[1].xltype == xltypeNum && bits_of(answer->val.array.lparray[1].val.num) == bits_of(expected->uncertainty);
    same = same && answer->val.array.lparray[2].xltype == xltypeStr && answer->val.array.lparray[2].val.str[0] > 0;
    check(same, message);
}
static void check_error(const XLOPER12 *answer, int error, const char *message) {
    check(answer->xltype == xltypeErr && answer->val.err == error, message);
}
/* Each new function against the C library (equal bits), one invalid input each. */
static void check_more_udfs(HMODULE library) {
    const double xs[] = {0, 1, 3, 4, 6}; const double ys[] = {1, -3, 7, 2, 5}; const double us[] = {0.1, 0.2, 0.1, 0.3, 0.1};
    const double ws[] = {1, 2, 1, 2, 1}; const double covariance[25] = {0.01, 0, 0, 0, 0, 0, 0.04, 0, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0, 0.09, 0, 0, 0, 0, 0, 0.01};
    XLOPER12 xc[5] = {0}; XLOPER12 yc[5] = {0}; XLOPER12 uc[5] = {0}; XLOPER12 wc[5] = {0}; XLOPER12 cc[25] = {0};
    XLOPER12 xr = {0}; XLOPER12 yr = {0}; XLOPER12 ur = {0}; XLOPER12 wr = {0}; XLOPER12 cr = {0};
    make_range(&xr, xc, xs, 5); make_range(&yr, yc, ys, 5); make_range(&ur, uc, us, 5); make_range(&wr, wc, ws, 5);
    make_range(&cr, cc, covariance, 25);
    double expected[5]; double work[5]; rm_quad_uncertain pair = {0, 0}; double value = 0;
    FETCH(Fn1, weights_trapezoid_x, "weights_trapezoid_x") FETCH(Fn1, weights_simpson_x, "weights_simpson_x")
    FETCH(Fn2, cumulative_trapezoid_x, "cumulative_trapezoid_x") FETCH(Fn2, cumulative_simpson_x, "cumulative_simpson_x")
    FETCH(Fn2, simpson_x, "simpson_x") FETCH(FnYDx, cumulative_trapezoid, "cumulative_trapezoid")
    FETCH(FnXAB, weights_between, "weights_between") FETCH(Fn3, trapezoid_x_u, "trapezoid_x_u")
    FETCH(Fn3, simpson_x_u, "simpson_x_u") FETCH(Fn3, integral_u_cov, "integral_u_cov")
    FETCH(FnCommon, integral_u_with_common, "integral_u_with_common") FETCH(Fn4, trapezoid_xy_u, "trapezoid_xy_u")
    FETCH(FnPeak, peak_area_with_baseline, "peak_area_with_baseline")
    if (weights_trapezoid_x == NULL || weights_simpson_x == NULL || cumulative_trapezoid_x == NULL || cumulative_simpson_x == NULL ||
        simpson_x == NULL || cumulative_trapezoid == NULL || weights_between == NULL || trapezoid_x_u == NULL || simpson_x_u == NULL ||
        integral_u_cov == NULL || integral_u_with_common == NULL || trapezoid_xy_u == NULL || peak_area_with_baseline == NULL) { return; }
    check(rm_quad_weights_trapezoid_x(xs, 5, expected, NULL) == RM_QUAD_OK, "C reference weights_trapezoid_x");
    check_vector(weights_trapezoid_x(&xr), expected, 5, "weights_trapezoid_x equal bits");
    check(rm_quad_weights_simpson_x(xs, 5, expected, NULL) == RM_QUAD_OK, "C reference weights_simpson_x");
    check_vector(weights_simpson_x(&xr), expected, 5, "weights_simpson_x equal bits");
    check(rm_quad_cumulative_trapezoid_x(xs, ys, 5, expected, NULL) == RM_QUAD_OK, "C reference cumulative_trapezoid_x");
    check_vector(cumulative_trapezoid_x(&xr, &yr), expected, 5, "cumulative_trapezoid_x equal bits");
    check(rm_quad_cumulative_simpson_x(xs, ys, 5, expected, NULL) == RM_QUAD_OK, "C reference cumulative_simpson_x");
    check_vector(cumulative_simpson_x(&xr, &yr), expected, 5, "cumulative_simpson_x equal bits");
    check(rm_quad_cumulative_trapezoid(ys, 5, 0.5, expected, NULL) == RM_QUAD_OK, "C reference cumulative_trapezoid");
    check_vector(cumulative_trapezoid(&yr, 0.5), expected, 5, "cumulative_trapezoid equal bits");
    check(rm_quad_weights_between(xs, 5, 0.5, 4.5, expected, NULL) == RM_QUAD_OK, "C reference weights_between");
    check_vector(weights_between(&xr, 0.5, 4.5), expected, 5, "weights_between equal bits");
    check(rm_quad_simpson_x(xs, ys, 5, &value, NULL) == RM_QUAD_OK, "C reference simpson_x");
    check_bits(simpson_x(&xr, &yr), value, "simpson_x equal bits");
    check(rm_quad_trapezoid_x_u(xs, ys, us, 5, &pair, NULL) == RM_QUAD_OK, "C reference trapezoid_x_u");
    check_pair(trapezoid_x_u(&xr, &yr, &ur), &pair, "trapezoid_x_u equal bits");
    check(rm_quad_simpson_x_u(xs, ys, us, 5, work, &pair, NULL) == RM_QUAD_OK, "C reference simpson_x_u");
    check_pair(simpson_x_u(&xr, &yr, &ur), &pair, "simpson_x_u equal bits");
    check(rm_quad_integral_u_cov(ws, ys, covariance, 5, &pair, NULL) == RM_QUAD_OK, "C reference integral_u_cov");
    check_pair(integral_u_cov(&wr, &yr, &cr), &pair, "integral_u_cov equal bits");
    check(rm_quad_integral_u_with_common(ws, ys, us, 5, 0.25, &pair, NULL) == RM_QUAD_OK, "C reference integral_u_with_common");
    check_pair(integral_u_with_common(&wr, &yr, &ur, 0.25), &pair, "integral_u_with_common equal bits");
    check(rm_quad_trapezoid_xy_u(xs, us, ys, us, 5, &pair, NULL) == RM_QUAD_OK, "C reference trapezoid_xy_u");
    check_pair(trapezoid_xy_u(&xr, &ur, &yr, &ur), &pair, "trapezoid_xy_u equal bits");
    check(rm_quad_peak_area_with_baseline(xs, ys, us, 5, 1, 4, 1, &pair, NULL) == RM_QUAD_OK, "C reference peak_area_with_baseline");
    check_pair(peak_area_with_baseline(&xr, &yr, &ur, 1, 4, 1), &pair, "peak_area_with_baseline equal bits");
    /* One invalid input for each function: a count mismatch, a bad number or a bad limit gives #NUM!. */
    check_error(weights_trapezoid_x(&yr), xlerrNum,"weights_trapezoid_x count: range of y is not rising"); 
    yr.val.array.rows = 4;
    check_error(cumulative_trapezoid_x(&xr, &yr), xlerrNum, "cumulative_trapezoid_x count mismatch");
    check_error(cumulative_simpson_x(&xr, &yr), xlerrNum, "cumulative_simpson_x count mismatch");
    check_error(simpson_x(&xr, &yr), xlerrNum, "simpson_x count mismatch");
    check_error(trapezoid_x_u(&xr, &yr, &ur), xlerrNum, "trapezoid_x_u count mismatch");
    check_error(simpson_x_u(&xr, &yr, &ur), xlerrNum, "simpson_x_u count mismatch");
    check_error(integral_u_cov(&wr, &yr, &cr), xlerrNum, "integral_u_cov count mismatch");
    check_error(integral_u_with_common(&wr, &yr, &ur, 0.25), xlerrNum, "integral_u_with_common count mismatch");
    check_error(trapezoid_xy_u(&xr, &ur, &yr, &ur), xlerrNum, "trapezoid_xy_u count mismatch");
    yr.val.array.rows = 5;
    check_error(cumulative_trapezoid(&yr, NAN), xlerrNum, "cumulative_trapezoid invalid spacing");
    check_error(weights_between(&xr, NAN, 1), xlerrNum, "weights_between invalid limit");
    check_error(integral_u_with_common(&wr, &yr, &ur, -1), xlerrNum, "integral_u_with_common negative uncertainty");
    check_error(peak_area_with_baseline(&xr, &yr, &ur, 1.5, 4, 1), xlerrNum, "peak_area_with_baseline fractional index");
    check_error(peak_area_with_baseline(&xr, &yr, &ur, 4, 1, 1), xlerrNum, "peak_area_with_baseline reversed indexes");
    cr.val.array.rows = 24;
    check_error(integral_u_cov(&wr, &yr, &cr), xlerrNum, "integral_u_cov covariance count");
}
int main(int argc, char **argv) {
    check(argc >= 2, "XLL path required");
    if (argc < 2) { return 1; }
    wchar_t path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    check(library != NULL, "load XLL");
    if (library == NULL) { return 1; }
    int (WINAPI *open_addin)(void) = NULL;
    int (WINAPI *close_addin)(void) = NULL;
    XLOPER12 *(WINAPI *trapezoid)(XLOPER12 *, double) = NULL;
#define LOAD(target, name) do { FARPROC address = GetProcAddress(library, name); memcpy((void *)&(target), (const void *)&address, sizeof(target)); } while (0)
    LOAD(open_addin, "xlAutoOpen"); LOAD(close_addin, "xlAutoClose"); LOAD(trapezoid, "xll_trapezoid");
#undef LOAD
    check(open_addin != NULL && close_addin != NULL && trapezoid != NULL, "exports");
    if (open_addin == NULL || close_addin == NULL || trapezoid == NULL) { return 1; }
    check(open_addin() == 1 && registrations == (int)ROW_COUNT, "register every row once");
    XLOPER12 cells[4] = {0};
    const double samples[] = {1, -3, 7, 2};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = samples[i]; }
    XLOPER12 input = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    double expected = 0;
    check(rm_quad_trapezoid(samples, 4, 0.25, &expected, NULL) == RM_QUAD_OK, "C reference");
    const XLOPER12 *answer = trapezoid(&input, 0.25);
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &answer->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(answer->xltype == xltypeNum && actual_bits == expected_bits, "row-major equal bits");
    answer = trapezoid(&input, NAN);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "C invalid spacing");
    set_cell(&cells[3], xltypeNum, INFINITY); answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "C invalid sample");
    set_cell(&cells[3], xltypeNum, samples[3]);
    input.val.array.rows = 0;
    answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "empty samples");
    input.val.array.rows = 2; set_cell(&cells[3], xltypeStr, 0);
    answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "nonnumeric cell");
    coerce_failure = 1; answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "coerce failure");
    check(frees == 6, "free module name and each coerced array");
    coerce_failure = 0;
    check_coverage(library);
    check_new_udfs(library);
    check_more_udfs(library);
    check_docs(library);
    check(argc >= 3, "results file path required");
    if (argc >= 3) { replay_results(library, argv[2]); }
    check(close_addin() == 1, "close");
    check(FreeLibrary(library) != 0, "unload");
    printf("XLL harness: %d failures, %d registration(s)\n", failures, registrations);
    return failures != 0;
}

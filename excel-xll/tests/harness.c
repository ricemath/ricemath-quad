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
typedef struct Expected { const wchar_t *name; const wchar_t *id; const wchar_t *types; const wchar_t *help; } Expected;
static const Expected expected_rows[] = {
#define UDF(name, id, shape, help) {L"xll_" WIDE(#name), L"QUAD." WIDE(#id), HARNESS_TYPES_##shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
};
#define ROW_COUNT (sizeof expected_rows / sizeof expected_rows[0])
/* Exports of the C header in scope for this part (sampled data, no callback); each needs a UDF row. */
static const char *const in_scope[] = {"trapezoid", "trapezoid_x", "simpson"};
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result,
                                             int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (function == xlGetName) {
        result->xltype = xltypeStr; result->val.str = module;
    } else if (function == xlfRegister) {
        ++registrations;
        check(count == 12, "registration argument count");
        if (count == 12) {
            check(registrations <= (int)ROW_COUNT, "registration count within rows");
            const Expected *row = &expected_rows[registrations <= (int)ROW_COUNT ? registrations - 1 : 0];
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
static void check_coverage(HMODULE library) {
    for (size_t i = 0; i < sizeof in_scope / sizeof in_scope[0]; ++i) {
        int found = export_of(library, in_scope[i]) != NULL;
        if (!found) { fprintf(stderr, "missing UDF row for export rm_quad_%s\n", in_scope[i]); }
        check(found, "every C export in scope has a UDF row");
    }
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
    check_docs(library);
    check(argc >= 3, "results file path required");
    if (argc >= 3) { replay_results(library, argv[2]); }
    check(close_addin() == 1, "close");
    check(FreeLibrary(library) != 0, "unload");
    printf("XLL harness: %d failures, %d registration(s)\n", failures, registrations);
    return failures != 0;
}

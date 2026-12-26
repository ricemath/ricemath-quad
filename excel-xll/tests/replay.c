/* Replay of the fixture results file through the UDF exports.
 * Included by harness.c after check(); it uses check(), failures and the XLL ABI types. */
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
    line[strcspn(line, "\r\n")] = '\0';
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

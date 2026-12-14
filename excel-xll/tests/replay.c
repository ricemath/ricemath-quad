/* Replay of the fixture results file through the UDFs of the loaded XLL.
 * Included by harness.c (the gate compiles that one file); it uses check().
 * R lines (replay output) and S lines (sampled rules) give the same data:
 * hex bits of f64 values; a '-' field means none and is never hex.
 */
#define REPLAY_MAX_DIFFERENCES 10
typedef struct ReplayUdf {
    const char *label; int paired;
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *);
} ReplayUdf;
typedef struct ReplayCounts { size_t lines; size_t replayed; size_t skipped; size_t differences; } ReplayCounts;

static ReplayUdf replay_udfs[16];
static size_t replay_udf_count;

static void replay_load(HMODULE library) {
#define UDF(name, id, shape, help) \
    { FARPROC address = GetProcAddress(library, "xll_" #name); \
      ReplayUdf *row = &replay_udfs[replay_udf_count++]; \
      row->label = #name; row->paired = (strcmp(#shape, "paired") == 0); \
      memcpy((void *)&row->call, (const void *)&address, sizeof row->call); \
      check(row->call != NULL, "UDF export " #name); }
#include "udf_list.h"
#undef UDF
}
static const ReplayUdf *replay_find(const char *name) {
    for (size_t i = 0; i < replay_udf_count; ++i) {
        if (strcmp(replay_udfs[i].label, name) == 0) { return &replay_udfs[i]; }
    }
    return NULL;
}
static char *replay_line(FILE *file) {
    size_t size = 4096; size_t used = 0;
    char *text = malloc(size);
    while (text != NULL) {
        if (fgets(text + used, (int)(size - used), file) == NULL) {
            if (used == 0) { free(text); return NULL; }
            break;
        }
        used += strlen(text + used);
        if (used > 0 && text[used - 1] == '\n') { break; }
        size *= 2; char *grown = realloc(text, size);
        if (grown == NULL) { free(text); return NULL; }
        text = grown;
    }
    while (used > 0 && (text[used - 1] == '\n' || text[used - 1] == '\r')) { text[--used] = 0; }
    return text;
}
/* Split in place at the separator; returns the number of fields. */
static size_t replay_split(char *text, char separator, char **fields, size_t limit) {
    size_t count = 0;
    while (count < limit) {
        fields[count++] = text;
        char *next = strchr(text, separator);
        if (next == NULL) { break; }
        *next = 0; text = next + 1;
    }
    return count;
}
static double replay_double(const char *hex) {
    uint64_t bits = strtoull(hex, NULL, 16); double value = 0;
    memcpy(&value, &bits, sizeof value); return value;
}
/* A list is comma separated hex bits; "-" is empty. Fills one-column cells. */
static XLOPER12 replay_list(char *text, XLOPER12 **cells) {
    size_t count = (strcmp(text, "-") == 0) ? 0 : 1;
    for (const char *p = text; count != 0 && *p != 0; ++p) { count += (*p == ','); }
    *cells = calloc(count + 1, sizeof **cells);
    char *rest = text;
    for (size_t i = 0; i < count && *cells != NULL; ++i) {
        char *comma = strchr(rest, ',');
        if (comma != NULL) { *comma = 0; }
        (*cells)[i].xltype = xltypeNum; (*cells)[i].val.num = replay_double(rest);
        rest = (comma != NULL) ? comma + 1 : rest;
    }
    XLOPER12 multi = {.val.array = {*cells, (int32_t)count, 1}, .xltype = xltypeMulti};
    return multi;
}
static void replay_note(ReplayCounts *counts, const char *name, const char *what) {
    if (counts->differences < REPLAY_MAX_DIFFERENCES) { fprintf(stderr, "DIFF: %s: %s\n", name, what); }
    ++counts->differences;
}
/* args: for paired x list and y list; else y list and dx. */
static void replay_row(ReplayCounts *counts, const ReplayUdf *udf, char *first, char *second, int32_t code, const char *value) {
    XLOPER12 *cells_a = NULL; XLOPER12 *cells_b = NULL;
    XLOPER12 a = replay_list(first, &cells_a); XLOPER12 b = {0};
    XLOPER12 *answer = NULL;
    if (udf->paired) {
        b = replay_list(second, &cells_b);
        answer = udf->call(&a, &b);
    } else {
        XLOPER12 *(WINAPI *with_dx)(XLOPER12 *, double) = NULL;
        memcpy((void *)&with_dx, (const void *)&udf->call, sizeof with_dx);
        answer = with_dx(&a, replay_double(second));
    }
    if (code == 0) {
        uint64_t got = 0; uint64_t want = strtoull(value, NULL, 16);
        if (answer->xltype == xltypeNum) { memcpy(&got, &answer->val.num, sizeof got); }
        if (answer->xltype != xltypeNum || got != want) { replay_note(counts, udf->label, "bits differ"); }
    } else {
        int expected = (rm_quad_error_kind(code) == RM_QUAD_INVALID_INPUT) ? xlerrNum : xlerrValue;
        if (answer->xltype != xltypeErr || answer->val.err != expected) { replay_note(counts, udf->label, "error differs"); }
    }
    ++counts->replayed;
    free(cells_a); free(cells_b);
}
static void replay_file(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    check(file != NULL, "results file readable");
    if (file == NULL) { return; }
    replay_load(library);
    ReplayCounts counts = {0};
    char *line = NULL;
    while ((line = replay_line(file)) != NULL) {
        char *f[16]; size_t n = replay_split(line, '\t', f, 16);
        ++counts.lines;
        const ReplayUdf *udf = NULL;
        if (n >= 6 && strcmp(f[0], "R") == 0 && strcmp(f[1], "f64") == 0) {
            udf = replay_find(f[2]);
            char *lists[2]; char *rest = f[3];
            if (udf != NULL && replay_split(rest, '|', lists, 2) == 2) {
                replay_row(&counts, udf, lists[0], lists[1], (int32_t)strtol(f[4], NULL, 10), f[5]);
                free(line); continue;
            }
        } else if (n >= 8 && strcmp(f[0], "S") == 0 && strcmp(f[1], "f64") == 0) {
            udf = replay_find(f[2]);
            if (udf != NULL) {
                if (udf->paired) { replay_row(&counts, udf, f[4], f[5], (int32_t)strtol(f[6], NULL, 10), f[7]); }
                else { replay_row(&counts, udf, f[5], f[3], (int32_t)strtol(f[6], NULL, 10), f[7]); }
                free(line); continue;
            }
        }
        if (n >= 3 && (strcmp(f[0], "R") == 0 || strcmp(f[0], "S") == 0)) { ++counts.skipped; }
        free(line);
    }
    (void)fclose(file);
    printf("replay: %llu lines, %llu replayed, %llu of unregistered functions, %llu differences\n",
           (unsigned long long)counts.lines, (unsigned long long)counts.replayed,
           (unsigned long long)counts.skipped, (unsigned long long)counts.differences);
    check(counts.replayed > 0, "replay: some line replayed");
    check(counts.differences == 0, "replay: same bits or mapped error");
}
/* Every f64 sampled export of the header (first argument y or x) has a UDF row. */
static void replay_exports(const char *header_path) {
    FILE *file = fopen(header_path, "r");
    check(file != NULL, "header readable");
    if (file == NULL) { return; }
    char *line = NULL;
    while ((line = replay_line(file)) != NULL) {
        char *start = strstr(line, "int32_t rm_quad_");
        char *open = (start != NULL) ? strchr(start, '(') : NULL;
        if (open != NULL && strncmp(open, "(const double *y", 16) != 0 && strncmp(open, "(const double *x", 16) != 0) { open = NULL; }
        if (open != NULL) {
            *open = 0; const char *name = start + strlen("int32_t rm_quad_");
            if (replay_find(name) == NULL && strstr(name, "_f32") == NULL) {
                fprintf(stderr, "FAIL: C export without UDF row: rm_quad_%s\n", name); ++failures;
            }
        }
        free(line);
    }
    (void)fclose(file);
}

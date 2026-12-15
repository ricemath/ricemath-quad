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

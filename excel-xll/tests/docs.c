/* Included by harness.c so the gate builds and lints the document check. */
static int docs_line(FILE *document, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, document) == NULL) { return 0; }
    size_t end = strcspn(line, "\r\n");
    if (end >= capacity) { return 0; }
    line[end] = '\0';
    return 1;
}
static int docs_compare(FILE *document, const char *actual, unsigned number) {
    char expected[512] = {0};
    if (!docs_line(document, expected, sizeof(expected)) || strcmp(expected, actual) != 0) {
        fprintf(stderr, "XLL document example line %u: document [%s], harness [%s]\n", number, expected, actual);
        return 0;
    }
    return 1;
}
static int docs_example(HMODULE library, FILE *document) {
    XLOPER12 range = {0};
    XLOPER12 cells[3] = {0};
    const double vector[] = {1, 2, 3};
    char lines[4][512] = {{0}};
    replay_range(&range, cells, 3, vector);
    union {
        FARPROC raw;
        XLOPER12 *(WINAPI *norm)(XLOPER12 *);
        XLOPER12 *(WINAPI *weight)(double, double);
        XLOPER12 *(WINAPI *hill)(double, double, double, double);
    } entry;
    entry.raw = GetProcAddress(library, "xll_norm");
    if (entry.raw == NULL) { return 0; }
    const XLOPER12 *answer = entry.norm(&range);
    if (answer == NULL || answer->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[0], sizeof(lines[0]), "NBODY.NORM({1,2,3}) = %.12g", answer->val.num);
    entry.raw = GetProcAddress(library, "xll_changeover_weight");
    if (entry.raw == NULL) { return 0; }
    answer = entry.weight(0.5, 2);
    if (answer == NULL || answer->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[1], sizeof(lines[1]), "NBODY.CHANGEOVER_WEIGHT(0.5,2) = %.12g", answer->val.num);
    entry.raw = GetProcAddress(library, "xll_hill_radius");
    if (entry.raw == NULL) { return 0; }
    answer = entry.hill(1, 0.1, 0.001, 1);
    if (answer == NULL || answer->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[2], sizeof(lines[2]), "NBODY.HILL_RADIUS(1,0.1,0.001,1) = %.12g", answer->val.num);
    answer = entry.hill(1, 1, 0.001, 1);
    if (answer == NULL || answer->xltype != xltypeErr || answer->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], sizeof(lines[3]), "NBODY.HILL_RADIUS(1,1,0.001,1) = #NUM!");
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    for (unsigned i = 0; i < 4; ++i) { if (!docs_compare(document, lines[i], i + 1)) { return 0; } }
    return docs_compare(document, "```", 5);
}
/* Given the document, when the Wine harness runs, then every registered ID and
 * the exact exported example output must occur in their documented blocks. */
static int docs_check(HMODULE library) {
    const char *path = "../../docs/excel-xll.md";
    FILE *document = fopen(path, "r");
    if (document == NULL) { fprintf(stderr, "XLL document missing: %s\n", path); return 0; }
    unsigned found[sizeof(names) / sizeof(*names)] = {0};
    char line[2048];
    int marker = 0;
    while (docs_line(document, line, sizeof(line))) {
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { marker = 1; break; }
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            char prefix[128];
            (void)snprintf(prefix, sizeof(prefix), "| `%s` |", names[i]);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++found[i]; }
        }
    }
    int passed = marker;
    if (!marker) { fprintf(stderr, "XLL document: missing example marker\n"); }
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        if (found[i] != 1) { fprintf(stderr, "XLL document: %s has %u function rows, expected 1\n", names[i], found[i]); passed = 0; }
    }
    if (passed) { passed = docs_compare(document, "```text", 0) && docs_example(library, document); }
    if (fclose(document) != 0) { return 0; }
    return passed;
}

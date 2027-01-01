/* Metadata replay uses the registered formula names from the numerical replay file. */
#include "ricemath_teos10_bulk.h"
static void test_metadata_id(HMODULE module, const char *name) {
    typedef XLOPER12 *(WINAPI *Lookup)(const XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Count)(double);
    Lookup lookup = NULL; Count inputs = NULL; Count outputs = NULL;
    FARPROC symbol = GetProcAddress(module, "xll_bulk_function_id");
    memcpy((void *)&lookup, (const void *)&symbol, sizeof lookup);
    symbol = GetProcAddress(module, "xll_bulk_input_count");
    memcpy((void *)&inputs, (const void *)&symbol, sizeof inputs);
    symbol = GetProcAddress(module, "xll_bulk_output_count");
    memcpy((void *)&outputs, (const void *)&symbol, sizeof outputs);
    check(lookup != NULL && inputs != NULL && outputs != NULL, "metadata exports");
    if (lookup == NULL || inputs == NULL || outputs == NULL) { return; }
    XLOPER12 text = {0}; XCHAR buffer[256]; xll_text(&text, buffer, name);
    const int64_t id = rm_teos10_bulk_function_id(name);
    value_check(lookup(&text), (double)id);
    if (id >= 0) {
        value_check(inputs((double)id), (double)rm_teos10_bulk_input_count((uint32_t)id));
        value_check(outputs((double)id), (double)rm_teos10_bulk_output_count((uint32_t)id));
    }
}
static void test_metadata_invalid(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Lookup)(const XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Count)(double);
    Lookup lookup = NULL; FARPROC symbol = GetProcAddress(module, "xll_bulk_function_id");
    memcpy((void *)&lookup, (const void *)&symbol, sizeof lookup);
    if (lookup != NULL) {
        XLOPER12 value = {0};
        error_check(lookup(NULL)); error_check(lookup(&value));
        XCHAR bad_names[][2] = {{1, 0}, {1, 0x100}, {256, 0}};
        value.xltype = xltypeStr;
        for (size_t i = 0; i < sizeof bad_names / sizeof bad_names[0]; ++i) {
            value.val.str = bad_names[i]; error_check(lookup(&value));
        }
        value.val.str = NULL; error_check(lookup(&value));
    }
    const char *const names[] = {"xll_bulk_input_count", "xll_bulk_output_count"};
    const double bad[] = {-1, 0.5, NAN, INFINITY, 4294967296.0};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        Count call = NULL; symbol = GetProcAddress(module, names[i]);
        memcpy((void *)&call, (const void *)&symbol, sizeof call);
        if (call == NULL) { continue; }
        for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) { error_check(call(bad[j])); }
        value_check(call((double)UINT32_MAX), -1);
    }
    test_metadata_id(module, "rho_t"); test_metadata_id(module, "ct_first_derivatives");
    char longest[256]; memset(longest, 'x', sizeof longest - 1); longest[255] = '\0';
    test_metadata_id(module, longest);
    test_metadata_id(module, ""); test_metadata_id(module, "unknown_formula");
}
static void test_metadata(HMODULE module, const char *path) {
    typedef XLOPER12 *(WINAPI *Zero)(void);
    const char *const names[] = {"xll_version", "xll_bulk_stats_size"};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        Zero call = NULL; FARPROC symbol = GetProcAddress(module, names[i]);
        memcpy((void *)&call, (const void *)&symbol, sizeof call);
        check(call != NULL, names[i]);
        if (call == NULL) { continue; }
        if (i == 0) { check(equal_text(call(), rm_teos10_version()), "version C text"); }
        else { value_check(call(), (double)rm_teos10_bulk_stats_size()); }
    }
    FILE *file = fopen(path, "r"); check(file != NULL, "metadata replay file");
    if (file == NULL) { return; }
    char line[4096]; int matched = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[8];
        if (line[0] == '#' || split_tabs(line, fields) != 8 || strcmp(fields[0], "R") != 0 || strcmp(fields[1], "f64") != 0) { continue; }
        test_metadata_id(module, fields[2]); ++matched;
    }
    check(ferror(file) == 0 && matched > 0, "metadata replay rows");
    (void)fclose(file); test_metadata_invalid(module);
    printf("metadata replay: %d names; version, size and invalid inputs checked\n", matched);
}

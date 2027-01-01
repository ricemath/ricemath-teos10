/* Check the guide against exported UDF results and the registration catalogue. */
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include "xll_abi.h"

struct docs_example { char text[160]; };

static int docs_examples(HMODULE module, struct docs_example output[4]) {
    typedef XLOPER12 *(WINAPI *Example)(double, double, double);
    static const struct { const char *proc; const char *formula; double sa; } cases[] = {
        {"xll_rho_t", "TEOS10.RHO_T(35,10,1000)", 35},
        {"xll_ct_from_t", "TEOS10.CT_FROM_T(35,10,1000)", 35},
        {"xll_enthalpy_t", "TEOS10.ENTHALPY_T(35,10,1000)", 35},
        {"xll_rho_t", "TEOS10.RHO_T(-1,10,1000)", -1}
    };
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
        Example call = NULL;
        FARPROC entry = GetProcAddress(module, cases[i].proc);
        memcpy((void *)&call, (const void *)&entry, sizeof call);
        if (call == NULL) { fprintf(stderr, "FAIL docs: missing %s\n", cases[i].proc); return 1; }
        const XLOPER12 *value = call(cases[i].sa, 10, 1000);
        if (value == NULL) { return 1; }
        if (i < 3 && value->xltype == xltypeNum) {
            (void)snprintf(output[i].text, sizeof output[i].text, "%s = %.12g", cases[i].formula, value->val.num);
        } else if (i == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            (void)snprintf(output[i].text, sizeof output[i].text, "%s = #NUM!", cases[i].formula);
        } else { fprintf(stderr, "FAIL docs: unexpected result for %s\n", cases[i].formula); return 1; }
        puts(output[i].text);
    }
    return 0;
}

static int docs_line(FILE *file, char line[1024]) {
    if (fgets(line, 1024, file) == NULL) { line[0] = '\0'; return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}

static int docs_output(FILE *file, const struct docs_example output[4]) {
    char line[1024];
    const char *marker = "<!-- expected output of the XLL harness example -->";
    while (docs_line(file, line)) { if (strcmp(line, marker) == 0) { break; } }
    if (strcmp(line, marker) != 0 || !docs_line(file, line) || strcmp(line, "```text") != 0) {
        fprintf(stderr, "FAIL docs: missing example marker or text block\n"); return 1;
    }
    for (size_t i = 0; i < 4; ++i) {
        if (!docs_line(file, line) || strcmp(line, output[i].text) != 0) {
            fprintf(stderr, "FAIL docs example line %u: guide: %s\nharness: %s\n",
                    (unsigned int)(i + 1), line, output[i].text); return 1;
        }
    }
    if (!docs_line(file, line) || strcmp(line, "```") != 0) {
        fprintf(stderr, "FAIL docs: expected closing fence, got: %s\n", line); return 1;
    }
    return 0;
}

static int docs_names(FILE *file) {
#define UDF(fn, id, shape, help) "| `TEOS10." #id "` |",
    static const char *const names[] = {
#include "udf_list.h"
#define META(fn, id, type, args, help) "| `TEOS10." #id "` |",
#include "metadata_list.h"
#undef META
#define UDFU(fn, id, nout, nint, type, args, params, call, check, sample, help) "| `TEOS10." #id "` |",
#include "udf_list_u.h"
    };
#undef UDF
#undef UDFU
    char line[1024];
    unsigned char seen[sizeof names / sizeof names[0]] = {0};
    if (fseek(file, 0, SEEK_SET) != 0) { return 1; }
    while (docs_line(file, line)) {
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            if (strncmp(line, names[i], strlen(names[i])) == 0) { seen[i] = 1; }
        }
    }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (seen[i] == 0) { fprintf(stderr, "FAIL docs: missing function row %s\n", names[i]); return 1; }
    }
    return 0;
}

static int xll_docs(HMODULE module) {
    struct docs_example output[4] = {0};
    if (docs_examples(module, output) != 0) { return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "FAIL docs: cannot open docs/excel-xll.md\n"); return 1; }
    const int failed = docs_output(file, output) | docs_names(file);
    const int read_error = ferror(file);
    const int close_error = fclose(file);
    return failed != 0 || read_error != 0 || close_error != 0;
}

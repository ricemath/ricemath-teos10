/* Replay f64 result rows through registered XLL exports. Unregistered names are counted. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_teos10.h" // IWYU pragma: keep
#define UDF(fn, id, shape, help) #fn,
static const char *const replay_names[] = {
#include "udf_list.h"
};
#undef UDF
#define UDF(fn, id, shape, help) TYPE_##shape,
static const char *const replay_types[] = {
#include "udf_list.h"
};
#undef UDF
struct replay_tally {
    int matched;
    int skipped;
    int f32_rows;
    int differences;
    int skipped_used;
    char skipped_names[16][48];
    char diff_text[10][160];
};
static int hex_digit(unsigned char text) {
    if (text >= '0' && text <= '9') { return (int)text - '0'; }
    if (text >= 'a' && text <= 'f') { return (int)text - 'a' + 10; }
    if (text >= 'A' && text <= 'F') { return (int)text - 'A' + 10; }
    return -1;
}
static int parse_token(const char *text, size_t length, double *out) {
    uint64_t bits = 0;
    if (length == 1 && text[0] == '-') { return 0; }
    if (length != 16) { return -1; }
    for (size_t i = 0; i < 16; ++i) {
        const int digit = hex_digit((unsigned char)text[i]);
        if (digit < 0) { return -1; }
        bits = (bits << 4) | (uint64_t)digit;
    }
    memcpy(out, &bits, sizeof bits);
    return 1;
}
static int parse_list(const char *text, double *out, int capacity) {
    const char *start = text;
    int count = 0;
    if (text[0] == '-' && text[1] == '\0') { return 0; }
    for (const char *cursor = text;; ++cursor) {
        if (*cursor != ',' && *cursor != '\0') { continue; }
        if (count >= capacity || parse_token(start, (size_t)(cursor - start), &out[count]) != 1) { return -1; }
        count += 1;
        if (*cursor == '\0') { return count; }
        start = cursor + 1;
    }
}
static int parse_code(const char *text, int32_t *code) {
    int64_t value = 0;
    if (text[0] == '\0') { return -1; }
    for (const char *cursor = text; *cursor != '\0'; ++cursor) {
        if (*cursor < '0' || *cursor > '9' || value > 214748364) { return -1; }
        value = value * 10 + (int64_t)(*cursor - '0');
        if (value > INT32_MAX) { return -1; }
    }
    *code = (int32_t)value;
    return 0;
}
static int split_tabs(char *line, char **fields) {
    int count = 1;
    fields[0] = line;
    for (char *cursor = line; *cursor != '\0'; ++cursor) {
        if (*cursor == '\n' || *cursor == '\r') { *cursor = '\0'; break; }
        if (*cursor != '\t') { continue; }
        if (count == 8) { return -1; }
        *cursor = '\0';
        fields[count] = cursor + 1;
        count += 1;
    }
    return count;
}
static int type_nargs(const char *type) {
    const size_t length = strlen(type);
    if (length < 3 || type[0] != 'Q' || type[length - 1] != '$') { return -1; }
    for (size_t i = 1; i + 1 < length; ++i) {
        if (type[i] != 'B') { return -1; }
    }
    return (int)(length - 2);
}
static int replay_index(const char *name) {
    const size_t count = sizeof replay_names / sizeof replay_names[0];
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(replay_names[i], name) == 0) { return (int)i; }
    }
    return -1;
}
static void replay_note(struct replay_tally *tally, const char *text) {
    if (tally->differences < 10) {
        snprintf(tally->diff_text[tally->differences], sizeof tally->diff_text[0], "%s", text);
    }
    tally->differences += 1;
}
static void replay_fail(struct replay_tally *tally, const char *name, const char *row, const char *reason) {
    char text[160];
    snprintf(text, sizeof text, "%s %s: %s", name, row, reason);
    replay_note(tally, text);
}
static void replay_remember(struct replay_tally *tally, const char *name) {
    tally->skipped += 1;
    for (int i = 0; i < tally->skipped_used; ++i) {
        if (strcmp(tally->skipped_names[i], name) == 0) { return; }
    }
    if (tally->skipped_used < 16) {
        snprintf(tally->skipped_names[tally->skipped_used], sizeof tally->skipped_names[0], "%s", name);
        tally->skipped_used += 1;
    }
}
static int bits_equal(double left, double right) {
    uint64_t actual = 0;
    uint64_t expected = 0;
    memcpy(&actual, &left, sizeof actual);
    memcpy(&expected, &right, sizeof expected);
    return actual == expected;
}
static int excel_error(int32_t code) {
    const int32_t kind = rm_teos10_error_kind(code);
    if (kind == RM_TEOS10_INVALID_INPUT || kind == RM_TEOS10_NO_VALUE) { return xlerrNum; }
    return xlerrValue;
}
static int replay_matches(const XLOPER12 *value, int32_t code, const double *expected, int count) {
    const uint32_t owned = (uint32_t)xlbitDLLFree | (uint32_t)xlbitXLFree;
    if (value == NULL || (value->xltype & owned) != 0) { return 0; }
    if (code != 0) { return value->xltype == (uint32_t)xltypeErr && value->val.err == excel_error(code); }
    if (count == 1) { return value->xltype == (uint32_t)xltypeNum && bits_equal(value->val.num, expected[0]); }
    if (value->xltype != (uint32_t)xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != count ||
        value->val.array.lparray == NULL) {
        return 0;
    }
    for (int i = 0; i < count; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != (uint32_t)xltypeNum || !bits_equal(cell->val.num, expected[i])) {
            return 0;
        }
    }
    return 1;
}
typedef XLOPER12 *(WINAPI *Replay1)(double);
typedef XLOPER12 *(WINAPI *Replay2)(double, double);
typedef XLOPER12 *(WINAPI *Replay3)(double, double, double);
typedef XLOPER12 *(WINAPI *Replay4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Replay6)(double, double, double, double, double, double);
static XLOPER12 *replay_invoke(FARPROC symbol, const double *args, int nargs) {
    if (symbol == NULL) { return NULL; }
    if (nargs == 1) { Replay1 call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call(args[0]); }
    if (nargs == 2) { Replay2 call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call(args[0], args[1]); }
    if (nargs == 3) { Replay3 call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call(args[0], args[1], args[2]); }
    if (nargs == 4) { Replay4 call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call(args[0], args[1], args[2], args[3]); }
    if (nargs == 6) {
        Replay6 call = NULL; memcpy((void *)&call, (const void *)&symbol, sizeof call);
        return call(args[0], args[1], args[2], args[3], args[4], args[5]);
    }
    return NULL;
}
static void replay_row(struct replay_tally *tally, FARPROC *symbols, char *line) {
    char *fields[8] = {0};
    const int columns = split_tabs(line, fields);
    double args[8] = {0};
    double outs[4] = {0};
    int32_t code = 0;
    int index;
    int nargs;
    int got;
    int out_count;
    if (columns < 1 || strcmp(fields[0], "R") != 0) { return; }
    if (columns != 8) { replay_note(tally, "R line column count"); return; }
    if (strcmp(fields[1], "f32") == 0) { tally->f32_rows += 1; return; }
    if (strcmp(fields[1], "f64") != 0) { replay_fail(tally, fields[2], fields[3], "precision"); return; }
    index = replay_index(fields[2]);
    if (index < 0) { replay_remember(tally, fields[2]); return; }
    nargs = type_nargs(replay_types[index]);
    got = parse_list(fields[4], args, 8);
    if (symbols[index] == NULL) { replay_fail(tally, fields[2], fields[3], "missing export"); return; }
    if (got < 0 || got != nargs || parse_code(fields[5], &code) != 0) {
        replay_fail(tally, fields[2], fields[3], "arguments"); return;
    }
    out_count = parse_list(fields[6], outs, 4);
    if (out_count < 0 || (code == 0) != (out_count > 0)) { replay_fail(tally, fields[2], fields[3], "results"); return; }
    if (!replay_matches(replay_invoke(symbols[index], args, nargs), code, outs, out_count)) {
        replay_fail(tally, fields[2], fields[3], code == 0 ? "bits" : "excel error"); return;
    }
    tally->matched += 1;
}
static void replay_report(const struct replay_tally *tally) {
    const int shown = tally->differences < 10 ? tally->differences : 10;
    printf("replay: %d f64 matched, %d f64 unregistered, %d f32 skipped, %d differences\n",
           tally->matched, tally->skipped, tally->f32_rows, tally->differences);
    for (int i = 0; i < tally->skipped_used; ++i) { printf("replay unregistered: %s\n", tally->skipped_names[i]); }
    for (int i = 0; i < shown; ++i) { fprintf(stderr, "FAIL replay: %s\n", tally->diff_text[i]); }
}
static void replay_line(struct replay_tally *tally, FARPROC *symbols, char *line, int *total, int32_t *end) {
    if (strncmp(line, "END ", 4) == 0) {
        line[strcspn(line, "\r\n")] = '\0';
        if (*end != -1 || parse_code(line + 4, end) != 0) { replay_note(tally, "invalid END"); }
        return;
    }
    if (*end != -1) { replay_note(tally, "row after END"); }
    if (strncmp(line, "R\t", 2) == 0) { ++*total; }
    replay_row(tally, symbols, line);
}
static int xll_replay(HMODULE module, const char *path) {
    struct replay_tally tally = {0};
    FARPROC symbols[64] = {0};
    FILE *file;
    char line[512];
    int total = 0; int32_t end = -1;
    const size_t count = sizeof replay_names / sizeof replay_names[0];
    _Static_assert(sizeof replay_names / sizeof replay_names[0] <= 64, "replay table");
    _Static_assert(sizeof replay_names / sizeof replay_names[0] == sizeof replay_types / sizeof replay_types[0], "replay columns");
    file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "FAIL: missing results file\n"); return 1; }
    for (size_t i = 0; i < count; ++i) {
        char proc[64];
        const int wrote = snprintf(proc, sizeof proc, "xll_%s", replay_names[i]);
        if (wrote < 0 || (size_t)wrote >= sizeof proc || type_nargs(replay_types[i]) < 1) {
            fclose(file); fprintf(stderr, "FAIL: replay export name\n"); return 1;
        }
        symbols[i] = GetProcAddress(module, proc);
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        const int complete = strchr(line, '\n') != NULL || strchr(line, '\r') != NULL || feof(file);
        if (!complete) { replay_note(&tally, "line too long"); break; }
        replay_line(&tally, symbols, line, &total, &end);
    }
    if (ferror(file) || end != total) { replay_note(&tally, "incomplete results file"); }
    if (tally.matched == 0 && tally.differences == 0) { replay_note(&tally, "no matched f64 rows"); }
    fclose(file);
    replay_report(&tally);
    return tally.differences;
}

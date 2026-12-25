/* Bulk call of ricemath-teos10: one function over columns, by function id. */
#ifndef RICEMATH_TEOS10_BULK_H
#define RICEMATH_TEOS10_BULK_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#define RM_TEOS10_BULK_UNKNOWN_FUNCTION 7
#define RM_TEOS10_BULK_INPUT_COUNT 8
#define RM_TEOS10_BULK_OUTPUT_COUNT 9
/* The id of the function with this name, or -1. */
int64_t rm_teos10_bulk_function_id(const char *name);
/* The number of input columns or result columns of a function, or -1 for an unknown id. */
int32_t rm_teos10_bulk_input_count(uint32_t function);
int32_t rm_teos10_bulk_output_count(uint32_t function);
/* Runs the function for `rows` rows. A bad row has a NaN result and status[i] != 0.
   Returns 0, or an error of the call (4, 7, 8, 9); then nothing is written. */
int32_t rm_teos10_bulk_call(uint32_t function, size_t rows, const double *const *inputs,
                            size_t n_inputs, double *const *outputs, size_t n_outputs,
                            int32_t *status);
#ifdef __cplusplus
}
#endif
#endif

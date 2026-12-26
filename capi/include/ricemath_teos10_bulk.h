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
/* Bulk call with statistics. Sources: the Rust rustdoc `# References` part of
   ricemath_teos10::bulk::call_batch_stats (Welford 1962; Chan, Golub and LeVeque 1983). The
   statistics describe the results of the formula, not the uncertainty of the inputs. */
#define RM_TEOS10_BULK_STATS_SIZE 10
#define RM_TEOS10_BULK_STATS_MISMATCH 11
#define RM_TEOS10_BULK_STATS_BAD 12
/* All zero bytes is an empty summary. min and max are valid when count > 0. */
typedef struct rm_teos10_summary {
  uint64_t count, failed;
  double mean, m2;
  uint64_t min_row;
  double min_value;
  uint64_t max_row;
  double max_value;
} rm_teos10_summary;
typedef struct rm_teos10_limit {
  double limit;
  uint64_t below, at_or_above;
} rm_teos10_limit;
/* `size` is the first field: set it to rm_teos10_bulk_stats_size(). */
typedef struct rm_teos10_bulk_stats {
  size_t size;
  uint64_t first_row; /* row number of row 0 of the next call; the call adds its rows */
  rm_teos10_summary summary;
  rm_teos10_limit *limits;
  size_t n_limits;
  double hist_low, hist_high;
  uint64_t *hist_counts; /* NULL: no histogram */
  size_t hist_bins;
  uint64_t hist_below, hist_above;
  const uint32_t *group_ids; /* group of each row of the whole file; NULL: no groups */
  size_t n_group_ids;
  rm_teos10_summary *groups;
  size_t n_groups;
} rm_teos10_bulk_stats;
size_t rm_teos10_bulk_stats_size(void);
/* Like rm_teos10_bulk_call; `stats` NULL gives the same bits. With `stats`, `outputs` and `status`
   may be NULL (no stored column). Errors: 4, 7, 8, 9, 10 (size), 12 (bad histogram or groups). */
int32_t rm_teos10_bulk_call_stats(uint32_t function, size_t rows, const double *const *inputs,
                                  size_t n_inputs, double *const *outputs, size_t n_outputs,
                                  int32_t *status, rm_teos10_bulk_stats *stats);
/* Adds `other` to `dst`. 0, 4, 10 (a size too small or unknown) or 11 (parts do not match). */
int32_t rm_teos10_bulk_stats_merge(rm_teos10_bulk_stats *dst, const rm_teos10_bulk_stats *other);
int32_t rm_teos10_bulk_summary_merge(rm_teos10_summary *dst, const rm_teos10_summary *other);
#ifdef __cplusplus
}
#endif
#endif

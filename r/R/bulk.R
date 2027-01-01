# Bulk call: one call into the C library for a whole column of data.

# Number of output columns for a bulk function; -1 for an unknown name.
teos10_bulk_output_count <- function(name) {
  if (!is.character(name) || length(name) != 1L || is.na(name)) {
    stop("one non-missing function name is needed", call. = FALSE)
  }
  .Call(C_teos10_bulk_output_count, name)
}

# Merge the summary fields of two bulk results without limits, histograms or groups.
teos10_bulk_summary_merge <- function(a, b) {
  .Call(C_teos10_bulk_summary_merge, a, b)
}

# teos10_bulk("rho", sa, ct, p) takes vectors (or data frame columns); a vector of length 1 is
# used for every row. It gives list(values, status). A failed row has NA in values and its code
# in status; a good row has status 0.
#
# With stats = teos10_bulk_stats(...) the C library also adds the rows to the statistics and the
# result is list(values, status, stats). Pass the stats of the result to the next call to go on
# over the next chunk of a file. A call with no stats works as before.
teos10_bulk <- function(name, ..., stats = NULL) {
  cols <- lapply(list(...), function(x) as.numeric(unlist(x, use.names = FALSE)))
  if (!is.null(stats) && !inherits(stats, "teos10_bulk_stats")) {
    stop("stats must come from teos10_bulk_stats()", call. = FALSE)
  }
  res <- .Call(C_teos10_bulk, as.character(name), cols, unclass(stats))
  if (!is.null(stats)) res[[3L]] <- structure(res[[3L]], class = "teos10_bulk_stats")
  res
}

# teos10_bulk_column(df, "rho", c("sa", "ct", "p")) gives the result vector for the named
# columns of a data frame; the status is in the attribute "status". With stats the new
# statistics are in the attribute "stats".
teos10_bulk_column <- function(data, name, columns, stats = NULL) {
  res <- do.call(teos10_bulk, c(list(name), unname(as.list(data[columns])), list(stats = stats)))
  out <- structure(res[[1L]], status = res[[2L]])
  if (!is.null(stats)) attr(out, "stats") <- res[[3L]]
  out
}

.teos10_empty_summary <- function() {
  list(count = 0, failed = 0, mean = NA_real_, m2 = 0, min_row = NA_real_,
       min_value = NA_real_, max_row = NA_real_, max_value = NA_real_, variance = NA_real_)
}

# teos10_bulk_stats() makes empty statistics (the library does the counting).
#   limits:    numbers; the rows below each and at or above each are counted.
#   histogram: c(low, high, bins); equal bins from low (included) to high (excluded).
#   groups:    the group number (0, 1, 2, ...) of each row of the whole file.
#   first_row: the row number of row 0 of the first call.
# The fields: first_row, summary (count, failed, mean, m2, min_row, min_value, max_row,
# max_value, variance), limits (limit, below, at_or_above), histogram (low, high, counts, below,
# above or NULL), groups (a list of summaries or NULL).
teos10_bulk_stats <- function(limits = numeric(), histogram = NULL, groups = NULL, first_row = 0) {
  limits <- as.numeric(limits)
  hist <- NULL
  if (!is.null(histogram)) {
    if (length(histogram) != 3L) stop("histogram is c(low, high, bins)", call. = FALSE)
    bins <- as.integer(histogram[3L])
    if (is.na(bins) || bins < 1L) stop("histogram needs 1 bin or more", call. = FALSE)
    hist <- list(low = as.numeric(histogram[1L]), high = as.numeric(histogram[2L]),
                 counts = numeric(bins), below = 0, above = 0)
  }
  ids <- NULL
  glist <- NULL
  if (!is.null(groups)) {
    ids <- as.integer(groups)
    if (anyNA(ids) || any(ids < 0L)) stop("a group number is not 0 or more", call. = FALSE)
    glist <- rep(list(.teos10_empty_summary()), if (length(ids)) max(ids) + 1L else 0L)
  }
  structure(list(first_row = as.numeric(first_row), summary = .teos10_empty_summary(),
                 limits = list(limit = limits, below = numeric(length(limits)),
                               at_or_above = numeric(length(limits))),
                 histogram = hist, group_ids = ids, groups = glist),
            class = "teos10_bulk_stats")
}

# teos10_bulk_merge(a, b) gives the statistics of the joined input of two parts of a split run.
# The C library does the merge. It stops with an error when the limits, the histogram or the
# number of groups differ.
teos10_bulk_merge <- function(a, b) {
  if (!inherits(a, "teos10_bulk_stats") || !inherits(b, "teos10_bulk_stats")) {
    stop("both arguments must come from teos10_bulk_stats()", call. = FALSE)
  }
  structure(.Call(C_teos10_stats_merge, unclass(a), unclass(b)), class = "teos10_bulk_stats")
}

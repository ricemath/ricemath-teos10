# Given bulk helper calls, when reference rows and split summaries run, then metadata and
# merged statistics agree with the original call, including empty and failed inputs.

test_that("output count matches replay results", {
  path <- Sys.getenv("RICEMATH_TEOS10_RESULTS")
  skip_if(path == "" || !file.exists(path), "RICEMATH_TEOS10_RESULTS is not set")
  rows <- readLines(path)
  rows <- rows[grepl("^R\tf64\t", rows)]
  checked <- character()
  for (line in rows) {
    part <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    if (part[6L] != "0" || part[3L] %in% checked) next
    count <- teos10_bulk_output_count(part[3L])
    if (count == -1L) next # Scalar replay also contains functions outside the bulk API.
    expect_identical(count, length(strsplit(part[7L], ",", fixed = TRUE)[[1L]]))
    checked <- c(checked, part[3L])
  }
  expect_gt(length(checked), 0L)
})

test_that("output count rejects malformed names and reports unknown functions", {
  expect_identical(teos10_bulk_output_count("rho"), 1L)
  expect_identical(teos10_bulk_output_count("not_a_function"), -1L)
  for (name in list(character(), c("rho", "alpha"), NA_character_, 1, list("rho"))) {
    expect_error(teos10_bulk_output_count(name), "one non-missing function name")
  }
})

test_that("standalone summary merge equals full statistics merge and preserves inputs", {
  path <- Sys.getenv("RICEMATH_TEOS10_RESULTS")
  skip_if(path == "" || !file.exists(path), "RICEMATH_TEOS10_RESULTS is not set")
  rows <- readLines(path)
  rows <- rows[grepl("^R\tf64\trho\t", rows)]
  expect_gt(length(rows), 1L)
  args <- lapply(rows, function(line) {
    part <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    vapply(strsplit(part[5L], ",", fixed = TRUE)[[1L]], function(hex) {
      pairs <- substring(hex, seq(1L, 15L, 2L), seq(2L, 16L, 2L))
      readBin(as.raw(strtoi(pairs, 16L)), "double", endian = "big")
    }, numeric(1), USE.NAMES = FALSE)
  })
  x <- do.call(rbind, args)
  cut <- nrow(x) %/% 2L
  part <- function(ids, first) {
    teos10_bulk("rho", x[ids, 1L], x[ids, 2L], x[ids, 3L],
                stats = teos10_bulk_stats(first_row = first))[[3L]]
  }
  a <- part(seq_len(cut), 0)
  b <- part(seq.int(cut + 1L, nrow(x)), cut)
  before <- a$summary
  merged <- teos10_bulk_summary_merge(a$summary, b$summary)
  expect_identical(merged, teos10_bulk_merge(a, b)$summary)
  expect_identical(a$summary, before)
  whole <- part(seq_len(nrow(x)), 0)$summary
  expect_equal(merged, whole, tolerance = 1e-9)
  empty <- teos10_bulk_stats()$summary
  expect_identical(teos10_bulk_summary_merge(empty, a$summary), a$summary)
  expect_identical(teos10_bulk_summary_merge(a$summary, empty), a$summary)
  expect_identical(teos10_bulk_summary_merge(empty, empty), empty)
  bad <- teos10_bulk("rho", c(-1, -2), 10, 0, stats = teos10_bulk_stats())[[3L]]$summary
  expect_identical(teos10_bulk_summary_merge(bad, empty), bad)
  expect_equal(teos10_bulk_summary_merge(bad, bad)$failed, 2 * bad$failed)
  expect_error(teos10_bulk_summary_merge(NULL, a$summary), "named list")
  expect_error(teos10_bulk_summary_merge(list(count = 0), a$summary), "one number")
})

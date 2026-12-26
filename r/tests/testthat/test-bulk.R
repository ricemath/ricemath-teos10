# Given a column with one bad row, when the bulk call runs, then the good rows equal the plain
# call, the bad row is NA and its code is in the status. A constant input is used for every row.

test_that("bad row gives NA and its code", {
  sa <- c(35, -1, 34)
  res <- teos10_bulk("rho", sa, 10, 0)
  expect_true(is.na(res[[1L]][2L]))
  expect_false(res[[2L]][2L] == 0L)
  expect_identical(res[[2L]][c(1L, 3L)], c(0L, 0L))
  for (i in c(1L, 3L)) {
    plain <- ricemathteos10:::.teos10_raw("rho", FALSE, list(sa[i], 10, 0))
    expect_identical(res[[1L]][i], plain$values)
  }
})

test_that("a constant input is used for every row", {
  sa <- c(35, 34.5, 34)
  a <- teos10_bulk("rho", sa, 10, 0)
  b <- teos10_bulk("rho", sa, rep(10, 3), rep(0, 3))
  expect_identical(a, b)
})

test_that("a data frame column works", {
  df <- data.frame(sa = c(35, 34), ct = c(10, 8), p = c(0, 500))
  v <- teos10_bulk_column(df, "rho", c("sa", "ct", "p"))
  expect_identical(attr(v, "status"), c(0L, 0L))
  expect_identical(as.numeric(v[2L]), rho(34, 8, 500))
})

test_that("reference rows replay through the bulk call", {
  path <- Sys.getenv("RICEMATH_TEOS10_RESULTS")
  skip_if(path == "" || !file.exists(path), "RICEMATH_TEOS10_RESULTS is not set")
  lines <- readLines(path)
  rows <- lines[grepl("^R\t", lines)]
  checked <- 0L
  for (line in rows) {
    part <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    if (part[2L] != "f64") next
    args <- vapply(strsplit(part[5L], ",", fixed = TRUE)[[1L]], function(h) {
      pairs <- substring(h, seq(1L, 15L, 2L), seq(2L, 16L, 2L))
      readBin(as.raw(strtoi(pairs, 16L)), "double", endian = "big")
    }, numeric(1), USE.NAMES = FALSE)
    plain <- ricemathteos10:::.teos10_raw(part[3L], FALSE, as.list(args))
    got <- tryCatch(do.call(teos10_bulk, c(list(part[3L]), as.list(args))), error = function(e) NULL)
    if (is.null(got)) next
    checked <- checked + 1L
    expect_identical(got[[2L]], as.integer(plain$status %% 256L))  # the plain status adds the field number
    if (plain$status == 0L && length(plain$values) == 1L) {
      expect_identical(got[[1L]], plain$values)
    } else if (plain$status != 0L) {
      expect_true(is.na(got[[1L]]))
    }
  }
  expect_gt(checked, 0L)
})

# Statistics in the bulk call: the C library counts; the tests compare with a second pass over
# the stored values (the same rule as the Rust, C and Python tests of BULK-4).
stats_inputs <- function(rows = 400L) {
  i <- seq_len(rows) - 1
  sa <- 30 + 7 * sin(i / 7)
  sa[seq(1L, rows, by = 37L)] <- -5
  list(sa = sa, ct = 10 + (i %% 5), p = rep(0, rows))
}

test_that("statistics equal a second pass over the stored values", {
  x <- stats_inputs()
  st <- teos10_bulk_stats(limits = c(1020, 1026), histogram = c(1015, 1035, 8))
  res <- teos10_bulk("rho", x$sa, x$ct, x$p, stats = st)
  v <- res[[1L]]
  ok <- res[[2L]] == 0L
  good <- v[ok]
  s <- res[[3L]]$summary
  expect_gt(sum(!ok), 0L)
  expect_equal(s$count, length(good))
  expect_equal(s$failed, sum(!ok))
  expect_equal(s$mean, mean(good), tolerance = 1e-12)
  expect_equal(s$variance, var(good), tolerance = 1e-9)
  expect_identical(s$min_value, min(good))
  expect_identical(s$max_value, max(good))
  expect_equal(s$min_row, which(ok)[which.min(good)] - 1)
  expect_equal(s$max_row, which(ok)[which.max(good)] - 1)
  lim <- res[[3L]]$limits
  expect_equal(lim$below, vapply(lim$limit, function(l) sum(good < l), numeric(1)))
  expect_equal(lim$below + lim$at_or_above, rep(length(good), 2L))
  h <- res[[3L]]$histogram
  expect_equal(h$below + sum(h$counts) + h$above, length(good))
  expect_equal(h$below, sum(good < 1015))
  expect_equal(h$above, sum(good >= 1035))
})

test_that("a call with no statistics gives the values and status as before", {
  x <- stats_inputs(50L)
  plain <- teos10_bulk("rho", x$sa, x$ct, x$p)
  with <- teos10_bulk("rho", x$sa, x$ct, x$p, stats = teos10_bulk_stats())
  expect_length(plain, 2L)
  expect_identical(with[1:2], plain)
})

test_that("chunks and merge equal one call; groups have their own summary", {
  x <- stats_inputs()
  groups <- seq_along(x$sa) %% 3L - 0L
  mk <- function() teos10_bulk_stats(limits = 1024, histogram = c(1015, 1035, 8), groups = groups)
  whole <- teos10_bulk("rho", x$sa, x$ct, x$p, stats = mk())[[3L]]
  cut <- 150L
  part <- function(lo, hi, st) teos10_bulk("rho", x$sa[lo:hi], x$ct[lo:hi], x$p[lo:hi], stats = st)
  a <- part(1L, cut, mk())[[3L]]
  a <- part(cut + 1L, 400L, a)[[3L]]
  expect_equal(a$first_row, 400)
  expect_equal(a$summary$count, whole$summary$count)
  expect_equal(a$summary$mean, whole$summary$mean, tolerance = 1e-12)
  expect_equal(a$summary$min_row, whole$summary$min_row)
  expect_equal(a$groups[[1L]]$count, whole$groups[[1L]]$count)
  expect_equal(sum(vapply(whole$groups, function(g) g$count, numeric(1))), whole$summary$count)
  # two parts of one run, run apart, then merged by the library
  first <- teos10_bulk_stats(limits = 1024, histogram = c(1015, 1035, 8))
  second <- teos10_bulk_stats(limits = 1024, histogram = c(1015, 1035, 8), first_row = cut)
  p1 <- part(1L, cut, first)[[3L]]
  p2 <- part(cut + 1L, 400L, second)[[3L]]
  m <- teos10_bulk_merge(p1, p2)
  one <- teos10_bulk("rho", x$sa, x$ct, x$p,
                     stats = teos10_bulk_stats(limits = 1024, histogram = c(1015, 1035, 8)))[[3L]]
  expect_equal(m$summary$count, one$summary$count)
  expect_equal(m$summary$failed, one$summary$failed)
  expect_equal(m$summary$mean, one$summary$mean, tolerance = 1e-12)
  expect_equal(m$summary$m2, one$summary$m2, tolerance = 1e-9)
  expect_identical(m$summary$min_value, one$summary$min_value)
  expect_equal(m$summary$max_row, one$summary$max_row)
  expect_equal(m$limits, one$limits)
  expect_equal(m$histogram, one$histogram)
})

test_that("empty input, all rows failed and unmatched parts behave as the Rust code", {
  st <- teos10_bulk_stats(limits = 1, histogram = c(0, 1, 2))
  empty <- teos10_bulk("rho", numeric(), 10, 0, stats = st)[[3L]]
  expect_equal(empty$summary$count, 0)
  expect_true(is.na(empty$summary$mean))
  expect_true(is.na(empty$summary$min_value))
  bad <- teos10_bulk("rho", c(-1, -2, NaN), 10, 0, stats = st)[[3L]]
  expect_equal(bad$summary$count, 0)
  expect_equal(bad$summary$failed, 3)
  expect_true(is.na(bad$summary$variance))
  expect_error(teos10_bulk_merge(teos10_bulk_stats(limits = 1), teos10_bulk_stats(limits = 2)),
               "do not match")
  expect_error(teos10_bulk_stats(histogram = c(0, 1, 0)), "1 bin")
  expect_error(teos10_bulk("rho", 35, 10, 0, stats = teos10_bulk_stats(histogram = c(1, 1, 4))),
               "bad histogram")
})

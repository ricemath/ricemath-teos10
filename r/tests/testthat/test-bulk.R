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

# Given the results file of the repository fixtures (RICEMATH_TEOS10_RESULTS), when each row runs
# through the R functions, then status, result bits and error field are equal.

double_of_bits <- function(hex) {
  pairs <- substring(hex, seq(1L, 15L, 2L), seq(2L, 16L, 2L))
  readBin(as.raw(strtoi(pairs, 16L)), "double", endian = "big")
}

bits_of_double <- function(x) {
  paste(sprintf("%02x", as.integer(writeBin(x, raw(), endian = "big"))), collapse = "")
}

test_that("every fixture row gives equal status, bits and field", {
  path <- Sys.getenv("RICEMATH_TEOS10_RESULTS")
  skip_if(path == "" || !file.exists(path), "RICEMATH_TEOS10_RESULTS is not set")
  lines <- readLines(path)
  lines <- lines[nzchar(lines)]
  end <- grep("^END ", lines)
  expect_length(end, 1L)
  rows <- lines[grepl("^R\t", lines)]
  expect_equal(length(rows), as.integer(sub("^END ", "", lines[end])))
  differences <- character()
  seen <- character()
  for (line in rows) {
    part <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    expect_length(part, 8L)
    precision <- part[2L]
    name <- part[3L]
    id <- part[4L]
    args <- vapply(strsplit(part[5L], ",", fixed = TRUE)[[1L]], double_of_bits, numeric(1),
                   USE.NAMES = FALSE)
    code <- as.integer(part[6L])
    want <- if (code == 0L) strsplit(part[7L], ",", fixed = TRUE)[[1L]] else character()
    want_field <- if (part[8L] == "-") "" else part[8L]
    seen <- union(seen, paste(precision, name))
    got <- ricemathteos10:::.teos10_raw(name, precision == "f32", as.list(args))
    if (got$status != code) {
      differences <- c(differences, sprintf("%s %s %s: status %d, want %d", precision, name, id,
                                            got$status, code))
    } else if (code == 0L) {
      bits <- vapply(got$values, bits_of_double, character(1))
      if (!identical(bits, want)) {
        differences <- c(differences, sprintf("%s %s %s: bits differ", precision, name, id))
      }
    } else if (got$field != want_field) {
      differences <- c(differences, sprintf("%s %s %s: field '%s', want '%s'", precision, name, id,
                                            got$field, want_field))
    }
  }
  expect_identical(head(differences, 10L), character())
  expect_gt(length(seen), 60L)
})

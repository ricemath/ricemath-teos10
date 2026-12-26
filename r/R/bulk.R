# Bulk call: one call into the C library for a whole column of data.

# teos10_bulk("rho", sa, ct, p) takes vectors (or data frame columns); a vector of length 1 is
# used for every row. It gives list(values, status). A failed row has NA in values and its code
# in status; a good row has status 0.
teos10_bulk <- function(name, ...) {
  cols <- lapply(list(...), function(x) as.numeric(unlist(x, use.names = FALSE)))
  .Call(C_teos10_bulk, as.character(name), cols)
}

# teos10_bulk_column(df, "rho", c("sa", "ct", "p")) gives the result vector for the named
# columns of a data frame; the status is in the attribute "status".
teos10_bulk_column <- function(data, name, columns) {
  res <- do.call(teos10_bulk, c(list(name), unname(as.list(data[columns]))))
  structure(res[[1L]], status = res[[2L]])
}

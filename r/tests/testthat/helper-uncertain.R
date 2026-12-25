# A small S3 test class "uncertain": nominal, a gradient over named sources, the std_dev of each
# source and a covariance table. Only the class name, the accessors and the operators are shared
# with the package.

new_unc <- function(nominal, std_dev, id = NULL) {
  id <- if (is.null(id)) paste0("s", format(runif(1), digits = 15)) else id
  structure(list(nominal = nominal, grad = setNames(1, id), src = setNames(std_dev, id),
                 cov = list()), class = "uncertain")
}
nominal.uncertain <- function(x) x$nominal
std_dev.uncertain <- function(x) {
  if (!is.null(x$sd_raw)) return(x$sd_raw)
  g <- x$grad
  v <- sum((g * x$src[names(g)])^2)
  for (key in names(x$cov)) {
    ab <- strsplit(key, "|", fixed = TRUE)[[1]]
    if (all(ab %in% names(g)) && ab[[1]] < ab[[2]]) v <- v + 2 * g[[ab[[1]]]] * g[[ab[[2]]]] * x$cov[[key]]
  }
  sqrt(max(v, 0))
}
covariance.uncertain <- function(x, y) {
  a <- names(x$grad)[[1]]
  b <- names(y$grad)[[1]]
  if (a == b) return(std_dev.uncertain(x)^2)
  key <- paste(sort(c(a, b)), collapse = "|")
  if (is.null(x$cov[[key]])) 0 else x$cov[[key]]
}
correlate <- function(x, y, rho) {
  a <- names(x$grad)[[1]]
  b <- names(y$grad)[[1]]
  key <- paste(sort(c(a, b)), collapse = "|")
  cv <- rho * x$src[[a]] * y$src[[b]]
  for (nm in c("x", "y")) NULL
  x$cov[[key]] <- cv
  y$cov[[key]] <- cv
  x$src <- c(x$src, y$src)
  y$src <- x$src
  list(x = x, y = y)
}
# An input whose std_dev is returned as given, also when it is negative, infinite or NaN.
bad_sd <- function(nominal, sd) { x <- new_unc(nominal, 1); x$sd_raw <- sd; x }
Ops.uncertain <- function(e1, e2) {
  op <- .Generic
  u1 <- inherits(e1, "uncertain")
  u2 <- inherits(e2, "uncertain")
  merge <- function(a, b, sign) {
    keys <- union(names(a$grad), names(b$grad))
    g <- setNames(numeric(length(keys)), keys)
    g[names(a$grad)] <- a$grad
    g[names(b$grad)] <- g[names(b$grad)] + sign * b$grad
    g
  }
  if (u1 && u2) {
    out <- e1
    out$src <- c(e1$src, e2$src)[!duplicated(names(c(e1$src, e2$src)))]
    out$cov <- c(e1$cov, e2$cov)[!duplicated(names(c(e1$cov, e2$cov)))]
    if (op == "+") {
      out$nominal <- e1$nominal + e2$nominal
      out$grad <- merge(e1, e2, 1)
    } else if (op == "-") {
      out$nominal <- e1$nominal - e2$nominal
      out$grad <- merge(e1, e2, -1)
    } else stop("operator not in the test class")
    return(out)
  }
  if (u1) {
    out <- e1
    k <- e2
    out$nominal <- get(op)(e1$nominal, k)
    if (op == "*") out$grad <- e1$grad * k else if (!(op %in% c("+", "-"))) stop("operator")
    return(out)
  }
  out <- e2
  out$nominal <- get(op)(e1, e2$nominal)
  if (op == "*") out$grad <- e2$grad * e1
  else if (op == "-") out$grad <- -e2$grad
  else if (op != "+") stop("operator")
  out
}
# The operators of a class are found through the S3 registry, as for any package of such numbers.
registerS3method("Ops", "uncertain", Ops.uncertain)

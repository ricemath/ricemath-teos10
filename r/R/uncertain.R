# Uncertain numbers: objects of the S3 class "uncertain" in the scalar functions.
#
# The plain call runs first. Only when it finds an argument that is not a plain number does
# this file look for the class. The package knows the class name and three accessors:
# nominal(x), std_dev(x) and, when it exists, covariance(x, y). It gets value, gradient, notes and
# the std_dev check from the C _propagate function and builds the result with the operators of
# the class: value + sum of g[i] * (x[i] - nominal(x[i])).

# Field names of the functions with more than one output (the others have one unnamed output).
.teos10_fields <- list(
  ct_first_derivatives = c("d1", "d2"),
  ct_first_derivatives_wrt_t = c("d1", "d2", "d3"),
  pt_first_derivatives = c("d1", "d2"),
  melting_ice_into_seawater = c("sa", "ct"),
  ct_freezing_first_derivatives = c("d_sa", "d_p"),
  frazil_ratios_adiabatic = c("d_sa_d_ct", "d_sa_d_p", "d_ct_d_p"),
  frazil_properties = c("sa", "ct", "w_ih"),
  frazil_properties_potential = c("sa", "ct", "w_ih")
)
.teos10_order_count <- c(gibbs = 3L, gibbs_ice = 2L)

.is_uncertain <- function(x) is.object(x) && inherits(x, "uncertain")

# An accessor of the class: a method nominal.uncertain, else a function nominal, else a method
# that an attached package registered. NULL when there is none.
.teos10_accessor <- function(what, env) {
  f <- get0(paste0(what, ".uncertain"), envir = env, mode = "function")
  if (is.null(f)) f <- get0(what, envir = env, mode = "function")
  if (is.null(f)) {
    f <- asNamespace("utils")$getS3method(what, "uncertain", optional = TRUE, envir = env)
  }
  f
}

.teos10_type_error <- function(msg, call) {
  stop(structure(class = c("teos10_type_error", "error", "condition"),
                 list(message = msg, call = call)))
}

# The error of a bad argument when no argument is of the class: the plain message.
.teos10_not_a_number <- function() stop("each argument must be one number", call. = FALSE)

# Error of the binding for a bad std_dev that C does not see (not one number).
.teos10_bad_std_dev <- function(who, call) {
  stop(structure(
    class = c("teos10_error", "teos10_invalid_std_dev", "error", "condition"),
    list(message = paste0("invalid_std_dev in ", who, ": std_dev must be one number"),
         call = call, status = 7L, kind = "invalid_std_dev", field = who,
         reason = "std_dev must be one number")
  ))
}

.teos10_uncertain <- function(name, single, args, call, fnames, env) {
  if (!any(vapply(args, .is_uncertain, NA))) {
    .teos10_not_a_number()
  }
  norder <- if (name %in% names(.teos10_order_count)) .teos10_order_count[[name]] else 0L
  nom <- .teos10_accessor("nominal", env)
  sdf <- .teos10_accessor("std_dev", env)
  cov_of <- .teos10_accessor("covariance", env)
  if (is.null(nom) || is.null(sdf)) {
    .teos10_type_error("an uncertain argument needs the accessors nominal and std_dev", call)
  }
  fnames <- fnames[seq_along(args)]
  for (i in seq_len(norder)) {
    if (.is_uncertain(args[[i]])) {
      .teos10_type_error(paste0("the order ", fnames[[i]], " must be a plain number"), call)
    }
  }
  orders <- vapply(args[seq_len(norder)], as.numeric, numeric(1), USE.NAMES = FALSE)
  reals <- args[seq_len(length(args) - norder) + norder]
  rnames <- fnames[seq_along(reals) + norder]
  n <- length(reals)
  isu <- vapply(reals, .is_uncertain, NA)
  values <- numeric(n)
  sds <- numeric(n)
  for (i in seq_len(n)) {
    x <- reals[[i]]
    if (isu[[i]]) {
      values[[i]] <- as.numeric(nom(x))
      s <- sdf(x)
      if (!is.numeric(s) || length(s) != 1L) .teos10_bad_std_dev(rnames[[i]], call)
      sds[[i]] <- as.numeric(s)
    } else if (is.numeric(x) && length(x) == 1L) {
      values[[i]] <- as.numeric(x)
    } else {
      .teos10_not_a_number()
    }
  }
  corr <- NULL
  if (!is.null(cov_of)) {
    m <- diag(n)
    for (i in seq_len(n)) for (j in seq_len(n)) {
      if (i < j && isu[[i]] && isu[[j]] && sds[[i]] > 0 && sds[[j]] > 0 &&
          is.finite(sds[[i]]) && is.finite(sds[[j]])) {
        r <- as.numeric(cov_of(reals[[i]], reals[[j]])) / (sds[[i]] * sds[[j]])
        if (is.finite(r) && r != 0) m[i, j] <- m[j, i] <- r
      }
    }
    if (any(m[row(m) != col(m)] != 0)) corr <- as.numeric(t(m))
  }
  res <- .Call(C_teos10_propagate, name, single, values, sds, corr, orders)
  .teos10_signal(res, call)
  p <- res$values
  fields <- .teos10_fields[[name]]
  count <- length(p$value)
  unavailable <- character()
  out <- vector("list", count)
  for (k in seq_len(count)) {
    label <- if (is.null(fields)) name else fields[[k]]
    kind <- bitwAnd(p$note[[k]], 255L)
    if (kind == 2L) {
      unavailable[[label]] <- "the std_dev is unavailable at this point"
      out[[k]] <- NA_real_
      next
    }
    if (kind == 1L) {
      at <- bitwShiftR(p$note[[k]], 8L) - 1L
      who <- if (at >= 0L && at < n) rnames[[at + 1L]] else "an input"
      warning(structure(
        class = c("teos10_near_limit", "near_limit", "warning", "condition"),
        list(message = paste0(name, ": input ", who, " is near its limit or a corner"),
             call = call, input = who)
      ))
    }
    total <- p$value[[k]]
    for (i in seq_len(n)) {
      if (isu[[i]]) {
        x <- reals[[i]]
        total <- total + p$grad[[(k - 1L) * n + i]] * (x - nom(x))
      }
    }
    out[[k]] <- total
  }
  if (is.null(fields)) {
    return(out[[1L]])
  }
  names(out) <- fields
  structure(out, unavailable = unavailable, class = "teos10_uncertain_result")
}

print.teos10_uncertain_result <- function(x, ...) {
  cat("teos10 uncertain result\n")
  for (f in names(x)) {
    cat(f, ": ", sep = "")
    if (is.list(x[[f]]) || is.object(x[[f]])) print(x[[f]], ...) else cat(format(x[[f]]), "\n")
  }
  gone <- attr(x, "unavailable")
  if (length(gone) > 0L) {
    cat("unavailable:\n")
    for (f in names(gone)) cat("  ", f, ": ", gone[[f]], "\n", sep = "")
  }
  invisible(x)
}

# Used by the array functions: an uncertain number in an array is a type error.
.teos10_check_arrays <- function(args, call) {
  for (a in args) {
    if (is.object(a) && inherits(a, "uncertain") ||
        is.list(a) && any(vapply(a, .is_uncertain, NA))) {
      .teos10_type_error(
        "uncertain numbers are not supported in array inputs; pass plain numbers", call)
    }
  }
}

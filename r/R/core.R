# Core of the package: calls the C glue and turns a failed status into an R error.

.teos10_signal <- function(res, call) {
  if (res$status == 0L) {
    return(invisible(NULL))
  }
  kind <- res$kind
  msg <- paste0(kind, if (nzchar(res$field)) paste0(" in ", res$field) else "",
                if (nzchar(res$reason)) paste0(": ", res$reason) else "")
  stop(structure(
    class = c("teos10_error", paste0("teos10_", kind), "error", "condition"),
    list(message = msg, call = call, status = res$status, kind = kind,
         field = res$field, reason = res$reason)
  ))
}

.scalars <- function(args) {
  vapply(args, function(x) {
    if (!is.numeric(x) || length(x) != 1L) {
      stop("each argument must be one number", call. = FALSE)
    }
    as.numeric(x)
  }, numeric(1), USE.NAMES = FALSE)
}

# Raw result list (status, values, field, kind, reason); no error is signalled.
.teos10_raw <- function(name, single, args) {
  .Call(C_teos10_call, name, single, .scalars(args))
}

.teos10_call <- function(name, single, args) {
  res <- .teos10_raw(name, single, args)
  .teos10_signal(res, sys.call(-1L))
  res$values
}

.teos10_profile_raw <- function(kind, single, sa, ct, p, extra) {
  .Call(C_teos10_profile, kind, single, as.numeric(sa), as.numeric(ct), as.numeric(p),
        as.numeric(extra))
}

.teos10_profile <- function(kind, single, sa, ct, p, extra) {
  res <- .teos10_profile_raw(kind, single, sa, ct, p, extra)
  .teos10_signal(res, sys.call(-1L))
  res$values
}

n_squared_profile <- function(sa, ct, p, grav = 9.7963) {
  v <- .teos10_profile(0L, FALSE, sa, ct, p, grav)
  list(n2 = v[[1L]], p_mid = v[[2L]])
}
n_squared_profile_f32 <- function(sa, ct, p, grav = 9.7963) {
  v <- .teos10_profile(0L, TRUE, sa, ct, p, grav)
  list(n2 = v[[1L]], p_mid = v[[2L]])
}
geo_strf_dyn_height_trapz <- function(sa, ct, p, p_ref) {
  .teos10_profile(1L, FALSE, sa, ct, p, p_ref)[[1L]]
}
geo_strf_dyn_height_trapz_f32 <- function(sa, ct, p, p_ref) {
  .teos10_profile(1L, TRUE, sa, ct, p, p_ref)[[1L]]
}
geo_strf_montgomery_trapz <- function(sa, ct, p, p_ref) {
  .teos10_profile(2L, FALSE, sa, ct, p, p_ref)[[1L]]
}
geo_strf_montgomery_trapz_f32 <- function(sa, ct, p, p_ref) {
  .teos10_profile(2L, TRUE, sa, ct, p, p_ref)[[1L]]
}
turner_profile <- function(sa, ct, p) {
  v <- .teos10_profile(3L, FALSE, sa, ct, p, 0)
  list(tu = v[[1L]], rsubrho = v[[2L]], p_mid = v[[3L]])
}
turner_profile_f32 <- function(sa, ct, p) {
  v <- .teos10_profile(3L, TRUE, sa, ct, p, 0)
  list(tu = v[[1L]], rsubrho = v[[2L]], p_mid = v[[3L]])
}

teos10_version <- function() .Call(C_teos10_version)
teos10_error_kind_name <- function(code) .Call(C_teos10_kind_name, as.integer(code))

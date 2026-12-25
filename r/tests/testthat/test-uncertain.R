# Given plain numbers or objects of the class "uncertain", when the R functions run, then the
# results follow tests/features/r_uncertain.feature.

.ns <- asNamespace("ricemathteos10")
.base <- list(sa = 35, t = 10, ct = 9, p = 1000, pt = 9.5, p_ref = 0, sp = 35, sr = 35,
              delta_sa = 0.1, saturation_fraction = 0.5, w_ih = 0.01, t_ih = -10, rho = 1027,
              sa1 = 34, sa2 = 35, ct1 = 10, ct2 = 8, p1 = 100, p2 = 200, grav = 9.8, lat = 30,
              strf_a = 1, strf_b = 2, distance = 1000, sa_bulk = 35, h_bulk = -7000,
              h_pot_bulk = -7000, entropy = 100, h = 1e5, z = -100, pt0 = 9.5)
.scalar_fns <- function() {
  nm <- ls(.ns, pattern = "^[a-z0-9_]+$")
  nm <- nm[!grepl("_f32$|^teos10_|_profile|_trapz$", nm)]
  Filter(function(n) {
    f <- get(n, .ns)
    is.function(f) && any(grepl(".teos10_call", deparse(body(f)), fixed = TRUE))
  }, nm)
}
.args_of <- function(f) {
  a <- names(formals(f))
  vals <- lapply(a, function(n) if (n %in% c("ns", "nt", "np")) 0 else .base[[n]])
  setNames(vals, a)
}
.quiet <- function(expr) suppressWarnings(expr)

test_that("Plain calls do not change", {
  expect_true(is.numeric(rho_t(35, 10, 1000)))
  expect_error(rho_t(-1, 10, 0), class = "teos10_invalid_input")
  expect_error(rho_t("a", 10, 0), "each argument must be one number", fixed = TRUE)
  expect_error(rho_t(c(1, 2), 10, 0), "each argument must be one number", fixed = TRUE)
  desc <- file.path(Sys.getenv("RM_ROOT", unset = "../../../.."), "r", "DESCRIPTION")
  skip_if_not(file.exists(desc))
  expect_false(any(grepl("^Imports:", readLines(desc, warn = FALSE))))
})

test_that("Results agree with the reference", {
  path <- file.path(Sys.getenv("RM_ROOT", unset = "../../../.."), "tests", "data",
                    "uncertain_reference.tsv")
  skip_if_not(file.exists(path))
  lines <- readLines(path)[-c(1, 2)]
  checked <- 0
  for (ln in lines) {
    cells <- strsplit(ln, "\t", fixed = TRUE)[[1]]
    name <- cells[[1]]
    nums <- as.numeric(cells[-1])
    extra <- list()
    if (startsWith(name, "sw:")) {
      fn <- substring(name, 4); kw <- list(sa = nums[[1]], t = nums[[2]], p = nums[[3]])
    } else if (startsWith(name, "gibbs_ice_")) {
      parts <- strsplit(name, "_")[[1]]
      fn <- "gibbs_ice"; extra <- list(nt = as.numeric(parts[[3]]), np = as.numeric(parts[[4]]))
      kw <- list(t = nums[[1]], p = nums[[2]])
    } else if (name == "pt_from_t_ice") {
      fn <- name; kw <- list(t = nums[[1]], p = nums[[2]], p_ref = nums[[3]])
    } else {
      fn <- name; kw <- list(t = nums[[1]], p = nums[[2]])
    }
    f <- get(fn, .ns)
    plain <- do.call(f, c(extra, kw))
    expect_equal(plain, nums[[4]], tolerance = 1e-9)
    xs <- lapply(kw, function(v) new_unc(v, 0.5))
    res <- .quiet(do.call(f, c(extra, xs)))
    expect_identical(nominal.uncertain(res), plain)
    grads <- nums[4 + seq_along(kw)]
    expect_equal(std_dev.uncertain(res), sqrt(sum((grads * 0.5)^2)), tolerance = 1e-6)
    checked <- checked + 1
  }
  expect_gt(checked, 50)
  # every in-scope scalar function runs with an uncertain input and keeps the plain bits
  fns <- .scalar_fns()
  expect_gt(length(fns), 80)
  for (n in fns) {
    f <- get(n, .ns)
    kw <- .args_of(f)
    if (n == "ct_maxdensity") kw$sa <- 1
    # freezing functions need a ct below the freezing point
    if (grepl("freezing", n) && "ct" %in% names(kw)) kw$ct <- -2.2
    if (grepl("freezing", n) && "t" %in% names(kw)) kw$t <- -2.2
    plain <- do.call(f, kw)
    first <- setdiff(names(kw), c("ns", "nt", "np"))[[1]]
    kw[[first]] <- new_unc(kw[[first]], 1e-6)
    res <- .quiet(do.call(f, kw))
    if (length(plain) == 1L) {
      expect_identical(nominal.uncertain(res), plain, info = n)
    } else {
      expect_s3_class(res, "teos10_uncertain_result")
      expect_identical(vapply(unclass(res), nominal.uncertain, 1), plain, ignore_attr = TRUE,
                       info = n)
    }
  }
})

test_that("Shared input keeps its correlation", {
  x <- new_unc(10, 0.1)
  a <- rho_t(35, x, 1000)
  b <- rho_t(35, x, 500)
  d <- a - b
  slope <- function(p) (rho_t(35, 10.001, p) - rho_t(35, 9.999, p)) / 0.002
  expect_equal(std_dev.uncertain(d), abs(slope(1000) - slope(500)) * 0.1, tolerance = 1e-4)
  expect_identical(std_dev.uncertain(a - rho_t(35, x, 1000)), 0)
})

test_that("Correlated inputs", {
  sa <- new_unc(35, 0.1)
  t <- new_unc(10, 0.5)
  ind <- std_dev.uncertain(rho_t(sa, t, 1000))
  both <- correlate(sa, t, 0.8)
  corr <- std_dev.uncertain(rho_t(both$x, both$y, 1000))
  expect_false(isTRUE(all.equal(corr, ind, tolerance = 1e-3)))
  d_sa <- (rho_t(35.001, 10, 1000) - rho_t(34.999, 10, 1000)) / 0.002
  d_t <- (rho_t(35, 10.001, 1000) - rho_t(35, 9.999, 1000)) / 0.002
  v <- (d_sa * 0.1)^2 + (d_t * 0.5)^2 + 2 * d_sa * d_t * 0.8 * 0.1 * 0.5
  expect_equal(corr, sqrt(v), tolerance = 1e-4)
})

test_that("Near a limit or corner", {
  w <- NULL
  res <- withCallingHandlers(rho_t(new_unc(0.001, 0.01), 10, 0),
    warning = function(c) { w <<- c; invokeRestart("muffleWarning") })
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "sa")
  expect_match(conditionMessage(w), "sa")
  expect_identical(nominal.uncertain(res), rho_t(0.001, 10, 0))
  expect_no_warning(rho_t(new_unc(35, 0.01), 10, 0))
  # a corner: the frazil regime change
  expect_error(rho_t(new_unc(-1, 0.1), 10, 0), class = "teos10_invalid_input")
})

test_that("Errors name their cause", {
  for (bad in c(-1, Inf, NaN)) {
    expect_error(rho_t(bad_sd(35, bad), 10, 0), "std_dev")
    expect_error(rho_t(bad_sd(35, bad), 10, 0), class = "teos10_error")
  }
  expect_error(rho_t(new_unc(-1, 0.1), 10, 0), "sa", class = "teos10_invalid_input")
  expect_identical(std_dev.uncertain(rho_t(new_unc(35, 0), 10, 0)), 0)
})

test_that("Unavailable fields and batch arrays", {
  expect_error(n_squared_profile(list(new_unc(35, 0.1), 35), c(10, 9), c(0, 10)),
               "array", class = "teos10_type_error")
  expect_error(turner_profile(new_unc(35, 0.1), c(10, 9), c(0, 10)), "array",
               class = "teos10_type_error")
  res <- .quiet(ct_freezing_first_derivatives(new_unc(35, 0.1), 100))
  expect_s3_class(res, "teos10_uncertain_result")
  expect_named(res, c("d_sa", "d_p"))
  expect_true(is.character(attr(res, "unavailable")))
  r <- structure(list(a = NA_real_, b = 1), unavailable = c(a = "no std_dev here"),
                 class = "teos10_uncertain_result")
  expect_output(print(r), "no std_dev here")
})

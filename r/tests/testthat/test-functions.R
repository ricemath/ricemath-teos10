# Given every function of the header, when it is called from R, then it answers like the C library.
# Given input that the C library rejects, when a function is called, then R gets an error that it can
# catch and the session goes on.

test_that("the version string comes from the C library", {
  expect_true(nzchar(teos10_version()))
})

test_that("results agree with each other the way the C library defines them", {
  sa <- sa_from_sp(35, 0)
  ct <- ct_from_t(sa, 10, 1000)
  expect_equal(rho_t(sa, 10, 1000), 1 / specvol_t(sa, 10, 1000), tolerance = 1e-13)
  expect_equal(specvol_t(sa, 10, 1000), gibbs(0, 0, 1, sa, 10, 1000), tolerance = 1e-13)
  expect_equal(rho(sa, ct, 1000), 1 / specvol(sa, ct, 1000), tolerance = 1e-13)
  expect_equal(sp_from_sa(sa, 0), 35, tolerance = 1e-12)
  expect_equal(length(ct_first_derivatives(sa, 10)), 2L)
  expect_equal(length(ct_first_derivatives_wrt_t(sa, 10, 1000)), 3L)
  expect_equal(length(frazil_properties(sa, 100000, 100)), 3L)
  expect_equal(rho_f32(sa, ct, 1000), rho(sa, ct, 1000), tolerance = 1e-4)
})

test_that("a profile gives the same numbers as the pair function", {
  sa <- c(34.5, 34.7, 35.0)
  ct <- c(15, 12, 8)
  p <- c(10, 200, 500)
  r <- n_squared_profile(sa, ct, p, 9.8)
  expect_length(r$n2, 2L)
  expect_equal(r$n2[1L], n_squared(sa[1L], ct[1L], p[1L], sa[2L], ct[2L], p[2L], 9.8),
               tolerance = 1e-12)
  expect_equal(r$p_mid, c(105, 350))
  expect_length(turner_profile(sa, ct, p)$tu, 2L)
  expect_length(geo_strf_dyn_height_trapz(sa, ct, p, 10), 3L)
  expect_length(geo_strf_montgomery_trapz(sa, ct, p, 10), 3L)
  expect_length(n_squared_profile_f32(sa, ct, p, 9.8)$n2, 2L)
})

test_that("input that the library rejects gives a catchable error", {
  e <- tryCatch(rho_t(-1, 10, 1000), teos10_error = function(e) e)
  expect_s3_class(e, "teos10_error")
  expect_s3_class(e, "teos10_invalid_input")
  expect_identical(e$field, "sa")
  expect_identical(e$status %% 256L, 1L)
  expect_error(rho_t(NaN, 10, 1000), class = "teos10_error")
  expect_error(rho_t_f32(-1, 10, 1000), class = "teos10_error")
  expect_error(gibbs(2, 2, 2, 35, 10, 0), class = "teos10_error")
  expect_error(gibbs(-1, 0, 0, 35, 10, 0), class = "teos10_error")
  expect_error(n_squared_profile(c(35, 35), c(10, 9), c(1, -5)), class = "teos10_error")
  expect_error(n_squared_profile(c(35, 35), c(10, 9), c(1, 2, 3)), "same length")
  expect_error(rho_t("a", 10, 1000), "one number")
  expect_error(rho_t(35, 10), "argument")
  # The session is still alive and gives a result.
  expect_true(is.finite(rho_t(35, 10, 1000)))
})

# Given the air-saturation reference file, when each row runs through the R functions, then the
# result is inside the bound of the Rust test and the rejected rows give a catchable error.
test_that("air-saturated freezing agrees with the reference file", {
  path <- Sys.getenv("RICEMATH_TEOS10_FREEZING_AIR")
  if (path == "" || !file.exists(path)) {
    path <- normalizePath(file.path("..", "..", "..", "tests", "data", "freezing_air.tsv"),
                          mustWork = FALSE)
  }
  skip_if(!file.exists(path), "tests/data/freezing_air.tsv is not found")
  lines <- readLines(path)
  lines <- lines[nzchar(lines) & !grepl("^(#|function)", lines)]
  expect_gt(length(lines), 0L)
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    args <- as.list(as.numeric(f[2:4]))
    if (f[5L] == "-") {
      got <- do.call(f[1L], args)
      bound <- as.numeric(f[8L]) * 2^-52 * as.numeric(f[7L])
      expect_lte(abs(got - as.numeric(f[6L])), bound)
    } else {
      expect_error(do.call(f[1L], args), class = "teos10_invalid_input")
    }
  }
  e <- tryCatch(t_freezing_air(-1, 0, 1), teos10_error = function(e) e)
  expect_identical(e$field, "sa")
  expect_error(ct_freezing_air_f32(35, 0, 2), class = "teos10_error")
})

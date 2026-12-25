# Tests of the R package. The expected values are computed here by plain formulas, or are
# facts of the curve (exact integrals of x^2 and exp(-x)); no fixture value is typed.

square <- function(x) x * x
third <- 1 / 3

test_that("Given smooth curves, when each finite rule runs, then it agrees with the exact integral", {
  expect_equal(qag(square, 0, 1)$value, third, tolerance = 1e-10)
  expect_equal(qag(square, 0, 1, pair = 61)$value, third, tolerance = 1e-10)
  expect_equal(qags(square, 0, 1)$value, third, tolerance = 1e-10)
  expect_equal(qagp(square, 0, 1, points = 0.5)$value, third, tolerance = 1e-10)
  expect_equal(tanh_sinh(square, 0, 1)$value, third, tolerance = 1e-8)
  expect_equal(romberg(square, 0, 1)$value, third, tolerance = 1e-8)
  expect_equal(adaptive_simpson(square, 0, 1)$value, third, tolerance = 1e-8)
  expect_equal(gauss_legendre(square, 0, 1, 8), third, tolerance = 1e-12)
  expect_equal(gauss_kronrod(square, 0, 1)$result, third, tolerance = 1e-12)
})

test_that("Given infinite ranges, when the rules run, then they agree with the exact integral", {
  expect_equal(qagi(function(x) exp(-x), 0, Inf)$value, 1, tolerance = 1e-8)
  expect_equal(exp_sinh(function(x) exp(-x), 0, Inf)$value, 1, tolerance = 1e-8)
  expect_equal(sinh_sinh(function(x) exp(-x * x))$value, sqrt(pi), tolerance = 1e-8)
})

test_that("Given a result, then it names the status and the counts", {
  r <- qags(square, 0, 1)
  expect_identical(r$status, "converged")
  expect_gt(r$evaluations, 0)
  expect_named(r, c("value", "abserr", "evaluations", "steps", "status"))
})

test_that("Given samples, when the sampled rules run, then they match the formulas", {
  y <- c(1, 4, 9, 16, 25)
  by_hand <- sum((y[-1] + y[-length(y)]) / 2)
  expect_equal(trapezoid(y, 1), by_hand)
  expect_equal(trapezoid_x(0:4, y), by_hand)
  odd <- c(1, 4, 9, 16, 25)
  expect_equal(simpson(odd, 1), (1 / 3) * (odd[1] + 4 * odd[2] + 2 * odd[3] + 4 * odd[4] + odd[5]))
})

test_that("Given partial sums of a series, when epsilon_limit runs, then it finds the limit", {
  terms <- cumsum((-1)^(0:7) / (2 * (0:7) + 1))
  expect_equal(epsilon_limit(terms)$value, pi / 4, tolerance = 1e-3)
})

test_that("Given the library, when asked for settings, then it gives them", {
  o <- default_options()
  expect_named(o, c("epsabs", "epsrel", "max_evaluations"))
  expect_true(is.character(library_version()))
  expect_true(8 %in% gauss_legendre_orders())
})

test_that("Given input the C library rejects, when a function is called, then R gets an error", {
  expect_error(qag(square, 0, Inf), class = "ricemath_quad_error")
  expect_error(qag(square, 0, 1, limit = 7), class = "ricemath_quad_error")
  expect_error(gauss_legendre(square, 0, 1, 0), class = "ricemath_quad_error")
  expect_error(trapezoid(numeric(0), 1), class = "ricemath_quad_error")
  expect_error(epsilon_limit(numeric(0)), class = "ricemath_quad_error")
  # The session is still alive and later calls work.
  expect_equal(gauss_legendre(square, 0, 1, 8), third, tolerance = 1e-12)
})

test_that("Given a function that fails or returns a bad value, then R gets an error", {
  expect_error(qags(function(x) stop("boom"), 0, 1), "f stopped", class = "ricemath_quad_error")
  expect_error(qags(function(x) c(1, 2), 0, 1), class = "ricemath_quad_error")
  expect_error(qags(function(x) "a", 0, 1), class = "ricemath_quad_error")
  expect_error(qags(function(x) NaN, 0, 1), class = "ricemath_quad_error")
  expect_error(gauss_legendre(function(x) Inf, 0, 1, 8), class = "ricemath_quad_error")
})

test_that("Given wrong types or sizes, then R stops the call before the C library", {
  expect_error(qag(1, 0, 1), "function")
  expect_error(qag(square, "a", 1), "one number")
  expect_error(qag(square, 0, 1, pair = 22), "pair")
  expect_error(trapezoid_x(1:3, 1:4), "same length")
  expect_error(qag(square, 0, 1, options = list()), "options")
  expect_error(qag(square, 0, 1, limit = -1), "whole number")
})

test_that("Given the common reference rows, when the principal value runs, then it agrees with the Rust test", {
  path <- file.path("..", "..", "..", "tests", "fixtures", "principal_value.tsv")
  skip_if_not(file.exists(path))
  rows <- read.delim(path, comment.char = "#", colClasses = "character")
  valid <- 0L
  invalid <- 0L
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    n <- as.integer(r$n)
    f <- switch(r$kind, const = function(x) 1, pow = function(x) x^n, exp = function(x) exp(x),
                function(x) 1 / (1 + x * x))
    ea <- as.numeric(r$epsabs)
    er <- as.numeric(r$epsrel)
    opt <- list(epsabs = ea, epsrel = er, max_evaluations = 200000)
    run <- function() {
      if (r$routine == "cpv") {
        cauchy_pv(f, as.numeric(r$a), as.numeric(r$b), as.numeric(r$c), 200L, opt)
      } else {
        cauchy_pv_infinite(f, as.numeric(r$c), 200L, opt)
      }
    }
    if (r$expect == "invalid") {
      expect_error(run(), class = "ricemath_quad_error")
      invalid <- invalid + 1L
      next
    }
    want <- as.numeric(r$o)
    got <- run()
    tol <- 4 * max(ea, er * abs(want)) + 1e-12 * max(1, abs(want))
    expect_lte(abs(got$value - want), tol)
    expect_gte(got$abserr, abs(got$value - want))
    valid <- valid + 1L
  }
  expect_gte(valid, 30L)
  expect_identical(invalid, 5L)
})

test_that("Given the plain call and a failing callback, then the value is ln 3 and R gets an error", {
  expect_equal(cauchy_pv(function(x) 1, 0, 1, 0.25)$value, log(3), tolerance = 1e-9)
  expect_error(cauchy_pv(function(x) stop("boom"), 0, 1, 0.5), "f stopped",
               class = "ricemath_quad_error")
  expect_error(cauchy_pv_infinite(function(x) stop("boom"), 0.5), class = "ricemath_quad_error")
})

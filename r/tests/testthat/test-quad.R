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

fixture <- function(name) {
  path <- file.path("..", "..", "..", "tests", "fixtures", name)
  skip_if_not(file.exists(path))
  read.delim(path, comment.char = "#", colClasses = "character")
}

test_that("Given the oscillatory rows, when ooura and filon run, then they agree with the Rust test", {
  rows <- fixture("oscillatory.tsv")
  fam <- list(inv_x = function(x) 1 / x, inv_sqrt_x = function(x) 1 / sqrt(x),
              rational = function(x) 1 / (1 + x * x), poly_x = function(x) x,
              poly_quartic = function(x) 1 - 2 * x + 3 * x * x + 0.5 * x^4, exp = exp)
  opt <- list(epsabs = 1e-11, epsrel = 1e-11, max_evaluations = 200000)
  seen <- c(ooura_sin = 0L, ooura_cos = 0L, filon_sin = 0L, filon_cos = 0L)
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    f <- fam[[r$family]]
    w <- as.numeric(r$w)
    want <- as.numeric(r$o)
    b <- as.numeric(r$b)
    if (is.infinite(b)) {
      name <- paste0("ooura_", r$kind)
      got <- (if (r$kind == "sin") ooura_sin else ooura_cos)(f, w, opt)
    } else {
      name <- paste0("filon_", r$kind)
      got <- (if (r$kind == "sin") filon_sin else filon_cos)(f, as.numeric(r$a), b, w, opt)
    }
    seen[[name]] <- seen[[name]] + 1L
    expect_identical(got$status, "converged")
    expect_lte(abs(got$value - want), 1e-8 * max(1, abs(want)))
  }
  expect_true(all(seen > 0L))
  expect_error(ooura_sin(square, 0), class = "ricemath_quad_error")
  expect_error(filon_sin(square, 0, Inf, 1), class = "ricemath_quad_error")
})

test_that("Given the cubature rows, when cubature and the simplex rules run, then they agree with the Rust test", {
  rows <- fixture("cubature.tsv")
  unit_tri <- c(0, 0, 1, 0, 0, 1)
  unit_tet <- c(0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1)
  boxes <- 0L
  simplexes <- 0L
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    want <- as.numeric(r$o)
    e <- suppressWarnings(as.integer(strsplit(sub("^[a-z]+_", "", r$key), "_")[[1L]]))
    if (startsWith(r$key, "mono_")) {
      n <- as.integer(r$n)
      got <- cubature(function(x) prod(x^e), rep(0, n), rep(1, n))
      expect_lte(abs(got$value - want), 1e-13)
      boxes <- boxes + 1L
    } else if (startsWith(r$key, "trimono_")) {
      f <- function(x) x[1L]^e[1L] * x[2L]^e[2L]
      expect_lte(abs(triangle_gauss(f, unit_tri, 4) - want), 1e-15)
      if (sum(e) <= 2L) expect_lte(abs(triangle_sym2(f, unit_tri) - want), 1e-15)
      simplexes <- simplexes + 1L
    } else if (startsWith(r$key, "tetmono_")) {
      f <- function(x) x[1L]^e[1L] * x[2L]^e[2L] * x[3L]^e[3L]
      expect_lte(abs(tetrahedron_gauss(f, unit_tet, 4) - want), 1e-15)
      if (sum(e) <= 2L) expect_lte(abs(tetrahedron_sym2(f, unit_tet) - want), 1e-15)
      simplexes <- simplexes + 1L
    }
  }
  expect_gte(boxes, 8L)
  expect_gte(simplexes, 6L)
  # A matrix with one corner per row is the same as the flat vector.
  expect_equal(triangle_sym2(function(x) x[1L] * x[2L], matrix(unit_tri, ncol = 2, byrow = TRUE)), 1 / 24)
})

test_that("Given invalid input, when cubature and the simplex rules run, then R gets an error", {
  never <- function(x) stop("f called")
  expect_error(cubature(never, 0, 1), class = "ricemath_quad_error")
  expect_error(cubature(never, c(0, 0), 1), "same length")
  expect_error(triangle_sym2(never, c(0, 0, 1, 0, NaN, 1)), class = "ricemath_quad_error")
  expect_error(triangle_sym2(never, c(0, 0, 1)), "3 corners")
  expect_error(triangle_gauss(never, c(0, 0, 1, 0, 0, 1), 21), class = "ricemath_quad_error")
  expect_error(tetrahedron_gauss(never, rep(0, 12), 0), class = "ricemath_quad_error")
  expect_error(tetrahedron_sym2(function(x) 1, c(0, 0, 0, 1, 0, 0, 0, Inf, 0, 0, 0, 1)),
               class = "ricemath_quad_error")
})

test_that("Given the sample rows, when the weights and running integrals run, then they agree with the Rust test", {
  rows <- fixture("samples.tsv")
  seen <- 0L
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    y <- as.numeric(strsplit(r$ys, ",")[[1L]])
    want <- as.numeric(r$o)
    tol <- as.numeric(r$tol)
    x <- if (r$xs == "-") (seq_along(y) - 1) * as.numeric(r$dx) else as.numeric(strsplit(r$xs, ",")[[1L]])
    if (r$rule == "trapezoid" || r$rule == "trapezoid_x") {
      expect_lte(abs(sum(weights_trapezoid_x(x) * y) - want), 2 * tol)
      expect_lte(abs(cumulative_trapezoid_x(x, y)[length(y)] - want), 2 * tol)
      if (r$xs == "-") {
        expect_lte(abs(cumulative_trapezoid(y, as.numeric(r$dx))[length(y)] - want), 2 * tol)
      }
      seen <- seen + 1L
    } else if (r$rule == "simpson" && length(y) %% 2L == 1L) {
      expect_lte(abs(simpson_x(x, y) - want), 2 * tol)
      expect_lte(abs(sum(weights_simpson_x(x) * y) - want), 2 * tol)
      seen <- seen + 1L
    }
  }
  expect_gte(seen, 50L)
  # The running Simpson integral ends near the value of the plain rule (it is a different scheme).
  xs <- 0:8 / 8
  expect_equal(cumulative_simpson_x(xs, xs^2)[9L], 1 / 3, tolerance = 1e-12)
  expect_equal(cumulative_simpson_x(xs, xs)[1L], 0)
  w <- weights_between(c(0, 1, 2, 3, 4), 0.5, 3.5)
  expect_equal(sum(w * c(0, 1, 2, 3, 4)), 0.5 * (3.5^2 - 0.5^2), tolerance = 1e-12)
})

test_that("Given samples with an uncertainty, when the uncertain forms run, then they give a value and an uncertainty", {
  x <- c(0, 1, 2, 3, 4)
  y <- c(1, 1, 3, 1, 1)
  u <- rep(0.1, 5)
  t <- trapezoid_x_u(x, y, u)
  expect_named(t, c("value", "uncertainty"))
  expect_equal(t$value, trapezoid_x(x, y))
  expect_gt(t$uncertainty, 0)
  s <- simpson_x_u(x, y, u)
  expect_equal(s$value, simpson_x(x, y))
  xy <- trapezoid_xy_u(x, rep(0.01, 5), y, u)
  expect_equal(xy$value, t$value)
  expect_gte(xy$uncertainty, t$uncertainty)
  w <- weights_trapezoid_x(x)
  c1 <- integral_u_with_common(w, y, u, 0)
  expect_equal(c1$value, t$value)
  cov <- diag(u^2)
  expect_equal(integral_u_cov(w, y, cov)$uncertainty, t$uncertainty, tolerance = 1e-12)
  p <- peak_area_with_baseline(x, y, u, 1, 3, 1)
  expect_equal(p$value, 2)
  expect_error(trapezoid_x_u(x, y, u[-1]), "same length", class = "ricemath_quad_error")
  expect_error(trapezoid_x_u(1, 1, 0.1), class = "ricemath_quad_error")
  expect_error(integral_u_cov(w, y, diag(2)), "square matrix", class = "ricemath_quad_error")
  expect_error(peak_area_with_baseline(x, y, u, 3, 1, 1), class = "ricemath_quad_error")
  expect_error(weights_trapezoid_x(c(0, 0)), class = "ricemath_quad_error")
  expect_error(simpson_x(1:3, 1:4), "same length", class = "ricemath_quad_error")
})

test_that("Given the C header, when the exports of the package are compared, then each C function is in R or in the list of exceptions", {
  path <- file.path("..", "..", "..", "capi", "include", "ricemath_quad.h")
  skip_if_not(file.exists(path))
  header <- paste(readLines(path), collapse = "\n")
  found <- regmatches(header, gregexpr("rm_quad_[a-z0-9_]+\\(", header))[[1L]]
  names <- unique(sub("\\($", "", sub("^rm_quad_", "", found)))
  names <- names[!grepl("_f32$", names)]
  # Each name that R does not export has a reason.
  exceptions <- c(
    code_name = "R builds its error text from the C code itself",
    error_kind = "the error value holds the kind",
    error_kind_name = "the error value holds the kind",
    status_name = "the result list holds the status as a string",
    options_default = "default_options() calls it",
    version = "library_version() calls it",
    gauss_legendre_order = "gauss_legendre_orders() calls it",
    gauss_legendre_order_count = "gauss_legendre_orders() calls it",
    pair_points = "the pair argument takes the number of points itself"
  )
  missing <- names[!(names %in% getNamespaceExports("ricemathquad")) & !(names %in% names(exceptions))]
  expect_identical(missing, character(0), info = paste("not in R:", paste(missing, collapse = ", ")))
})

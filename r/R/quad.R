# Integration functions. Each one checks the type of its arguments, calls the C library
# and turns a failure code into an R error of class "ricemath_quad_error".

PAIRS <- c("15" = 1L, "21" = 2L, "31" = 3L, "41" = 4L, "51" = 5L, "61" = 6L)

fail <- function(message, call = sys.call(-1L), failure = NULL) {
  cond <- structure(
    class = c("ricemath_quad_error", "error", "condition"),
    list(message = message, call = call, failure = failure)
  )
  stop(cond)
}

check_failure <- function(res, call = sys.call(-1L)) {
  if (!inherits(res, "rm_failure")) {
    return(res)
  }
  if (isTRUE(res$callback_failed)) {
    msg <- "f stopped with an error or did not return one number"
  } else {
    msg <- paste0(res$kind, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
  }
  fail(msg, call, unclass(res))
}

check_fn <- function(f) {
  if (!is.function(f)) fail("f must be a function", sys.call(-2L))
  f
}

check_num <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L) {
    fail(paste0(name, " must be one number"), sys.call(-2L))
  }
  as.double(x)
}

check_vec <- function(x, name) {
  if (!is.numeric(x)) fail(paste0(name, " must be a numeric vector"), sys.call(-2L))
  as.double(x)
}

check_int <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L || is.na(x) || x != round(x) || x < 0 || x > 2147483647) {
    fail(paste0(name, " must be one whole number"), sys.call(-2L))
  }
  as.integer(x)
}

pair_key <- function(pair) {
  p <- check_int(pair, "pair")
  key <- PAIRS[as.character(p)]
  if (is.na(key)) fail("pair must be 15, 21, 31, 41, 51 or 61", sys.call(-2L))
  unname(key)
}

options_vec <- function(options) {
  ok <- is.list(options) && all(c("epsabs", "epsrel", "max_evaluations") %in% names(options))
  if (!ok) fail("options must be a list from default_options()", sys.call(-2L))
  v <- c(check_num(options$epsabs, "epsabs"), check_num(options$epsrel, "epsrel"),
         check_num(options$max_evaluations, "max_evaluations"))
  if (is.na(v[3L]) || v[3L] < 0 || v[3L] > 4294967295 || v[3L] != round(v[3L])) {
    fail("max_evaluations must be a whole number from 0 to 4294967295", sys.call(-2L))
  }
  v
}

integral <- function(method, f, a, b, pair, limit, points, options) {
  res <- .Call(C_integral, method, check_fn(f), check_num(a, "a"), check_num(b, "b"),
               pair, limit, points, options_vec(options))
  check_failure(res, sys.call(-1L))
}

#' The default accuracy: a list with epsabs, epsrel and max_evaluations.
default_options <- function() {
  v <- .Call(C_options_default)
  list(epsabs = v[1L], epsrel = v[2L], max_evaluations = v[3L])
}

#' The version of the C library.
library_version <- function() .Call(C_version)

qag <- function(f, a, b, pair = 21L, limit = 200L, options = default_options()) {
  integral(1L, f, a, b, pair_key(pair), check_int(limit, "limit"), numeric(0), options)
}

qags <- function(f, a, b, limit = 200L, options = default_options()) {
  integral(2L, f, a, b, 0L, check_int(limit, "limit"), numeric(0), options)
}

qagi <- function(f, a, b, limit = 200L, options = default_options()) {
  integral(3L, f, a, b, 0L, check_int(limit, "limit"), numeric(0), options)
}

qagp <- function(f, a, b, points, limit = 200L, options = default_options()) {
  integral(4L, f, a, b, 0L, check_int(limit, "limit"), check_vec(points, "points"), options)
}

# Cauchy principal value of the integral of f(x) / (x - c); f has no 1 / (x - c) factor.
cauchy_pv <- function(f, a, b, c, limit = 200L, options = default_options()) {
  integral(10L, f, a, b, 0L, check_int(limit, "limit"), check_num(c, "c"), options)
}

cauchy_pv_infinite <- function(f, c, limit = 200L, options = default_options()) {
  integral(11L, f, 0, 0, 0L, check_int(limit, "limit"), check_num(c, "c"), options)
}

tanh_sinh <- function(f, a, b, options = default_options()) {
  integral(5L, f, a, b, 0L, 0L, numeric(0), options)
}

exp_sinh <- function(f, a, b, options = default_options()) {
  integral(6L, f, a, b, 0L, 0L, numeric(0), options)
}

sinh_sinh <- function(f, options = default_options()) {
  integral(7L, f, 0, 0, 0L, 0L, numeric(0), options)
}

romberg <- function(f, a, b, options = default_options()) {
  integral(8L, f, a, b, 0L, 0L, numeric(0), options)
}

adaptive_simpson <- function(f, a, b, options = default_options()) {
  integral(9L, f, a, b, 0L, 0L, numeric(0), options)
}

gauss_legendre <- function(f, a, b, n) {
  res <- .Call(C_gauss_legendre, check_fn(f), check_num(a, "a"), check_num(b, "b"),
               check_int(n, "n"))
  check_failure(res, sys.call())
}

gauss_legendre_orders <- function() as.integer(.Call(C_orders))

gauss_kronrod <- function(f, a, b, pair = 21L) {
  res <- .Call(C_gauss_kronrod, check_fn(f), check_num(a, "a"), check_num(b, "b"),
               pair_key(pair))
  check_failure(res, sys.call())
}

trapezoid <- function(y, dx) {
  res <- .Call(C_sampled, 1L, numeric(0), check_vec(y, "y"), check_num(dx, "dx"))
  check_failure(res, sys.call())
}

trapezoid_x <- function(x, y) {
  x <- check_vec(x, "x")
  y <- check_vec(y, "y")
  if (length(x) != length(y)) fail("x and y must have the same length", sys.call())
  res <- .Call(C_sampled, 2L, x, y, 0)
  check_failure(res, sys.call())
}

simpson <- function(y, dx) {
  res <- .Call(C_sampled, 3L, numeric(0), check_vec(y, "y"), check_num(dx, "dx"))
  check_failure(res, sys.call())
}

epsilon_limit <- function(terms) {
  res <- .Call(C_epsilon_limit, check_vec(terms, "terms"))
  check_failure(res, sys.call())
}

# Oscillating integrals. routine: 0 ooura_sin, 1 ooura_cos, 2 filon_sin, 3 filon_cos.
oscillating <- function(routine, f, a, b, omega, options) {
  res <- .Call(C_oscillating, routine, check_fn(f), check_num(a, "a"), check_num(b, "b"),
               check_num(omega, "omega"), options_vec(options))
  check_failure(res, sys.call(-1L))
}

ooura_sin <- function(f, omega, options = default_options()) oscillating(0L, f, 0, 0, omega, options)

ooura_cos <- function(f, omega, options = default_options()) oscillating(1L, f, 0, 0, omega, options)

filon_sin <- function(f, a, b, omega, options = default_options()) {
  oscillating(2L, f, a, b, omega, options)
}

filon_cos <- function(f, a, b, omega, options = default_options()) {
  oscillating(3L, f, a, b, omega, options)
}

# Integral over a box of 2 to 8 dimensions; f gets one numeric vector.
cubature <- function(f, lower, upper, limit = 50L, options = default_options()) {
  lower <- check_vec(lower, "lower")
  upper <- check_vec(upper, "upper")
  if (length(lower) != length(upper)) fail("lower and upper must have the same length", sys.call())
  res <- .Call(C_cubature, check_fn(f), lower, upper, check_int(limit, "limit"),
               options_vec(options))
  check_failure(res, sys.call())
}

# Rules on a triangle (3 corners of 2 values) or tetrahedron (4 corners of 3 values).
# v is a numeric vector of the corners one after the other, or a matrix with one corner per row.
simplex <- function(routine, f, v, corners, dim, order) {
  v <- check_vec(if (is.matrix(v)) t(v) else v, "v")
  if (length(v) != corners * dim) {
    fail(paste0("v must hold ", corners, " corners of ", dim, " numbers"), sys.call(-1L))
  }
  res <- .Call(C_simplex, routine, check_fn(f), v, order)
  check_failure(res, sys.call(-1L))
}

triangle_sym2 <- function(f, v) simplex(0L, f, v, 3L, 2L, 0L)

tetrahedron_sym2 <- function(f, v) simplex(1L, f, v, 4L, 3L, 0L)

triangle_gauss <- function(f, v, order) simplex(2L, f, v, 3L, 2L, check_int(order, "order"))

tetrahedron_gauss <- function(f, v, order) simplex(3L, f, v, 4L, 3L, check_int(order, "order"))

# Functions of measured data: one call of the C wrapper. a to d are the arrays, s two numbers,
# i three counts. Every array that is used must have the length of the first one.
sampled_ext <- function(op, a, b = numeric(0), c = numeric(0), d = numeric(0), s = c(0, 0),
                        i = c(0L, 0L, 0L), call = sys.call(-1L)) {
  arrays <- if (op == 9L) list(b) else list(b, c, d)
  for (arr in arrays) {
    if (length(arr) != 0L && length(arr) != length(a)) fail("the arrays must have the same length", call)
  }
  res <- .Call(C_sampled_ext, op, a, b, c, d, as.double(s), as.integer(i))
  check_failure(res, call)
}

weights_trapezoid_x <- function(x) sampled_ext(0L, check_vec(x, "x"))

cumulative_trapezoid_x <- function(x, y) {
  sampled_ext(1L, check_vec(x, "x"), check_vec(y, "y"))
}

cumulative_trapezoid <- function(y, dx) sampled_ext(2L, check_vec(y, "y"), s = c(check_num(dx, "dx"), 0))

weights_simpson_x <- function(x) sampled_ext(3L, check_vec(x, "x"))

cumulative_simpson_x <- function(x, y) sampled_ext(4L, check_vec(x, "x"), check_vec(y, "y"))

weights_between <- function(x, a, b) {
  sampled_ext(5L, check_vec(x, "x"), s = c(check_num(a, "a"), check_num(b, "b")))
}

simpson_x <- function(x, y) {
  x <- check_vec(x, "x")
  y <- check_vec(y, "y")
  if (length(x) != length(y)) fail("x and y must have the same length", sys.call())
  sampled_ext(6L, x, y)
}

# The forms with an uncertainty give list(value, uncertainty).
trapezoid_x_u <- function(x, y, u_y) {
  sampled_ext(7L, check_vec(x, "x"), check_vec(y, "y"), check_vec(u_y, "u_y"))
}

simpson_x_u <- function(x, y, u_y) {
  sampled_ext(8L, check_vec(x, "x"), check_vec(y, "y"), check_vec(u_y, "u_y"))
}

trapezoid_xy_u <- function(x, u_x, y, u_y) {
  sampled_ext(11L, check_vec(x, "x"), check_vec(u_x, "u_x"), check_vec(y, "y"), check_vec(u_y, "u_y"))
}

integral_u_with_common <- function(weights, y, u_y, u_common) {
  sampled_ext(10L, check_vec(weights, "weights"), check_vec(y, "y"), check_vec(u_y, "u_y"),
              s = c(check_num(u_common, "u_common"), 0))
}

# cov is an n by n matrix.
integral_u_cov <- function(weights, y, cov) {
  weights <- check_vec(weights, "weights")
  if (!is.matrix(cov) || nrow(cov) != length(weights) || ncol(cov) != length(weights)) {
    fail("cov must be a square matrix with one row per weight", sys.call())
  }
  sampled_ext(9L, weights, check_vec(y, "y"), as.double(t(cov)), call = sys.call())
}

peak_area_with_baseline <- function(x, y, u_y, i_start, i_end, n_base) {
  sampled_ext(12L, check_vec(x, "x"), check_vec(y, "y"), check_vec(u_y, "u_y"),
              i = c(check_int(i_start, "i_start"), check_int(i_end, "i_end"), check_int(n_base, "n_base")))
}

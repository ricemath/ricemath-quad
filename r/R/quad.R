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

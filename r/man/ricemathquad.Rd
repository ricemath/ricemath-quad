\name{ricemathquad}
\alias{ricemathquad}
\alias{qag}
\alias{qags}
\alias{qagi}
\alias{qagp}
\alias{cauchy_pv}
\alias{cauchy_pv_infinite}
\alias{tanh_sinh}
\alias{exp_sinh}
\alias{sinh_sinh}
\alias{romberg}
\alias{adaptive_simpson}
\alias{gauss_legendre}
\alias{gauss_kronrod}
\alias{trapezoid}
\alias{trapezoid_x}
\alias{simpson}
\alias{epsilon_limit}
\alias{default_options}
\alias{gauss_legendre_orders}
\alias{library_version}
\title{Numerical integration with the ricemath-quad C library}
\usage{
qag(f, a, b, pair = 21L, limit = 200L, options = default_options())
qags(f, a, b, limit = 200L, options = default_options())
qagi(f, a, b, limit = 200L, options = default_options())
qagp(f, a, b, points, limit = 200L, options = default_options())
cauchy_pv(f, a, b, c, limit = 200L, options = default_options())
cauchy_pv_infinite(f, c, limit = 200L, options = default_options())
tanh_sinh(f, a, b, options = default_options())
exp_sinh(f, a, b, options = default_options())
sinh_sinh(f, options = default_options())
romberg(f, a, b, options = default_options())
adaptive_simpson(f, a, b, options = default_options())
gauss_legendre(f, a, b, n)
gauss_kronrod(f, a, b, pair = 21L)
trapezoid(y, dx)
trapezoid_x(x, y)
simpson(y, dx)
epsilon_limit(terms)
default_options()
gauss_legendre_orders()
library_version()
}
\arguments{
  \item{f}{A function. It takes one number and returns one finite number.}
  \item{a, b}{The ends of the interval, in the units of the input of \code{f}.
    \code{qagi} and \code{exp_sinh} accept an infinite end.}
  \item{pair}{The Gauss-Kronrod rule size: 15, 21, 31, 41, 51 or 61.}
  \item{limit}{The most parts the interval may be split into: 50, 200 or 1000.}
  \item{options}{A list from \code{default_options()} with \code{epsabs},
    \code{epsrel} and \code{max_evaluations}.}
  \item{points}{Break points inside the interval, where the curve is not smooth.}
  \item{n}{The Gauss-Legendre order. See \code{gauss_legendre_orders()}.}
  \item{x, y}{Measured positions and values, as numeric vectors of the same length.}
  \item{dx}{The spacing of equally spaced samples.}
  \item{terms}{The first terms of a sequence, as a numeric vector.}
}
\value{
The integration functions return a list with \code{value}, \code{abserr},
\code{evaluations}, \code{steps} and \code{status}. \code{gauss_legendre},
\code{trapezoid}, \code{trapezoid_x} and \code{simpson} return one number.
\code{gauss_kronrod} returns a list with \code{result}, \code{abserr},
\code{resabs}, \code{resasc} and \code{evaluations}. \code{epsilon_limit} returns a
list with \code{value} and \code{abserr}.
}
\description{
Each function calls the C library. When the library rejects the input, or when
\code{f} fails, the function stops with an error of class
\code{ricemath_quad_error}. The R session goes on.
}
\examples{
\dontrun{
qags(function(x) x * x, 0, 1)$value
}
}

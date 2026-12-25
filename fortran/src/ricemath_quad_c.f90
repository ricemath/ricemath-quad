!> Raw iso_c_binding declarations of the C library (capi/include/ricemath_quad.h).
!> Every name is the C name. Use module ricemath_quad for the Fortran calls.
module ricemath_quad_c
  use, intrinsic :: iso_c_binding
  implicit none
  private

  public :: rm_quad_error_detail, rm_quad_options, rm_quad_integral, rm_quad_rule
  public :: rm_quad_extrapolation, rm_quad_options_f32, rm_quad_integral_f32
  public :: rm_quad_rule_f32, rm_quad_extrapolation_f32, rm_quad_uncertain, rm_quad_uncertain_f32

  integer(c_int32_t), parameter, public :: RM_QUAD_OK = 0
  integer(c_int32_t), parameter, public :: RM_QUAD_NON_FINITE_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_QUAD_INVALID_INPUT = 3
  integer(c_int32_t), parameter, public :: RM_QUAD_NULL_POINTER = 5
  integer(c_int32_t), parameter, public :: RM_QUAD_PANIC = 6
  integer(c_int32_t), parameter, public :: RM_QUAD_UNKNOWN_ERROR = 7
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK15 = 1
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK21 = 2
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK31 = 3
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK41 = 4
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK51 = 5
  integer(c_int32_t), parameter, public :: RM_QUAD_PAIR_GK61 = 6

  type, bind(c) :: rm_quad_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type

  type, bind(c) :: rm_quad_options
    real(c_double) :: epsabs = 0
    real(c_double) :: epsrel = 0
    integer(c_int32_t) :: max_evaluations = 0
  end type
  type, bind(c) :: rm_quad_integral
    real(c_double) :: value = 0
    real(c_double) :: abserr = 0
    integer(c_int32_t) :: evaluations = 0
    integer(c_int32_t) :: steps = 0
    integer(c_int32_t) :: status = 0
  end type
  type, bind(c) :: rm_quad_rule
    real(c_double) :: result = 0
    real(c_double) :: abserr = 0
    real(c_double) :: resabs = 0
    real(c_double) :: resasc = 0
    integer(c_int32_t) :: evaluations = 0
  end type
  type, bind(c) :: rm_quad_extrapolation
    real(c_double) :: value = 0
    real(c_double) :: abserr = 0
  end type
  type, bind(c) :: rm_quad_options_f32
    real(c_float) :: epsabs = 0
    real(c_float) :: epsrel = 0
    integer(c_int32_t) :: max_evaluations = 0
  end type
  type, bind(c) :: rm_quad_integral_f32
    real(c_float) :: value = 0
    real(c_float) :: abserr = 0
    integer(c_int32_t) :: evaluations = 0
    integer(c_int32_t) :: steps = 0
    integer(c_int32_t) :: status = 0
  end type
  type, bind(c) :: rm_quad_rule_f32
    real(c_float) :: result = 0
    real(c_float) :: abserr = 0
    real(c_float) :: resabs = 0
    real(c_float) :: resasc = 0
    integer(c_int32_t) :: evaluations = 0
  end type
  type, bind(c) :: rm_quad_extrapolation_f32
    real(c_float) :: value = 0
    real(c_float) :: abserr = 0
  end type

  type, bind(c) :: rm_quad_uncertain
    real(c_double) :: value = 0
    real(c_double) :: uncertainty = 0
  end type
  type, bind(c) :: rm_quad_uncertain_f32
    real(c_float) :: value = 0
    real(c_float) :: uncertainty = 0
  end type
  public :: rm_quad_options_default, rm_quad_gauss_legendre, rm_quad_gauss_kronrod
  public :: rm_quad_cauchy_pv, rm_quad_cauchy_pv_infinite, rm_quad_cauchy_pv_f32
  public :: rm_quad_cauchy_pv_infinite_f32
  public :: rm_quad_qag, rm_quad_qags, rm_quad_qagi, rm_quad_qagp, rm_quad_tanh_sinh
  public :: rm_quad_exp_sinh, rm_quad_sinh_sinh, rm_quad_romberg, rm_quad_adaptive_simpson
  public :: rm_quad_trapezoid, rm_quad_trapezoid_x, rm_quad_simpson, rm_quad_epsilon_limit
  public :: rm_quad_options_default_f32, rm_quad_gauss_legendre_f32
  public :: rm_quad_gauss_kronrod_f32, rm_quad_qag_f32, rm_quad_qags_f32, rm_quad_qagi_f32
  public :: rm_quad_qagp_f32, rm_quad_tanh_sinh_f32, rm_quad_exp_sinh_f32
  public :: rm_quad_sinh_sinh_f32, rm_quad_romberg_f32, rm_quad_adaptive_simpson_f32
  public :: rm_quad_trapezoid_f32, rm_quad_trapezoid_x_f32, rm_quad_simpson_f32
  public :: rm_quad_epsilon_limit_f32, rm_quad_gauss_legendre_order_count
  public :: rm_quad_gauss_legendre_order, rm_quad_pair_points, rm_quad_code_name
  public :: rm_quad_error_kind, rm_quad_error_kind_name, rm_quad_status_name, rm_quad_version

  public :: rm_quad_weights_trapezoid_x, rm_quad_weights_trapezoid_x_f32, rm_quad_weights_simpson_x
  public :: rm_quad_weights_simpson_x_f32, rm_quad_cumulative_trapezoid_x, rm_quad_cumulative_trapezoid_x_f32
  public :: rm_quad_cumulative_simpson_x, rm_quad_cumulative_simpson_x_f32, rm_quad_cumulative_trapezoid
  public :: rm_quad_cumulative_trapezoid_f32, rm_quad_weights_between, rm_quad_weights_between_f32
  public :: rm_quad_simpson_x, rm_quad_simpson_x_f32, rm_quad_trapezoid_x_u
  public :: rm_quad_trapezoid_x_u_f32, rm_quad_simpson_x_u, rm_quad_simpson_x_u_f32
  public :: rm_quad_integral_u_cov, rm_quad_integral_u_cov_f32, rm_quad_integral_u_with_common
  public :: rm_quad_integral_u_with_common_f32, rm_quad_trapezoid_xy_u, rm_quad_trapezoid_xy_u_f32
  public :: rm_quad_peak_area_with_baseline, rm_quad_peak_area_with_baseline_f32, rm_quad_ooura_sin
  public :: rm_quad_ooura_cos, rm_quad_filon_sin, rm_quad_filon_cos
  public :: rm_quad_cubature, rm_quad_triangle_sym2, rm_quad_tetrahedron_sym2
  public :: rm_quad_triangle_gauss, rm_quad_tetrahedron_gauss
  interface
    function rm_quad_options_default(out) bind(c, name="rm_quad_options_default")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_options_default
      type(c_ptr), value :: out
    end function rm_quad_options_default
  end interface
  interface
    function rm_quad_gauss_legendre(f, ctx, a, b, n, out, detail) bind(c, name="rm_quad_gauss_legendre")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_legendre
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_gauss_legendre
  end interface
  interface
    function rm_quad_gauss_kronrod(f, ctx, a, b, pair, out, detail) bind(c, name="rm_quad_gauss_kronrod")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_kronrod
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: pair
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_gauss_kronrod
  end interface
  interface
    function rm_quad_qag(f, ctx, a, b, pair, limit, options, out, detail) bind(c, name="rm_quad_qag")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qag
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: pair
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qag
  end interface
  interface
    function rm_quad_qags(f, ctx, a, b, limit, options, out, detail) bind(c, name="rm_quad_qags")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qags
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qags
  end interface
  interface
    function rm_quad_qagi(f, ctx, a, b, limit, options, out, detail) bind(c, name="rm_quad_qagi")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qagi
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qagi
  end interface
  interface
    function rm_quad_qagp(f, ctx, a, b, points, npoints, limit, options, out, detail) bind(c, name="rm_quad_qagp")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qagp
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: points
      integer(c_size_t), value :: npoints
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qagp
  end interface
  interface
    function rm_quad_tanh_sinh(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_tanh_sinh")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_tanh_sinh
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_tanh_sinh
  end interface
  interface
    function rm_quad_exp_sinh(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_exp_sinh")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_exp_sinh
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_exp_sinh
  end interface
  interface
    function rm_quad_sinh_sinh(f, ctx, options, out, detail) bind(c, name="rm_quad_sinh_sinh")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_sinh_sinh
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_sinh_sinh
  end interface
  interface
    function rm_quad_romberg(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_romberg")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_romberg
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_romberg
  end interface
  interface
    function rm_quad_adaptive_simpson(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_adaptive_simpson")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_adaptive_simpson
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_adaptive_simpson
  end interface
  interface
    function rm_quad_trapezoid(y, n, dx, out, detail) bind(c, name="rm_quad_trapezoid")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_double), value :: dx
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid
  end interface
  interface
    function rm_quad_trapezoid_x(x, y, n, out, detail) bind(c, name="rm_quad_trapezoid_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_x
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_x
  end interface
  interface
    function rm_quad_simpson(y, n, dx, out, detail) bind(c, name="rm_quad_simpson")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_double), value :: dx
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_simpson
  end interface
  interface
    function rm_quad_epsilon_limit(terms, n, out, detail) bind(c, name="rm_quad_epsilon_limit")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_epsilon_limit
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_epsilon_limit
  end interface
  interface
    function rm_quad_options_default_f32(out) bind(c, name="rm_quad_options_default_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_options_default_f32
      type(c_ptr), value :: out
    end function rm_quad_options_default_f32
  end interface
  interface
    function rm_quad_gauss_legendre_f32(f, ctx, a, b, n, out, detail) bind(c, name="rm_quad_gauss_legendre_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_legendre_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_gauss_legendre_f32
  end interface
  interface
    function rm_quad_gauss_kronrod_f32(f, ctx, a, b, pair, out, detail) bind(c, name="rm_quad_gauss_kronrod_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_kronrod_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: pair
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_gauss_kronrod_f32
  end interface
  interface
    function rm_quad_qag_f32(f, ctx, a, b, pair, limit, options, out, detail) bind(c, name="rm_quad_qag_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qag_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: pair
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qag_f32
  end interface
  interface
    function rm_quad_qags_f32(f, ctx, a, b, limit, options, out, detail) bind(c, name="rm_quad_qags_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qags_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qags_f32
  end interface
  interface
    function rm_quad_qagi_f32(f, ctx, a, b, limit, options, out, detail) bind(c, name="rm_quad_qagi_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qagi_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qagi_f32
  end interface
  interface
    function rm_quad_qagp_f32(f, ctx, a, b, points, npoints, limit, options, out, detail) bind(c, name="rm_quad_qagp_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_qagp_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: points
      integer(c_size_t), value :: npoints
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_qagp_f32
  end interface
  interface
    function rm_quad_tanh_sinh_f32(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_tanh_sinh_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_tanh_sinh_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_tanh_sinh_f32
  end interface
  interface
    function rm_quad_exp_sinh_f32(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_exp_sinh_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_exp_sinh_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_exp_sinh_f32
  end interface
  interface
    function rm_quad_sinh_sinh_f32(f, ctx, options, out, detail) bind(c, name="rm_quad_sinh_sinh_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_sinh_sinh_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_sinh_sinh_f32
  end interface
  interface
    function rm_quad_romberg_f32(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_romberg_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_romberg_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_romberg_f32
  end interface
  interface
    function rm_quad_adaptive_simpson_f32(f, ctx, a, b, options, out, detail) bind(c, name="rm_quad_adaptive_simpson_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_adaptive_simpson_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_adaptive_simpson_f32
  end interface
  interface
    function rm_quad_trapezoid_f32(y, n, dx, out, detail) bind(c, name="rm_quad_trapezoid_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_f32
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_float), value :: dx
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_f32
  end interface
  interface
    function rm_quad_trapezoid_x_f32(x, y, n, out, detail) bind(c, name="rm_quad_trapezoid_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_x_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_x_f32
  end interface
  interface
    function rm_quad_simpson_f32(y, n, dx, out, detail) bind(c, name="rm_quad_simpson_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson_f32
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_float), value :: dx
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_simpson_f32
  end interface
  interface
    function rm_quad_epsilon_limit_f32(terms, n, out, detail) bind(c, name="rm_quad_epsilon_limit_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_epsilon_limit_f32
      type(c_ptr), value :: terms
      integer(c_size_t), value :: n
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_epsilon_limit_f32
  end interface
  interface
    function rm_quad_gauss_legendre_order_count() bind(c, name="rm_quad_gauss_legendre_order_count")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_legendre_order_count
    end function rm_quad_gauss_legendre_order_count
  end interface
  interface
    function rm_quad_gauss_legendre_order(index) bind(c, name="rm_quad_gauss_legendre_order")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_gauss_legendre_order
      integer(c_int32_t), value :: index
    end function rm_quad_gauss_legendre_order
  end interface
  interface
    function rm_quad_pair_points(pair) bind(c, name="rm_quad_pair_points")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_pair_points
      integer(c_int32_t), value :: pair
    end function rm_quad_pair_points
  end interface
  interface
    function rm_quad_code_name(code) bind(c, name="rm_quad_code_name")
      import
      implicit none
      type(c_ptr) :: rm_quad_code_name
      integer(c_int32_t), value :: code
    end function rm_quad_code_name
  end interface
  interface
    function rm_quad_error_kind(code) bind(c, name="rm_quad_error_kind")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_error_kind
      integer(c_int32_t), value :: code
    end function rm_quad_error_kind
  end interface
  interface
    function rm_quad_error_kind_name(code) bind(c, name="rm_quad_error_kind_name")
      import
      implicit none
      type(c_ptr) :: rm_quad_error_kind_name
      integer(c_int32_t), value :: code
    end function rm_quad_error_kind_name
  end interface
  interface
    function rm_quad_status_name(status) bind(c, name="rm_quad_status_name")
      import
      implicit none
      type(c_ptr) :: rm_quad_status_name
      integer(c_int32_t), value :: status
    end function rm_quad_status_name
  end interface
  interface
    function rm_quad_version() bind(c, name="rm_quad_version")
      import
      implicit none
      type(c_ptr) :: rm_quad_version
    end function rm_quad_version
  end interface
  interface
    function rm_quad_cauchy_pv(f, ctx, a, b, c, limit, options, out, detail) bind(c, name="rm_quad_cauchy_pv")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cauchy_pv
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_cauchy_pv
  end interface
  interface
    function rm_quad_cauchy_pv_infinite(f, ctx, c, limit, options, out, detail) bind(c, name="rm_quad_cauchy_pv_infinite")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cauchy_pv_infinite
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: c
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_cauchy_pv_infinite
  end interface
  interface
    function rm_quad_cauchy_pv_f32(f, ctx, a, b, c, limit, options, out, detail) bind(c, name="rm_quad_cauchy_pv_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cauchy_pv_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: c
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_cauchy_pv_f32
  end interface
  interface
    function rm_quad_cauchy_pv_infinite_f32(f, ctx, c, limit, options, out, detail) bind(c, name="rm_quad_cauchy_pv_infinite_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cauchy_pv_infinite_f32
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: c
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_cauchy_pv_infinite_f32
  end interface
  interface
    function rm_quad_weights_trapezoid_x(x, n, buf, detail) &
         bind(c, name="rm_quad_weights_trapezoid_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_trapezoid_x
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_trapezoid_x
  end interface
  interface
    function rm_quad_weights_trapezoid_x_f32(x, n, buf, detail) &
         bind(c, name="rm_quad_weights_trapezoid_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_trapezoid_x_f32
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_trapezoid_x_f32
  end interface
  interface
    function rm_quad_weights_simpson_x(x, n, buf, detail) &
         bind(c, name="rm_quad_weights_simpson_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_simpson_x
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_simpson_x
  end interface
  interface
    function rm_quad_weights_simpson_x_f32(x, n, buf, detail) &
         bind(c, name="rm_quad_weights_simpson_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_simpson_x_f32
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_simpson_x_f32
  end interface
  interface
    function rm_quad_cumulative_trapezoid_x(x, y, n, buf, detail) &
         bind(c, name="rm_quad_cumulative_trapezoid_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_trapezoid_x
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_trapezoid_x
  end interface
  interface
    function rm_quad_cumulative_trapezoid_x_f32(x, y, n, buf, detail) &
         bind(c, name="rm_quad_cumulative_trapezoid_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_trapezoid_x_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_trapezoid_x_f32
  end interface
  interface
    function rm_quad_cumulative_simpson_x(x, y, n, buf, detail) &
         bind(c, name="rm_quad_cumulative_simpson_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_simpson_x
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_simpson_x
  end interface
  interface
    function rm_quad_cumulative_simpson_x_f32(x, y, n, buf, detail) &
         bind(c, name="rm_quad_cumulative_simpson_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_simpson_x_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_simpson_x_f32
  end interface
  interface
    function rm_quad_cumulative_trapezoid(y, n, dx, buf, detail) &
         bind(c, name="rm_quad_cumulative_trapezoid")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_trapezoid
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_double), value :: dx
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_trapezoid
  end interface
  interface
    function rm_quad_cumulative_trapezoid_f32(y, n, dx, buf, detail) &
         bind(c, name="rm_quad_cumulative_trapezoid_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cumulative_trapezoid_f32
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      real(c_float), value :: dx
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_cumulative_trapezoid_f32
  end interface
  interface
    function rm_quad_weights_between(x, n, a, b, buf, detail) &
         bind(c, name="rm_quad_weights_between")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_between
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_between
  end interface
  interface
    function rm_quad_weights_between_f32(x, n, a, b, buf, detail) &
         bind(c, name="rm_quad_weights_between_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_weights_between_f32
      type(c_ptr), value :: x
      integer(c_size_t), value :: n
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: buf
      type(c_ptr), value :: detail
    end function rm_quad_weights_between_f32
  end interface
  interface
    function rm_quad_simpson_x(x, y, n, result, detail) &
         bind(c, name="rm_quad_simpson_x")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson_x
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_simpson_x
  end interface
  interface
    function rm_quad_simpson_x_f32(x, y, n, result, detail) &
         bind(c, name="rm_quad_simpson_x_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson_x_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_simpson_x_f32
  end interface
  interface
    function rm_quad_trapezoid_x_u(x, y, u_y, n, result, detail) &
         bind(c, name="rm_quad_trapezoid_x_u")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_x_u
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_x_u
  end interface
  interface
    function rm_quad_trapezoid_x_u_f32(x, y, u_y, n, result, detail) &
         bind(c, name="rm_quad_trapezoid_x_u_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_x_u_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_x_u_f32
  end interface
  interface
    function rm_quad_simpson_x_u(x, y, u_y, n, work, result, detail) &
         bind(c, name="rm_quad_simpson_x_u")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson_x_u
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: work
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_simpson_x_u
  end interface
  interface
    function rm_quad_simpson_x_u_f32(x, y, u_y, n, work, result, detail) &
         bind(c, name="rm_quad_simpson_x_u_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_simpson_x_u_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: work
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_simpson_x_u_f32
  end interface
  interface
    function rm_quad_integral_u_cov(weights, y, cov, n, result, detail) &
         bind(c, name="rm_quad_integral_u_cov")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_integral_u_cov
      type(c_ptr), value :: weights
      type(c_ptr), value :: y
      type(c_ptr), value :: cov
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_integral_u_cov
  end interface
  interface
    function rm_quad_integral_u_cov_f32(weights, y, cov, n, result, detail) &
         bind(c, name="rm_quad_integral_u_cov_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_integral_u_cov_f32
      type(c_ptr), value :: weights
      type(c_ptr), value :: y
      type(c_ptr), value :: cov
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_integral_u_cov_f32
  end interface
  interface
    function rm_quad_integral_u_with_common(weights, y, u_y, n, u_common, result, detail) &
         bind(c, name="rm_quad_integral_u_with_common")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_integral_u_with_common
      type(c_ptr), value :: weights
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      real(c_double), value :: u_common
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_integral_u_with_common
  end interface
  interface
    function rm_quad_integral_u_with_common_f32(weights, y, u_y, n, u_common, result, detail) &
         bind(c, name="rm_quad_integral_u_with_common_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_integral_u_with_common_f32
      type(c_ptr), value :: weights
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      real(c_float), value :: u_common
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_integral_u_with_common_f32
  end interface
  interface
    function rm_quad_trapezoid_xy_u(x, u_x, y, u_y, n, result, detail) &
         bind(c, name="rm_quad_trapezoid_xy_u")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_xy_u
      type(c_ptr), value :: x
      type(c_ptr), value :: u_x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_xy_u
  end interface
  interface
    function rm_quad_trapezoid_xy_u_f32(x, u_x, y, u_y, n, result, detail) &
         bind(c, name="rm_quad_trapezoid_xy_u_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_trapezoid_xy_u_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: u_x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_trapezoid_xy_u_f32
  end interface
  interface
    function rm_quad_peak_area_with_baseline(x, y, u_y, n, i_start, i_end, n_base, result, detail) &
         bind(c, name="rm_quad_peak_area_with_baseline")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_peak_area_with_baseline
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      integer(c_size_t), value :: i_start
      integer(c_size_t), value :: i_end
      integer(c_size_t), value :: n_base
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_peak_area_with_baseline
  end interface
  interface
    function rm_quad_peak_area_with_baseline_f32(x, y, u_y, n, i_start, i_end, n_base, result, detail) &
         bind(c, name="rm_quad_peak_area_with_baseline_f32")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_peak_area_with_baseline_f32
      type(c_ptr), value :: x
      type(c_ptr), value :: y
      type(c_ptr), value :: u_y
      integer(c_size_t), value :: n
      integer(c_size_t), value :: i_start
      integer(c_size_t), value :: i_end
      integer(c_size_t), value :: n_base
      type(c_ptr), value :: result
      type(c_ptr), value :: detail
    end function rm_quad_peak_area_with_baseline_f32
  end interface
  interface
    function rm_quad_ooura_sin(f, ctx, omega, options, out, detail) &
         bind(c, name="rm_quad_ooura_sin")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_ooura_sin
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: omega
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_ooura_sin
  end interface
  interface
    function rm_quad_ooura_cos(f, ctx, omega, options, out, detail) &
         bind(c, name="rm_quad_ooura_cos")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_ooura_cos
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: omega
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_ooura_cos
  end interface
  interface
    function rm_quad_filon_sin(f, ctx, a, b, omega, options, out, detail) &
         bind(c, name="rm_quad_filon_sin")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_filon_sin
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: omega
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_filon_sin
  end interface
  interface
    function rm_quad_filon_cos(f, ctx, a, b, omega, options, out, detail) &
         bind(c, name="rm_quad_filon_cos")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_filon_cos
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: omega
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_filon_cos
  end interface
  interface
    function rm_quad_cubature(f, ctx, dimension, lower, upper, limit, options, out, detail) &
         bind(c, name="rm_quad_cubature")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_cubature
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: dimension
      type(c_ptr), value :: lower
      type(c_ptr), value :: upper
      integer(c_int32_t), value :: limit
      type(c_ptr), value :: options
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_cubature
  end interface
  interface
    function rm_quad_triangle_sym2(f, ctx, vertices, out, detail) &
         bind(c, name="rm_quad_triangle_sym2")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_triangle_sym2
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: vertices
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_triangle_sym2
  end interface
  interface
    function rm_quad_tetrahedron_sym2(f, ctx, vertices, out, detail) &
         bind(c, name="rm_quad_tetrahedron_sym2")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_tetrahedron_sym2
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: vertices
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_tetrahedron_sym2
  end interface
  interface
    function rm_quad_triangle_gauss(f, ctx, vertices, order, out, detail) &
         bind(c, name="rm_quad_triangle_gauss")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_triangle_gauss
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: vertices
      integer(c_int32_t), value :: order
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_triangle_gauss
  end interface
  interface
    function rm_quad_tetrahedron_gauss(f, ctx, vertices, order, out, detail) &
         bind(c, name="rm_quad_tetrahedron_gauss")
      import
      implicit none
      integer(c_int32_t) :: rm_quad_tetrahedron_gauss
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      type(c_ptr), value :: vertices
      integer(c_int32_t), value :: order
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
    end function rm_quad_tetrahedron_gauss
  end interface
end module ricemath_quad_c

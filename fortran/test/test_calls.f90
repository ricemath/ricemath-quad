!> Calls every function of the module and checks results against closed forms
!> and error codes. A failed check makes the program stop with a nonzero code.
program test_calls
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf, ieee_negative_inf, &
                                           ieee_quiet_nan
  use ricemath_quad
  implicit none

  real(c_double), parameter :: pi = 3.141592653589793238462643383279502884_c_double
  integer :: failures = 0
  type(rm_quad_options) :: opt
  type(rm_quad_integral) :: res
  type(rm_quad_rule) :: rule
  type(rm_quad_extrapolation) :: res_eps
  type(rm_quad_error_detail) :: detail
  real(c_double) :: v, inf, nan, empty(0)
  integer :: stat, i

  inf = ieee_value(1.0_c_double, ieee_positive_inf)
  nan = ieee_value(1.0_c_double, ieee_quiet_nan)

  call quad_options_default(opt, stat)
  call check(stat == 0, 'options_default returns 0')
  call check(opt%epsabs > 0 .and. opt%epsrel > 0 .and. opt%max_evaluations > 0, &
             'options_default fills the options')

  ! Given each function, when called with a smooth integrand, then it agrees with the closed form.
  call quad_gauss_legendre(fsin, 0.0_c_double, pi, 16, v, stat)
  call check(stat == 0 .and. near(v, 2.0_c_double, 1e-12_c_double), 'gauss_legendre of sin')
  call quad_gauss_kronrod(fsin, 0.0_c_double, pi, RM_QUAD_PAIR_GK21, rule, stat)
  call check(stat == 0 .and. near(rule%result, 2.0_c_double, 1e-12_c_double), 'gauss_kronrod of sin')
  call quad_qag(fsin, 0.0_c_double, pi, RM_QUAD_PAIR_GK21, 50, opt, res, stat)
  call check(stat == 0 .and. res%status == 0 .and. near(res%value, 2.0_c_double, 1e-9_c_double), 'qag of sin')
  call quad_qags(fsqrtinv, 0.0_c_double, 1.0_c_double, 50, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.0_c_double, 1e-8_c_double), 'qags of 1/sqrt(x)')
  call quad_qagi(fexp, 0.0_c_double, inf, 50, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 1.0_c_double, 1e-8_c_double), 'qagi of exp(-x)')
  call quad_qagp(fabsx, -1.0_c_double, 2.0_c_double, [0.0_c_double], 50, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.5_c_double, 1e-8_c_double), 'qagp of |x| with a break point')
  call quad_tanh_sinh(fsqrtinv, 0.0_c_double, 1.0_c_double, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.0_c_double, 1e-8_c_double), 'tanh_sinh of 1/sqrt(x)')
  call quad_exp_sinh(fexp, 0.0_c_double, inf, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 1.0_c_double, 1e-8_c_double), 'exp_sinh of exp(-x)')
  call quad_sinh_sinh(fgauss, opt, res, stat)
  call check(stat == 0 .and. near(res%value, sqrt(pi), 1e-8_c_double), 'sinh_sinh of exp(-x*x)')
  call quad_romberg(fsin, 0.0_c_double, pi, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.0_c_double, 1e-8_c_double), 'romberg of sin')
  call quad_adaptive_simpson(fsin, 0.0_c_double, pi, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.0_c_double, 1e-6_c_double), 'adaptive_simpson of sin')

  ! Sampled rules and the epsilon table.
  call quad_trapezoid([(real(i, c_double), i=0, 4)], 1.0_c_double, v, stat)
  call check(stat == 0 .and. near(v, 8.0_c_double, 1e-14_c_double), 'trapezoid of y = x')
  call quad_trapezoid_x([0.0_c_double, 1.0_c_double, 3.0_c_double], [0.0_c_double, 1.0_c_double, 3.0_c_double], v, stat)
  call check(stat == 0 .and. near(v, 4.5_c_double, 1e-14_c_double), 'trapezoid_x of y = x')
  call quad_simpson([(real(i * i, c_double), i=0, 4)], 1.0_c_double, v, stat)
  call check(stat == 0 .and. near(v, 64.0_c_double / 3.0_c_double, 1e-12_c_double), 'simpson of y = x*x')
  call epsilon_case()
  call float_case()

  ! Given the helpers, when asked for names, then the text is the C text.
  call check(quad_version() /= '', 'version is not empty')
  call check(quad_code_name(0) /= '', 'code_name of 0 is not empty')
  call check(quad_status_name(0) /= '', 'status_name of 0 is not empty')
  call check(quad_error_kind(3 + 256 * 2) == 3, 'error_kind extracts the kind')
  call check(quad_error_kind_name(3) /= '', 'error_kind_name of 3 is not empty')
  call check(quad_gauss_legendre_order_count() > 0, 'gauss_legendre_order_count is positive')
  call check(quad_gauss_legendre_order(0) > 0, 'gauss_legendre_order(0) is positive')
  call check(quad_gauss_legendre_order(100000) == 0, 'gauss_legendre_order of a bad index is 0')
  call check(quad_pair_points(RM_QUAD_PAIR_GK21) == 21, 'pair_points of GK21 is 21')
  call check(quad_pair_points(99) == 0, 'pair_points of a bad pair is 0')

  ! Given input the C library rejects, when called, then the caller gets a status and the program goes on.
  call quad_gauss_kronrod(fsin, 0.0_c_double, pi, 99, rule, stat, detail)
  call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'bad pair gives kind 3')
  call check(len(quad_detail_reason(detail)) > 0, 'bad pair fills the detail reason')
  call quad_gauss_legendre(fsin, 0.0_c_double, pi, 0, v, stat)
  call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'order 0 gives kind 3')
  call quad_qag(fsin, 0.0_c_double, pi, RM_QUAD_PAIR_GK21, 7, opt, res, stat)
  call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'bad workspace limit gives kind 3')
  call quad_qags(fnan, 0.0_c_double, 1.0_c_double, 50, opt, res, stat, detail)
  call check(quad_error_kind(stat) == RM_QUAD_NON_FINITE_VALUE, 'a NaN from the integrand gives kind 2')
  call quad_trapezoid(empty, 1.0_c_double, v, stat)
  call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'an empty list gives kind 3')
  v = 7.0_c_double
  call quad_trapezoid([1.0_c_double], 1.0_c_double, v, stat)
  call check(stat == 0 .and. v == 0.0_c_double, 'one sample gives area 0')
  call quad_trapezoid_x([0.0_c_double, 1.0_c_double], [0.0_c_double, 1.0_c_double, 2.0_c_double], v, stat)
  call check(stat /= 0, 'x and y of different length give an error')
  call quad_simpson([nan, 1.0_c_double, 2.0_c_double], 1.0_c_double, v, stat)
  print '(a,i0)', 'note: simpson with NaN returns ', stat
  v = 7.0_c_double
  call quad_simpson([1.0_c_double, 2.0_c_double], -inf, v, stat)
  print '(a,i0,a,g0)', 'note: simpson with infinite dx returns ', stat, ' result ', v
  call quad_epsilon_limit([1.0_c_double], res_eps, stat)
  print '(a,i0)', 'note: epsilon_limit of one term returns ', stat
  call quad_simpson(empty, 1.0_c_double, v, stat)
  call check(stat /= 0, 'simpson of an empty list is rejected')
  v = 7.0_c_double
  call quad_trapezoid(empty, 1.0_c_double, v, stat)
  call check(stat /= 0 .and. v == 7.0_c_double, 'a failed call leaves the result unchanged')
  call quad_epsilon_limit(real([0.0], c_double), res_eps, stat)
  print '(a,i0)', 'note: epsilon_limit of one zero term returns ', stat

  if (failures > 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'test_calls: all checks passed'

contains

  subroutine epsilon_case()
    type(rm_quad_extrapolation) :: e
    real(c_double) :: terms(8), s
    integer :: k
    s = 0
    do k = 1, 8
      s = s + 0.5_c_double**k
      terms(k) = s
    end do
    call quad_epsilon_limit(terms, e, stat)
    call check(stat == 0 .and. near(e%value, 1.0_c_double, 1e-9_c_double), 'epsilon_limit of a geometric sum')
  end subroutine epsilon_case

  subroutine float_case()
    type(rm_quad_options_f32) :: o
    type(rm_quad_extrapolation_f32) :: e
    real(c_float) :: r, terms(6), s, empty32(0)
    integer :: k
    call quad_options_default_f32(o, stat)
    call check(stat == 0 .and. o%max_evaluations > 0, 'options_default_f32 fills the options')
    call quad_trapezoid_f32([0.0, 1.0, 2.0, 3.0, 4.0], 1.0, r, stat)
    call check(stat == 0 .and. abs(r - 8.0) < 1e-5, 'trapezoid_f32 of y = x')
    call quad_trapezoid_x_f32([0.0, 1.0, 3.0], [0.0, 1.0, 3.0], r, stat)
    call check(stat == 0 .and. abs(r - 4.5) < 1e-5, 'trapezoid_x_f32 of y = x')
    call quad_simpson_f32([0.0, 1.0, 4.0, 9.0, 16.0], 1.0, r, stat)
    call check(stat == 0 .and. abs(r - 64.0 / 3.0) < 1e-4, 'simpson_f32 of y = x*x')
    s = 0
    do k = 1, 6
      s = s + 0.5**k
      terms(k) = s
    end do
    call quad_epsilon_limit_f32(terms, e, stat)
    call check(stat == 0 .and. abs(e%value - 1.0) < 1e-3, 'epsilon_limit_f32 of a geometric sum')
    call quad_trapezoid_f32(empty32, 1.0, r, stat)
    call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'trapezoid_f32 with an empty list gives kind 3')
  end subroutine float_case

  subroutine check(ok, name)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: name
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', name
    end if
  end subroutine check

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    near = abs(a - b) <= tol
  end function near

  function fsin(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = sin(x)
  end function fsin
  function fexp(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = exp(-x)
  end function fexp
  function fsqrtinv(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = 1.0_c_double / sqrt(x)
  end function fsqrtinv
  function fabsx(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = abs(x)
  end function fabsx
  function fgauss(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = exp(-x * x)
  end function fgauss
  function fnan(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(1.0_c_double, ieee_quiet_nan) + 0 * x
  end function fnan

end program test_calls

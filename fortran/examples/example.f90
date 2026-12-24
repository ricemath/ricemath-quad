!> Example of the user page fortran/README.md: the area under sin(x) from 0 to pi, an area
!> from measured values, and one call that fails.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_quad
  implicit none

  real(c_double), parameter :: pi = 3.141592653589793238462643383279502884_c_double
  type(rm_quad_options) :: opt
  type(rm_quad_integral) :: res
  type(rm_quad_error_detail) :: detail
  real(c_double) :: area
  real(c_double) :: empty(0)
  integer :: stat

  call quad_options_default(opt, stat)
  call quad_qags(fsin, 0.0_c_double, pi, 50, opt, res, stat)
  print '(a,i0,a,f12.9,a,i0)', 'qags: stat=', stat, ' value=', res%value, ' status=', res%status

  call quad_trapezoid([0.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double], 0.5_c_double, &
                      area, stat)
  print '(a,i0,a,f6.3)', 'trapezoid: stat=', stat, ' area=', area

  call quad_trapezoid(empty, 0.5_c_double, area, stat, detail)
  print '(a,i0,a,a)', 'empty list: stat=', stat, ' kind=', quad_error_kind_name(stat)
  print '(a,a)', 'reason: ', quad_detail_reason(detail)

contains

  function fsin(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = sin(x)
  end function fsin

end program example

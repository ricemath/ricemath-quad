!> Calls the functions that the C header offers beyond the first Fortran set: the callback rules
!> for oscillating integrals and regions, and the sampled weights, running integrals and forms with
!> an uncertainty. Each check uses a closed form. A failed check stops with a nonzero code.
program test_more_functions
  use, intrinsic :: iso_c_binding
  use ricemath_quad
  implicit none

  real(c_double), parameter :: pi = 3.141592653589793238462643383279502884_c_double
  integer :: failures = 0
  type(rm_quad_options) :: opt
  type(rm_quad_integral) :: res
  type(rm_quad_uncertain) :: u
  type(rm_quad_uncertain_f32) :: u32
  real(c_double) :: v, buf(4), buf3(3)
  real(c_float) :: buf32(3), v32
  integer :: stat

  call quad_options_default(opt, stat)

  ! Given a smooth callback, when each oscillating rule runs, then it agrees with the closed form.
  call quad_ooura_sin(fexp, 1.0_c_double, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 0.5_c_double, 1e-8_c_double), 'ooura_sin of exp(-x)')
  call quad_ooura_cos(fexp, 1.0_c_double, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 0.5_c_double, 1e-8_c_double), 'ooura_cos of exp(-x)')
  call quad_filon_sin(fone, 0.0_c_double, pi, 1.0_c_double, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 2.0_c_double, 1e-8_c_double), 'filon_sin of 1')
  call quad_filon_cos(fone, 0.0_c_double, pi / 2, 1.0_c_double, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 1.0_c_double, 1e-8_c_double), 'filon_cos of 1')
  call quad_ooura_sin(fexp, -1.0_c_double, opt, res, stat)
  call check(quad_error_kind(stat) == RM_QUAD_INVALID_INPUT, 'ooura_sin with omega below 0 gives kind 3')

  ! Given a region, when the cubature and the simplex rules run, then they give the volume.
  call quad_cubature(fxy, [0.0_c_double, 0.0_c_double], [1.0_c_double, 1.0_c_double], 25, opt, res, stat)
  call check(stat == 0 .and. near(res%value, 0.25_c_double, 1e-9_c_double), 'cubature of x*y')
  call quad_cubature(fxy, [0.0_c_double, 0.0_c_double], [1.0_c_double], 25, opt, res, stat)
  call check(stat == RM_QUAD_INVALID_INPUT, 'cubature with different bound sizes gives invalid input')
  call quad_triangle_sym2(fone_n, reshape([0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double, &
                                           0.0_c_double, 1.0_c_double], [2, 3]), v, stat)
  call check(stat == 0 .and. near(v, 0.5_c_double, 1e-12_c_double), 'triangle_sym2 area')
  call quad_triangle_gauss(fone_n, reshape([0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double, &
                                            0.0_c_double, 1.0_c_double], [2, 3]), 2, v, stat)
  call check(stat == 0 .and. near(v, 0.5_c_double, 1e-12_c_double), 'triangle_gauss area')
  call quad_tetrahedron_sym2(fone_n, tetra(), v, stat)
  call check(stat == 0 .and. near(v, 1.0_c_double / 6.0_c_double, 1e-12_c_double), 'tetrahedron_sym2 volume')
  call quad_tetrahedron_gauss(fone_n, tetra(), 2, v, stat)
  call check(stat == 0 .and. near(v, 1.0_c_double / 6.0_c_double, 1e-12_c_double), 'tetrahedron_gauss volume')
  call quad_triangle_sym2(fone_n, tetra(), v, stat)
  call check(stat == RM_QUAD_INVALID_INPUT, 'triangle_sym2 with a wrong shape gives invalid input')

  ! Given sampled data, when the weight and running functions run, then they agree with closed forms.
  call quad_weights_trapezoid_x([0.0_c_double, 1.0_c_double, 3.0_c_double], buf3, stat)
  call check(stat == 0 .and. near(sum(buf3 * [0.0_c_double, 1.0_c_double, 3.0_c_double]), 4.5_c_double, 1e-13_c_double), &
             'weights_trapezoid_x of y = x')
  call quad_weights_simpson_x([0.0_c_double, 1.0_c_double, 2.0_c_double], buf3, stat)
  call check(stat == 0 .and. near(sum(buf3 * [0.0_c_double, 1.0_c_double, 4.0_c_double]), 8.0_c_double / 3, 1e-13_c_double), &
             'weights_simpson_x of y = x*x')
  call quad_cumulative_trapezoid_x([0.0_c_double, 1.0_c_double, 3.0_c_double], [0.0_c_double, 1.0_c_double, 3.0_c_double], &
                                   buf3, stat)
  call check(stat == 0 .and. near(buf3(3), 4.5_c_double, 1e-13_c_double), 'cumulative_trapezoid_x of y = x')
  call quad_cumulative_trapezoid([0.0_c_double, 1.0_c_double, 2.0_c_double], 1.0_c_double, buf3, stat)
  call check(stat == 0 .and. near(buf3(3), 2.0_c_double, 1e-13_c_double), 'cumulative_trapezoid of y = x')
  call quad_cumulative_simpson_x([0.0_c_double, 1.0_c_double, 2.0_c_double], [0.0_c_double, 1.0_c_double, 4.0_c_double], &
                                 buf3, stat)
  call check(stat == 0 .and. near(buf3(3), 8.0_c_double / 3, 1e-12_c_double), 'cumulative_simpson_x of y = x*x')
  call quad_weights_between([0.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double], 0.0_c_double, 3.0_c_double, buf, stat)
  call check(stat == 0 .and. near(sum(buf), 3.0_c_double, 1e-13_c_double), 'weights_between over the full range')
  call quad_simpson_x([0.0_c_double, 1.0_c_double, 2.0_c_double], [0.0_c_double, 1.0_c_double, 4.0_c_double], v, stat)
  call check(stat == 0 .and. near(v, 8.0_c_double / 3, 1e-13_c_double), 'simpson_x of y = x*x')
  call quad_weights_trapezoid_x([0.0_c_double, 1.0_c_double, 3.0_c_double], buf3(1:2), stat)
  call check(stat == RM_QUAD_INVALID_INPUT, 'weights_trapezoid_x with a short buffer gives invalid input')
  call quad_simpson_x([0.0_c_double, 1.0_c_double, 2.0_c_double], [0.0_c_double, 1.0_c_double], v, stat)
  call check(stat == RM_QUAD_INVALID_INPUT, 'simpson_x with different sizes gives invalid input')

  ! Given values with an uncertainty, when the forms with an uncertainty run, then value and uncertainty are right.
  call quad_trapezoid_x_u([0.0_c_double, 1.0_c_double, 3.0_c_double], [0.0_c_double, 1.0_c_double, 3.0_c_double], &
                          [0.1_c_double, 0.1_c_double, 0.1_c_double], u, stat)
  call check(stat == 0 .and. near(u%value, 4.5_c_double, 1e-13_c_double) .and. u%uncertainty > 0, 'trapezoid_x_u')
  call quad_simpson_x_u([0.0_c_double, 1.0_c_double, 2.0_c_double], [0.0_c_double, 1.0_c_double, 4.0_c_double], &
                        [0.1_c_double, 0.1_c_double, 0.1_c_double], u, stat)
  call check(stat == 0 .and. near(u%value, 8.0_c_double / 3, 1e-13_c_double) .and. u%uncertainty > 0, 'simpson_x_u')
  call quad_trapezoid_xy_u([0.0_c_double, 1.0_c_double, 3.0_c_double], [0.01_c_double, 0.01_c_double, 0.01_c_double], &
                           [0.0_c_double, 1.0_c_double, 3.0_c_double], [0.1_c_double, 0.1_c_double, 0.1_c_double], u, stat)
  call check(stat == 0 .and. near(u%value, 4.5_c_double, 1e-13_c_double) .and. u%uncertainty > 0, 'trapezoid_xy_u')
  call quad_integral_u_cov([1.0_c_double, 1.0_c_double], [1.0_c_double, 2.0_c_double], &
                           reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2]), u, stat)
  call check(stat == 0 .and. near(u%value, 3.0_c_double, 1e-13_c_double) .and. near(u%uncertainty, sqrt(2.0_c_double), 1e-12_c_double), &
             'integral_u_cov with an identity matrix')
  call quad_integral_u_cov([1.0_c_double, 1.0_c_double], [1.0_c_double, 2.0_c_double], &
                           reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, 1.0_c_double, 0.0_c_double], [3, 2]), &
                           u, stat)
  call check(stat == RM_QUAD_INVALID_INPUT, 'integral_u_cov with a matrix of the wrong shape gives invalid input')
  call quad_integral_u_with_common([1.0_c_double, 1.0_c_double], [1.0_c_double, 2.0_c_double], &
                                   [0.0_c_double, 0.0_c_double], 0.5_c_double, u, stat)
  call check(stat == 0 .and. near(u%value, 3.0_c_double, 1e-13_c_double) .and. u%uncertainty > 0, 'integral_u_with_common')
  call quad_peak_area_with_baseline([0.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double], &
                                    [1.0_c_double, 1.0_c_double, 5.0_c_double, 1.0_c_double, 1.0_c_double], &
                                    [0.1_c_double, 0.1_c_double, 0.1_c_double, 0.1_c_double, 0.1_c_double], 1, 3, 1, u, stat)
  call check(stat == 0 .and. u%value > 0, 'peak_area_with_baseline of a peak on a flat base')

  ! Given single precision data, when the twins run, then they agree with the closed form.
  call quad_weights_trapezoid_x_f32([0.0, 1.0, 3.0], buf32, stat)
  call check(stat == 0 .and. abs(sum(buf32 * [0.0, 1.0, 3.0]) - 4.5) < 1e-5, 'weights_trapezoid_x_f32')
  call quad_simpson_x_f32([0.0, 1.0, 2.0], [0.0, 1.0, 4.0], v32, stat)
  call check(stat == 0 .and. abs(v32 - 8.0 / 3.0) < 1e-5, 'simpson_x_f32')
  call quad_trapezoid_x_u_f32([0.0, 1.0, 3.0], [0.0, 1.0, 3.0], [0.1, 0.1, 0.1], u32, stat)
  call check(stat == 0 .and. abs(u32%value - 4.5) < 1e-5 .and. u32%uncertainty > 0, 'trapezoid_x_u_f32')
  call quad_cumulative_trapezoid_f32([0.0, 1.0, 2.0], 1.0, buf32, stat)
  call check(stat == 0 .and. abs(buf32(3) - 2.0) < 1e-5, 'cumulative_trapezoid_f32')

  if (failures > 0) then
    print '(a, i0, a)', 'test_more_functions: ', failures, ' failures'
    stop 1
  end if
  print '(a)', 'test_more_functions: all checks passed'

contains

  function fexp(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = exp(-x)
  end function fexp

  function fone(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = 1.0_c_double + 0.0_c_double * x
  end function fone

  function fxy(x) result(y)
    real(c_double), intent(in) :: x(:)
    real(c_double) :: y
    y = x(1) * x(2)
  end function fxy

  function fone_n(x) result(y)
    real(c_double), intent(in) :: x(:)
    real(c_double) :: y
    y = 1.0_c_double + 0.0_c_double * x(1)
  end function fone_n

  function tetra() result(t)
    real(c_double) :: t(3, 4)
    t = reshape([0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double, &
                 0.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [3, 4])
  end function tetra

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
    near = abs(a - b) <= tol * max(1.0_c_double, abs(b))
  end function near

end program test_more_functions

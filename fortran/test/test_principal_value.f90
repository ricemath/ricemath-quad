!> Replays tests/fixtures/principal_value.tsv through quad_cauchy_pv and quad_cauchy_pv_infinite,
!> checks the plain call, one invalid input and a callback that returns NaN.
!> The file is found from RICEMATH_QUAD_PV (default: ../tests/fixtures/principal_value.tsv).
program test_principal_value
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_quad
  implicit none

  character(len=512) :: path
  character(len=1024) :: line
  character(len=16) :: routine, kind, expect
  integer :: unit, ios, n, i, stat, valid, invalid, failures, plen
  real(c_double) :: a, b, c, o, ea, er, tol
  type(rm_quad_options) :: opt
  type(rm_quad_integral) :: res
  integer :: fam_n = 0
  character(len=16) :: fam_kind = 'const'

  failures = 0
  valid = 0
  invalid = 0
  call get_environment_variable('RICEMATH_QUAD_PV', path, plen)
  if (plen == 0) path = '../tests/fixtures/principal_value.tsv'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(2a)', 'SKIP: cannot open ', trim(path)
    stop 0
  end if
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:7) == 'routine') cycle
    do i = 1, len_trim(line)
      if (line(i:i) == char(9)) line(i:i) = ' '
    end do
    read (line, *) routine, kind, n, a, b, c, o, ea, er, expect
    fam_kind = kind
    fam_n = n
    opt%epsabs = ea
    opt%epsrel = er
    opt%max_evaluations = 200000
    if (trim(routine) == 'cpv') then
      call quad_cauchy_pv(family, a, b, c, 200, opt, res, stat)
    else
      call quad_cauchy_pv_infinite(family, c, 200, opt, res, stat)
    end if
    if (trim(expect) == 'invalid') then
      invalid = invalid + 1
      call check(stat /= 0, 'invalid row is rejected: ' // trim(routine) // ' ' // trim(kind))
      cycle
    end if
    valid = valid + 1
    tol = 4.0_c_double * max(ea, er * abs(o)) + 1e-12_c_double * max(1.0_c_double, abs(o))
    call check(stat == 0 .and. abs(res%value - o) <= tol, 'row ' // trim(routine) // ' ' // trim(kind))
    call check(res%abserr >= abs(res%value - o), 'abserr is honest: ' // trim(kind))
  end do
  close (unit)
  call check(valid >= 30, 'at least 30 valid rows')
  call check(invalid == 5, 'five invalid rows')

  ! Given f = 1 on 0 to 1 with the pole at 0.25, when called, then the value is ln 3.
  call quad_options_default(opt, stat)
  fam_kind = 'const'
  call quad_cauchy_pv(family, 0.0_c_double, 1.0_c_double, 0.25_c_double, 50, opt, res, stat)
  call check(stat == 0 .and. abs(res%value - log(3.0_c_double)) < 1e-9_c_double, 'plain call is ln 3')
  ! Given a pole at an end, when called, then the status is not 0.
  call quad_cauchy_pv(family, 0.0_c_double, 1.0_c_double, 0.0_c_double, 50, opt, res, stat)
  call check(stat /= 0, 'pole at an end is rejected')
  ! Given a callback that returns NaN, when called, then the status is not 0 and the call returns.
  call quad_cauchy_pv(nan_fn, 0.0_c_double, 1.0_c_double, 0.5_c_double, 50, opt, res, stat)
  call check(stat /= 0, 'NaN callback is reported')

  if (failures > 0) error stop 1
  print '(a,i0,a)', 'test_principal_value: ', valid + invalid, ' rows replayed'

contains

  function family(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    select case (trim(fam_kind))
    case ('const')
      y = 1.0_c_double
    case ('pow')
      y = x**fam_n
    case ('exp')
      y = exp(x)
    case default
      y = 1.0_c_double / (1.0_c_double + x * x)
    end select
  end function family

  function nan_fn(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = ieee_value(x, ieee_quiet_nan)
  end function nan_fn

  subroutine check(ok, name)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: name
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', name
    end if
  end subroutine check

end program test_principal_value

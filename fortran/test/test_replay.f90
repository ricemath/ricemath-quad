!> Replays the sampled-rule cases of the repository fixtures (trapezoid, trapezoid_x, simpson,
!> double and single precision) through the Fortran module and compares each result bit for bit.
!> The reference file is named by the environment variable RICEMATH_QUAD_RESULTS; the gate makes it.
program test_replay
  use, intrinsic :: iso_c_binding
  use ricemath_quad
  implicit none

  integer, parameter :: maxn = 4096
  character(len=:), allocatable :: path
  character(len=65536) :: line
  integer :: unit, ios, plen, replayed, failures, stat, expect_code
  character(len=64) :: env

  call get_environment_variable('RICEMATH_QUAD_RESULTS', env, plen)
  if (plen == 0) then
    print '(a)', 'SKIP: RICEMATH_QUAD_RESULTS must name an existing fixture_results.tsv'
    stop 0
  end if
  allocate (character(len=plen) :: path)
  call get_environment_variable('RICEMATH_QUAD_RESULTS', path)
  open (newunit=unit, file=path, status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(2a)', 'SKIP: cannot open ', path
    stop 0
  end if

  replayed = 0
  failures = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:2) /= 'R' // char(9)) cycle
    call replay_line(trim(line))
  end do
  close (unit)

  print '(a,i0,a,i0,a)', 'test_replay: ', replayed, ' fixture cases replayed, ', failures, ' differences'
  if (replayed == 0 .or. failures > 0) error stop 1

contains

  !> Position of the n-th tab-separated field: returns its start and end.
  subroutine field(s, n, first, last)
    character(len=*), intent(in) :: s
    integer, intent(in) :: n
    integer, intent(out) :: first, last
    integer :: k, count
    first = 1
    count = 1
    do k = 1, len(s)
      if (s(k:k) == char(9)) then
        if (count == n) then
          last = k - 1
          return
        end if
        count = count + 1
        first = k + 1
      end if
    end do
    last = len(s)
  end subroutine field

  integer function count_items(s) result(n)
    character(len=*), intent(in) :: s
    integer :: k
    if (s == '-' .or. len(s) == 0) then
      n = 0
      return
    end if
    n = 1
    do k = 1, len(s)
      if (s(k:k) == ',') n = n + 1
    end do
  end function count_items

  real(c_double) function hex64(s) result(v)
    character(len=*), intent(in) :: s
    integer(c_int64_t) :: bits
    read (s, '(Z16)') bits
    v = transfer(bits, v)
  end function hex64

  real(c_float) function hex32(s) result(v)
    character(len=*), intent(in) :: s
    integer(c_int32_t) :: bits
    read (s, '(Z8)') bits
    v = transfer(bits, v)
  end function hex32

  subroutine list64(s, v)
    character(len=*), intent(in) :: s
    real(c_double), allocatable, intent(out) :: v(:)
    integer :: n, k, p, q
    n = count_items(s)
    allocate (v(n))
    p = 1
    do k = 1, n
      q = index(s(p:), ',')
      if (q == 0) then
        v(k) = hex64(s(p:))
      else
        v(k) = hex64(s(p:p + q - 2))
        p = p + q
      end if
    end do
  end subroutine list64

  subroutine list32(s, v)
    character(len=*), intent(in) :: s
    real(c_float), allocatable, intent(out) :: v(:)
    integer :: n, k, p, q
    n = count_items(s)
    allocate (v(n))
    p = 1
    do k = 1, n
      q = index(s(p:), ',')
      if (q == 0) then
        v(k) = hex32(s(p:))
      else
        v(k) = hex32(s(p:p + q - 2))
        p = p + q
      end if
    end do
  end subroutine list32

  subroutine replay_line(s)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: kind, name, args, code, want
    integer :: a, b, bar
    call field(s, 2, a, b); kind = s(a:b)
    call field(s, 3, a, b); name = s(a:b)
    if (name /= 'trapezoid' .and. name /= 'trapezoid_x' .and. name /= 'simpson') return
    call field(s, 4, a, b); args = s(a:b)
    call field(s, 5, a, b); code = s(a:b)
    call field(s, 6, a, b); want = s(a:b)
    read (code, *) expect_code
    bar = index(args, '|')
    if (kind == 'f64') then
      call replay64(name, args(1:bar - 1), args(bar + 1:), want)
    else
      call replay32(name, args(1:bar - 1), args(bar + 1:), want)
    end if
    replayed = replayed + 1
  end subroutine replay_line

  subroutine replay64(name, left, right, want)
    character(len=*), intent(in) :: name, left, right, want
    real(c_double), allocatable :: x(:), y(:)
    real(c_double) :: v
    type(rm_quad_error_detail) :: detail
    v = 0
    select case (name)
    case ('trapezoid')
      call list64(left, y)
      call quad_trapezoid(y, hex64(right), v, stat, detail)
    case ('simpson')
      call list64(left, y)
      call quad_simpson(y, hex64(right), v, stat, detail)
    case default
      call list64(left, x)
      call list64(right, y)
      call quad_trapezoid_x(x, y, v, stat, detail)
    end select
    call judge(name // ' f64', stat, want, transfer(v, 0_c_int64_t), 64)
  end subroutine replay64

  subroutine replay32(name, left, right, want)
    character(len=*), intent(in) :: name, left, right, want
    real(c_float), allocatable :: x(:), y(:)
    real(c_float) :: v
    type(rm_quad_error_detail) :: detail
    v = 0
    select case (name)
    case ('trapezoid')
      call list32(left, y)
      call quad_trapezoid_f32(y, hex32(right), v, stat, detail)
    case ('simpson')
      call list32(left, y)
      call quad_simpson_f32(y, hex32(right), v, stat, detail)
    case default
      call list32(left, x)
      call list32(right, y)
      call quad_trapezoid_x_f32(x, y, v, stat, detail)
    end select
    call judge(name // ' f32', stat, want, int(transfer(v, 0_c_int32_t), c_int64_t), 32)
  end subroutine replay32

  subroutine judge(label, got_code, want, got_bits, width)
    character(len=*), intent(in) :: label, want
    integer, intent(in) :: got_code, width
    integer(c_int64_t), intent(in) :: got_bits
    integer(c_int64_t) :: want_bits
    logical :: bad
    if (expect_code /= 0) then
      bad = quad_error_kind(got_code) /= quad_error_kind(expect_code)
    else if (got_code /= 0) then
      bad = .true.
    else
      if (width == 64) then
        read (want, '(Z16)') want_bits
        bad = got_bits /= want_bits
      else
        read (want, '(Z8)') want_bits
        bad = iand(got_bits, int(z'FFFFFFFF', c_int64_t)) /= iand(want_bits, int(z'FFFFFFFF', c_int64_t))
      end if
    end if
    if (bad) then
      failures = failures + 1
      print '(2a,i0,a,i0)', 'DIFF: ', label, replayed + 1, ' code ', got_code
    end if
  end subroutine judge

end program test_replay

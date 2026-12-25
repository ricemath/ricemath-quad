!> Fortran calls for the ricemath-quad C library.
!> Each call returns `stat`: 0 on success, otherwise the C return code
!> (kind + 256 * (position + 1)). A bad input never stops the program.
!> The optional `detail` argument receives the error detail of the C library.
module ricemath_quad
  use, intrinsic :: iso_c_binding
  use ricemath_quad_c
  implicit none
  private

  public :: rm_quad_error_detail, rm_quad_options, rm_quad_integral, rm_quad_rule
  public :: rm_quad_extrapolation, rm_quad_options_f32, rm_quad_integral_f32
  public :: rm_quad_rule_f32, rm_quad_extrapolation_f32
  public :: RM_QUAD_OK, RM_QUAD_NON_FINITE_VALUE, RM_QUAD_INVALID_INPUT
  public :: RM_QUAD_NULL_POINTER, RM_QUAD_PANIC, RM_QUAD_UNKNOWN_ERROR
  public :: RM_QUAD_PAIR_GK15, RM_QUAD_PAIR_GK21, RM_QUAD_PAIR_GK31
  public :: RM_QUAD_PAIR_GK41, RM_QUAD_PAIR_GK51, RM_QUAD_PAIR_GK61
  public :: integrand, quad_options_default, quad_gauss_legendre, quad_gauss_kronrod
  public :: quad_qag, quad_qags, quad_qagi, quad_qagp, quad_tanh_sinh, quad_exp_sinh
  public :: quad_cauchy_pv, quad_cauchy_pv_infinite
  public :: quad_sinh_sinh, quad_romberg, quad_adaptive_simpson
  public :: quad_trapezoid, quad_trapezoid_x, quad_simpson, quad_epsilon_limit
  public :: quad_trapezoid_f32, quad_trapezoid_x_f32, quad_simpson_f32
  public :: quad_epsilon_limit_f32, quad_options_default_f32
  public :: quad_gauss_legendre_order_count, quad_gauss_legendre_order, quad_pair_points
  public :: quad_code_name, quad_error_kind, quad_error_kind_name, quad_status_name
  public :: quad_version, quad_detail_reason

  !> The function to integrate: y = f(x).
  abstract interface
    function integrand(x) result(y)
      import :: c_double
      real(c_double), intent(in) :: x
      real(c_double) :: y
    end function integrand
  end interface

  type :: holder
    procedure(integrand), pointer, nopass :: f => null()
  end type holder

contains

  function trampoline(x, ctx) bind(c) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    type(holder), pointer :: h
    call c_f_pointer(ctx, h)
    y = h%f(x)
  end function trampoline

  function dptr(detail) result(p)
    type(rm_quad_error_detail), intent(in), optional, target :: detail
    type(c_ptr) :: p
    if (present(detail)) then
      p = c_loc(detail)
    else
      p = c_null_ptr
    end if
  end function dptr

  function text(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function text

  !> The reason text of an error detail.
  function quad_detail_reason(detail) result(s)
    type(rm_quad_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < 128)
      if (detail%reason(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(detail%reason(1:n), s)
  end function quad_detail_reason

  subroutine quad_options_default(options, stat)
    type(rm_quad_options), intent(out), target :: options
    integer, intent(out) :: stat
    stat = rm_quad_options_default(c_loc(options))
  end subroutine quad_options_default

  subroutine quad_options_default_f32(options, stat)
    type(rm_quad_options_f32), intent(out), target :: options
    integer, intent(out) :: stat
    stat = rm_quad_options_default_f32(c_loc(options))
  end subroutine quad_options_default_f32

  subroutine quad_gauss_legendre(f, a, b, n, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    integer, intent(in) :: n
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_gauss_legendre(c_funloc(trampoline), c_loc(h), a, b, int(n, c_int32_t), &
                                  c_loc(result), dptr(detail))
  end subroutine quad_gauss_legendre

  subroutine quad_gauss_kronrod(f, a, b, pair, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    integer, intent(in) :: pair
    type(rm_quad_rule), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_gauss_kronrod(c_funloc(trampoline), c_loc(h), a, b, int(pair, c_int32_t), &
                                 c_loc(result), dptr(detail))
  end subroutine quad_gauss_kronrod

  subroutine quad_qag(f, a, b, pair, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    integer, intent(in) :: pair, limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_qag(c_funloc(trampoline), c_loc(h), a, b, int(pair, c_int32_t), &
                       int(limit, c_int32_t), c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_qag

  subroutine quad_qags(f, a, b, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_qags(c_funloc(trampoline), c_loc(h), a, b, int(limit, c_int32_t), &
                        c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_qags

  subroutine quad_qagi(f, a, b, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_qagi(c_funloc(trampoline), c_loc(h), a, b, int(limit, c_int32_t), &
                        c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_qagi

  !> Cauchy principal value of the integral of f(x) / (x - c) on [a, b]; f has no 1 / (x - c) factor.
  subroutine quad_cauchy_pv(f, a, b, c, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b, c
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_cauchy_pv(c_funloc(trampoline), c_loc(h), a, b, c, int(limit, c_int32_t), &
                             c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_cauchy_pv

  !> Cauchy principal value of the integral of f(x) / (x - c) on the whole line.
  subroutine quad_cauchy_pv_infinite(f, c, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: c
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_cauchy_pv_infinite(c_funloc(trampoline), c_loc(h), c, int(limit, c_int32_t), &
                                      c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_cauchy_pv_infinite

  subroutine quad_qagp(f, a, b, points, limit, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    real(c_double), intent(in), target :: points(:)
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    type(c_ptr) :: pp
    h%f => f
    pp = c_null_ptr
    if (size(points) > 0) pp = c_loc(points)
    stat = rm_quad_qagp(c_funloc(trampoline), c_loc(h), a, b, pp, int(size(points), c_size_t), &
                        int(limit, c_int32_t), c_loc(options), c_loc(result), dptr(detail))
  end subroutine quad_qagp

  subroutine quad_tanh_sinh(f, a, b, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_tanh_sinh(c_funloc(trampoline), c_loc(h), a, b, c_loc(options), &
                             c_loc(result), dptr(detail))
  end subroutine quad_tanh_sinh

  subroutine quad_exp_sinh(f, a, b, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_exp_sinh(c_funloc(trampoline), c_loc(h), a, b, c_loc(options), &
                            c_loc(result), dptr(detail))
  end subroutine quad_exp_sinh

  subroutine quad_sinh_sinh(f, options, result, stat, detail)
    procedure(integrand) :: f
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_sinh_sinh(c_funloc(trampoline), c_loc(h), c_loc(options), c_loc(result), &
                             dptr(detail))
  end subroutine quad_sinh_sinh

  subroutine quad_romberg(f, a, b, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_romberg(c_funloc(trampoline), c_loc(h), a, b, c_loc(options), &
                           c_loc(result), dptr(detail))
  end subroutine quad_romberg

  subroutine quad_adaptive_simpson(f, a, b, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_adaptive_simpson(c_funloc(trampoline), c_loc(h), a, b, c_loc(options), &
                                    c_loc(result), dptr(detail))
  end subroutine quad_adaptive_simpson

  subroutine quad_trapezoid(y, dx, result, stat, detail)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in) :: dx
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: py
    py = c_null_ptr
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_trapezoid(py, int(size(y), c_size_t), dx, c_loc(result), dptr(detail))
  end subroutine quad_trapezoid

  subroutine quad_trapezoid_x(x, y, result, stat, detail)
    real(c_double), intent(in), target :: x(:), y(:)
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: px, py
    px = c_null_ptr
    py = c_null_ptr
    if (size(x) > 0) px = c_loc(x)
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_trapezoid_x(px, py, int(min(size(x), size(y)), c_size_t), &
                               c_loc(result), dptr(detail))
    if (size(x) /= size(y) .and. stat == 0) stat = RM_QUAD_INVALID_INPUT
  end subroutine quad_trapezoid_x

  subroutine quad_simpson(y, dx, result, stat, detail)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in) :: dx
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: py
    py = c_null_ptr
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_simpson(py, int(size(y), c_size_t), dx, c_loc(result), dptr(detail))
  end subroutine quad_simpson

  subroutine quad_epsilon_limit(terms, result, stat, detail)
    real(c_double), intent(in), target :: terms(:)
    type(rm_quad_extrapolation), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: pt
    pt = c_null_ptr
    if (size(terms) > 0) pt = c_loc(terms)
    stat = rm_quad_epsilon_limit(pt, int(size(terms), c_size_t), c_loc(result), dptr(detail))
  end subroutine quad_epsilon_limit

  subroutine quad_trapezoid_f32(y, dx, result, stat, detail)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in) :: dx
    real(c_float), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: py
    py = c_null_ptr
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_trapezoid_f32(py, int(size(y), c_size_t), dx, c_loc(result), dptr(detail))
  end subroutine quad_trapezoid_f32

  subroutine quad_trapezoid_x_f32(x, y, result, stat, detail)
    real(c_float), intent(in), target :: x(:), y(:)
    real(c_float), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: px, py
    px = c_null_ptr
    py = c_null_ptr
    if (size(x) > 0) px = c_loc(x)
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_trapezoid_x_f32(px, py, int(min(size(x), size(y)), c_size_t), &
                                   c_loc(result), dptr(detail))
    if (size(x) /= size(y) .and. stat == 0) stat = RM_QUAD_INVALID_INPUT
  end subroutine quad_trapezoid_x_f32

  subroutine quad_simpson_f32(y, dx, result, stat, detail)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in) :: dx
    real(c_float), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: py
    py = c_null_ptr
    if (size(y) > 0) py = c_loc(y)
    stat = rm_quad_simpson_f32(py, int(size(y), c_size_t), dx, c_loc(result), dptr(detail))
  end subroutine quad_simpson_f32

  subroutine quad_epsilon_limit_f32(terms, result, stat, detail)
    real(c_float), intent(in), target :: terms(:)
    type(rm_quad_extrapolation_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(c_ptr) :: pt
    pt = c_null_ptr
    if (size(terms) > 0) pt = c_loc(terms)
    stat = rm_quad_epsilon_limit_f32(pt, int(size(terms), c_size_t), c_loc(result), dptr(detail))
  end subroutine quad_epsilon_limit_f32

  function quad_gauss_legendre_order_count() result(n)
    integer :: n
    n = int(rm_quad_gauss_legendre_order_count())
  end function quad_gauss_legendre_order_count

  function quad_gauss_legendre_order(index) result(n)
    integer, intent(in) :: index
    integer :: n
    n = int(rm_quad_gauss_legendre_order(int(index, c_int32_t)))
  end function quad_gauss_legendre_order

  function quad_pair_points(pair) result(n)
    integer, intent(in) :: pair
    integer :: n
    n = int(rm_quad_pair_points(int(pair, c_int32_t)))
  end function quad_pair_points

  function quad_code_name(code) result(s)
    integer, intent(in) :: code
    character(len=:), allocatable :: s
    s = text(rm_quad_code_name(int(code, c_int32_t)))
  end function quad_code_name

  !> The kind of an error code: code mod 256.
  function quad_error_kind(code) result(k)
    integer, intent(in) :: code
    integer :: k
    k = int(rm_quad_error_kind(int(code, c_int32_t)))
  end function quad_error_kind

  function quad_error_kind_name(code) result(s)
    integer, intent(in) :: code
    character(len=:), allocatable :: s
    s = text(rm_quad_error_kind_name(int(code, c_int32_t)))
  end function quad_error_kind_name

  function quad_status_name(status) result(s)
    integer, intent(in) :: status
    character(len=:), allocatable :: s
    s = text(rm_quad_status_name(int(status, c_int32_t)))
  end function quad_status_name

  function quad_version() result(s)
    character(len=:), allocatable :: s
    s = text(rm_quad_version())
  end function quad_version

end module ricemath_quad

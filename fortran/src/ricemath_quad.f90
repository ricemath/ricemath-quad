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
  public :: rm_quad_uncertain, rm_quad_uncertain_f32, integrand_n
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
  public :: quad_weights_trapezoid_x, quad_weights_trapezoid_x_f32, quad_weights_simpson_x, quad_weights_simpson_x_f32
  public :: quad_cumulative_trapezoid_x, quad_cumulative_trapezoid_x_f32, quad_cumulative_simpson_x, quad_cumulative_simpson_x_f32
  public :: quad_cumulative_trapezoid, quad_cumulative_trapezoid_f32, quad_weights_between, quad_weights_between_f32
  public :: quad_simpson_x, quad_simpson_x_f32, quad_trapezoid_x_u, quad_trapezoid_x_u_f32
  public :: quad_simpson_x_u, quad_simpson_x_u_f32, quad_integral_u_cov, quad_integral_u_cov_f32
  public :: quad_integral_u_with_common, quad_integral_u_with_common_f32, quad_trapezoid_xy_u, quad_trapezoid_xy_u_f32
  public :: quad_peak_area_with_baseline, quad_peak_area_with_baseline_f32, quad_ooura_sin, quad_ooura_cos
  public :: quad_filon_sin, quad_filon_cos, quad_cubature, quad_triangle_sym2
  public :: quad_tetrahedron_sym2, quad_triangle_gauss, quad_tetrahedron_gauss

  !> The function to integrate: y = f(x).
  abstract interface
    function integrand(x) result(y)
      import :: c_double
      real(c_double), intent(in) :: x
      real(c_double) :: y
    end function integrand
  end interface

  !> The function to integrate on a region of n dimensions: y = f(x) with x(1:n).
  abstract interface
    function integrand_n(x) result(y)
      import :: c_double
      real(c_double), intent(in) :: x(:)
      real(c_double) :: y
    end function integrand_n
  end interface

  type :: holder_n
    procedure(integrand_n), pointer, nopass :: f => null()
  end type holder_n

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

  function trampoline_n(x, n, ctx) bind(c) result(y)
    type(c_ptr), value :: x
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: y
    type(holder_n), pointer :: h
    real(c_double), pointer :: xs(:)
    call c_f_pointer(ctx, h)
    call c_f_pointer(x, xs, [int(n)])
    y = h%f(xs)
  end function trampoline_n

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

  subroutine quad_weights_trapezoid_x(x, buf, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_trapezoid_x(p_x, int(n, c_size_t), p_buf, dptr(detail))
  end subroutine quad_weights_trapezoid_x

  subroutine quad_weights_trapezoid_x_f32(x, buf, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_trapezoid_x_f32(p_x, int(n, c_size_t), p_buf, dptr(detail))
  end subroutine quad_weights_trapezoid_x_f32

  subroutine quad_weights_simpson_x(x, buf, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_simpson_x(p_x, int(n, c_size_t), p_buf, dptr(detail))
  end subroutine quad_weights_simpson_x

  subroutine quad_weights_simpson_x_f32(x, buf, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_simpson_x_f32(p_x, int(n, c_size_t), p_buf, dptr(detail))
  end subroutine quad_weights_simpson_x_f32

  subroutine quad_cumulative_trapezoid_x(x, y, buf, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_trapezoid_x(p_x, p_y, int(n, c_size_t), p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_trapezoid_x

  subroutine quad_cumulative_trapezoid_x_f32(x, y, buf, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_trapezoid_x_f32(p_x, p_y, int(n, c_size_t), p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_trapezoid_x_f32

  subroutine quad_cumulative_simpson_x(x, y, buf, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_simpson_x(p_x, p_y, int(n, c_size_t), p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_simpson_x

  subroutine quad_cumulative_simpson_x_f32(x, y, buf, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_simpson_x_f32(p_x, p_y, int(n, c_size_t), p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_simpson_x_f32

  subroutine quad_cumulative_trapezoid(y, dx, buf, stat, detail)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in) :: dx
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_y, p_buf
    n = size(y)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_trapezoid(p_y, int(n, c_size_t), dx, p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_trapezoid

  subroutine quad_cumulative_trapezoid_f32(y, dx, buf, stat, detail)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in) :: dx
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_y, p_buf
    n = size(y)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_cumulative_trapezoid_f32(p_y, int(n, c_size_t), dx, p_buf, &
        dptr(detail))
  end subroutine quad_cumulative_trapezoid_f32

  subroutine quad_weights_between(x, a, b, buf, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_between(p_x, int(n, c_size_t), a, b, &
        p_buf, dptr(detail))
  end subroutine quad_weights_between

  subroutine quad_weights_between_f32(x, a, b, buf, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(inout), target :: buf(:)
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_buf
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(buf) < n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_buf = c_null_ptr
    if (size(buf) > 0) p_buf = c_loc(buf)
    stat = rm_quad_weights_between_f32(p_x, int(n, c_size_t), a, b, &
        p_buf, dptr(detail))
  end subroutine quad_weights_between_f32

  subroutine quad_simpson_x(x, y, result, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    stat = rm_quad_simpson_x(p_x, p_y, int(n, c_size_t), c_loc(result), &
        dptr(detail))
  end subroutine quad_simpson_x

  subroutine quad_simpson_x_f32(x, y, result, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    stat = rm_quad_simpson_x_f32(p_x, p_y, int(n, c_size_t), c_loc(result), &
        dptr(detail))
  end subroutine quad_simpson_x_f32

  subroutine quad_trapezoid_x_u(x, y, u_y, result, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in), target :: u_y(:)
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_trapezoid_x_u(p_x, p_y, p_u_y, int(n, c_size_t), &
        c_loc(result), dptr(detail))
  end subroutine quad_trapezoid_x_u

  subroutine quad_trapezoid_x_u_f32(x, y, u_y, result, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in), target :: u_y(:)
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_trapezoid_x_u_f32(p_x, p_y, p_u_y, int(n, c_size_t), &
        c_loc(result), dptr(detail))
  end subroutine quad_trapezoid_x_u_f32

  subroutine quad_simpson_x_u(x, y, u_y, result, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in), target :: u_y(:)
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y, p_work
    real(c_double), allocatable, target :: work(:)
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    allocate (work(max(n, 1)))
    p_work = c_loc(work)
    stat = rm_quad_simpson_x_u(p_x, p_y, p_u_y, int(n, c_size_t), &
        p_work, c_loc(result), dptr(detail))
  end subroutine quad_simpson_x_u

  subroutine quad_simpson_x_u_f32(x, y, u_y, result, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in), target :: u_y(:)
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y, p_work
    real(c_float), allocatable, target :: work(:)
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    allocate (work(max(n, 1)))
    p_work = c_loc(work)
    stat = rm_quad_simpson_x_u_f32(p_x, p_y, p_u_y, int(n, c_size_t), &
        p_work, c_loc(result), dptr(detail))
  end subroutine quad_simpson_x_u_f32

  subroutine quad_integral_u_cov(weights, y, cov, result, stat, detail)
    real(c_double), intent(in), target :: weights(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in) :: cov(:, :)
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_weights, p_y, p_cov
    real(c_double), allocatable, target :: cov_rows(:)
    n = size(weights)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(cov, 1) /= n .or. size(cov, 2) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_weights = c_null_ptr
    if (size(weights) > 0) p_weights = c_loc(weights)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    allocate (cov_rows(n * n))
    cov_rows = reshape(transpose(cov), [n * n])
    p_cov = c_null_ptr
    if (n > 0) p_cov = c_loc(cov_rows)
    stat = rm_quad_integral_u_cov(p_weights, p_y, p_cov, int(n, c_size_t), &
        c_loc(result), dptr(detail))
  end subroutine quad_integral_u_cov

  subroutine quad_integral_u_cov_f32(weights, y, cov, result, stat, detail)
    real(c_float), intent(in), target :: weights(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in) :: cov(:, :)
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_weights, p_y, p_cov
    real(c_float), allocatable, target :: cov_rows(:)
    n = size(weights)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(cov, 1) /= n .or. size(cov, 2) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_weights = c_null_ptr
    if (size(weights) > 0) p_weights = c_loc(weights)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    allocate (cov_rows(n * n))
    cov_rows = reshape(transpose(cov), [n * n])
    p_cov = c_null_ptr
    if (n > 0) p_cov = c_loc(cov_rows)
    stat = rm_quad_integral_u_cov_f32(p_weights, p_y, p_cov, int(n, c_size_t), &
        c_loc(result), dptr(detail))
  end subroutine quad_integral_u_cov_f32

  subroutine quad_integral_u_with_common(weights, y, u_y, u_common, result, stat, detail)
    real(c_double), intent(in), target :: weights(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in), target :: u_y(:)
    real(c_double), intent(in) :: u_common
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_weights, p_y, p_u_y
    n = size(weights)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_weights = c_null_ptr
    if (size(weights) > 0) p_weights = c_loc(weights)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_integral_u_with_common(p_weights, p_y, p_u_y, int(n, c_size_t), &
        u_common, c_loc(result), dptr(detail))
  end subroutine quad_integral_u_with_common

  subroutine quad_integral_u_with_common_f32(weights, y, u_y, u_common, result, stat, detail)
    real(c_float), intent(in), target :: weights(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in), target :: u_y(:)
    real(c_float), intent(in) :: u_common
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_weights, p_y, p_u_y
    n = size(weights)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_weights = c_null_ptr
    if (size(weights) > 0) p_weights = c_loc(weights)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_integral_u_with_common_f32(p_weights, p_y, p_u_y, int(n, c_size_t), &
        u_common, c_loc(result), dptr(detail))
  end subroutine quad_integral_u_with_common_f32

  subroutine quad_trapezoid_xy_u(x, u_x, y, u_y, result, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: u_x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in), target :: u_y(:)
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_u_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(u_x) /= n .or. size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_u_x = c_null_ptr
    if (size(u_x) > 0) p_u_x = c_loc(u_x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_trapezoid_xy_u(p_x, p_u_x, p_y, p_u_y, &
        int(n, c_size_t), c_loc(result), dptr(detail))
  end subroutine quad_trapezoid_xy_u

  subroutine quad_trapezoid_xy_u_f32(x, u_x, y, u_y, result, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: u_x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in), target :: u_y(:)
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_u_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(u_x) /= n .or. size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_u_x = c_null_ptr
    if (size(u_x) > 0) p_u_x = c_loc(u_x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_trapezoid_xy_u_f32(p_x, p_u_x, p_y, p_u_y, &
        int(n, c_size_t), c_loc(result), dptr(detail))
  end subroutine quad_trapezoid_xy_u_f32

  subroutine quad_peak_area_with_baseline(x, y, u_y, i_start, i_end, n_base, result, stat, detail)
    real(c_double), intent(in), target :: x(:)
    real(c_double), intent(in), target :: y(:)
    real(c_double), intent(in), target :: u_y(:)
    integer, intent(in) :: i_start
    integer, intent(in) :: i_end
    integer, intent(in) :: n_base
    type(rm_quad_uncertain), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_peak_area_with_baseline(p_x, p_y, p_u_y, int(n, c_size_t), &
        int(i_start, c_size_t), int(i_end, c_size_t), int(n_base, c_size_t), c_loc(result), &
        dptr(detail))
  end subroutine quad_peak_area_with_baseline

  subroutine quad_peak_area_with_baseline_f32(x, y, u_y, i_start, i_end, n_base, result, stat, detail)
    real(c_float), intent(in), target :: x(:)
    real(c_float), intent(in), target :: y(:)
    real(c_float), intent(in), target :: u_y(:)
    integer, intent(in) :: i_start
    integer, intent(in) :: i_end
    integer, intent(in) :: n_base
    type(rm_quad_uncertain_f32), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    integer :: n
    type(c_ptr) :: p_x, p_y, p_u_y
    n = size(x)
    ! A length mismatch is an invalid input; the buffers are never written past their size.
    if (size(y) /= n .or. size(u_y) /= n) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    p_x = c_null_ptr
    if (size(x) > 0) p_x = c_loc(x)
    p_y = c_null_ptr
    if (size(y) > 0) p_y = c_loc(y)
    p_u_y = c_null_ptr
    if (size(u_y) > 0) p_u_y = c_loc(u_y)
    stat = rm_quad_peak_area_with_baseline_f32(p_x, p_y, p_u_y, int(n, c_size_t), &
        int(i_start, c_size_t), int(i_end, c_size_t), int(n_base, c_size_t), c_loc(result), &
        dptr(detail))
  end subroutine quad_peak_area_with_baseline_f32

  subroutine quad_ooura_sin(f, omega, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: omega
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_ooura_sin(c_funloc(trampoline), c_loc(h), omega, c_loc(options), &
                        c_loc(result), dptr(detail))
  end subroutine quad_ooura_sin

  subroutine quad_ooura_cos(f, omega, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: omega
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_ooura_cos(c_funloc(trampoline), c_loc(h), omega, c_loc(options), &
                        c_loc(result), dptr(detail))
  end subroutine quad_ooura_cos

  subroutine quad_filon_sin(f, a, b, omega, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b, omega
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_filon_sin(c_funloc(trampoline), c_loc(h), a, b, omega, c_loc(options), &
                        c_loc(result), dptr(detail))
  end subroutine quad_filon_sin

  subroutine quad_filon_cos(f, a, b, omega, options, result, stat, detail)
    procedure(integrand) :: f
    real(c_double), intent(in) :: a, b, omega
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder), target :: h
    h%f => f
    stat = rm_quad_filon_cos(c_funloc(trampoline), c_loc(h), a, b, omega, c_loc(options), &
                        c_loc(result), dptr(detail))
  end subroutine quad_filon_cos

  subroutine quad_cubature(f, lower, upper, limit, options, result, stat, detail)
    procedure(integrand_n) :: f
    real(c_double), intent(in), target :: lower(:), upper(:)
    integer, intent(in) :: limit
    type(rm_quad_options), intent(in), target :: options
    type(rm_quad_integral), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder_n), target :: h
    ! lower and upper must have the same size, which is the dimension.
    if (size(lower) /= size(upper) .or. size(lower) == 0) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    h%f => f
    stat = rm_quad_cubature(c_funloc(trampoline_n), c_loc(h), int(size(lower), c_int32_t), &
                            c_loc(lower), c_loc(upper), int(limit, c_int32_t), c_loc(options), &
                            c_loc(result), dptr(detail))
  end subroutine quad_cubature

  subroutine quad_triangle_sym2(f, vertices, result, stat, detail)
    procedure(integrand_n) :: f
    real(c_double), intent(in), target :: vertices(:, :)
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder_n), target :: h
    ! vertices(:, k) is corner k: 2 coordinates for each of 3 corners.
    if (size(vertices, 1) /= 2 .or. size(vertices, 2) /= 3) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    h%f => f
    stat = rm_quad_triangle_sym2(c_funloc(trampoline_n), c_loc(h), c_loc(vertices), &
                        c_loc(result), dptr(detail))
  end subroutine quad_triangle_sym2

  subroutine quad_tetrahedron_sym2(f, vertices, result, stat, detail)
    procedure(integrand_n) :: f
    real(c_double), intent(in), target :: vertices(:, :)
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder_n), target :: h
    ! vertices(:, k) is corner k: 3 coordinates for each of 4 corners.
    if (size(vertices, 1) /= 3 .or. size(vertices, 2) /= 4) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    h%f => f
    stat = rm_quad_tetrahedron_sym2(c_funloc(trampoline_n), c_loc(h), c_loc(vertices), &
                        c_loc(result), dptr(detail))
  end subroutine quad_tetrahedron_sym2

  subroutine quad_triangle_gauss(f, vertices, order, result, stat, detail)
    procedure(integrand_n) :: f
    real(c_double), intent(in), target :: vertices(:, :)
    integer, intent(in) :: order
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder_n), target :: h
    ! vertices(:, k) is corner k: 2 coordinates for each of 3 corners.
    if (size(vertices, 1) /= 2 .or. size(vertices, 2) /= 3) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    h%f => f
    stat = rm_quad_triangle_gauss(c_funloc(trampoline_n), c_loc(h), c_loc(vertices), int(order, c_int32_t), &
                        c_loc(result), dptr(detail))
  end subroutine quad_triangle_gauss

  subroutine quad_tetrahedron_gauss(f, vertices, order, result, stat, detail)
    procedure(integrand_n) :: f
    real(c_double), intent(in), target :: vertices(:, :)
    integer, intent(in) :: order
    real(c_double), intent(inout), target :: result
    integer, intent(out) :: stat
    type(rm_quad_error_detail), intent(inout), optional, target :: detail
    type(holder_n), target :: h
    ! vertices(:, k) is corner k: 3 coordinates for each of 4 corners.
    if (size(vertices, 1) /= 3 .or. size(vertices, 2) /= 4) then
      stat = RM_QUAD_INVALID_INPUT
      return
    end if
    h%f => f
    stat = rm_quad_tetrahedron_gauss(c_funloc(trampoline_n), c_loc(h), c_loc(vertices), int(order, c_int32_t), &
                        c_loc(result), dptr(detail))
  end subroutine quad_tetrahedron_gauss

end module ricemath_quad

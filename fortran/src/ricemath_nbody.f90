! Fortran binding of the C library of capi/ (header capi/include/ricemath_nbody.h).
! Layout: pos(3,n), vel(3,n), acc(3,n) hold x, y, z of each body in one column; mu(n) holds
! mu = G m of each body. Every procedure sets status: 0 is success, otherwise the code of the
! C library. rm_error_kind(status) gives the kind (1 invalid input, 2 no value).
module ricemath_nbody
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0, rm_invalid_input = 1, rm_no_value = 2
  public :: rm_version, rm_error_kind
  public :: rm_accelerations, rm_energy, rm_momentum, rm_angular_momentum
  public :: rm_center_of_mass, rm_to_center_of_mass_frame
  public :: rm_leapfrog_kdk, rm_leapfrog_dkd, rm_yoshida4, rm_triple_jump6, rm_triple_jump8
  public :: rm_to_jacobi, rm_from_jacobi, rm_closest_pair, rm_linear_closest_approach
  public :: rm_hill_radius, rm_min_free_fall_time, rm_min_crossing_time, rm_virial_ratio

  interface
    function c_version() bind(C, name="rm_nbody_version") result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function
    function c_accelerations(mu, nm, pos, np, soft, acc, na, det) &
        bind(C, name="rm_nbody_accelerations") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: acc(*)
      integer(c_size_t), value :: nm, np, na
      real(c_double), value :: soft
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_energy(mu, nm, pos, np, vel, nv, soft, out, det) &
        bind(C, name="rm_nbody_energy") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np, nv
      real(c_double), value :: soft
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_momentum(mu, nm, vel, nv, out, det) &
        bind(C, name="rm_nbody_momentum") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_angular_momentum(mu, nm, pos, np, vel, nv, out, det) &
        bind(C, name="rm_nbody_angular_momentum") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_center_of_mass(mu, nm, pos, np, vel, nv, op, ov, det) &
        bind(C, name="rm_nbody_center_of_mass") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: op(*), ov(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_to_com_frame(mu, nm, pos, np, vel, nv, det) &
        bind(C, name="rm_nbody_to_center_of_mass_frame") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_leapfrog_kdk(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_leapfrog_kdk") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_leapfrog_dkd(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_leapfrog_dkd") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_yoshida4(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_yoshida4") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_triple_jump6(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_triple_jump6") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_triple_jump8(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_triple_jump8") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_to_jacobi(mu, nm, pos, np, vel, nv, op, nop, ov, nov, det) &
        bind(C, name="rm_nbody_to_jacobi") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: op(*), ov(*)
      integer(c_size_t), value :: nm, np, nv, nop, nov
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_from_jacobi(mu, nm, pos, np, vel, nv, op, nop, ov, nov, det) &
        bind(C, name="rm_nbody_from_jacobi") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: op(*), ov(*)
      integer(c_size_t), value :: nm, np, nv, nop, nov
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_closest_pair(pos, np, oi, oj, od, det) &
        bind(C, name="rm_nbody_closest_pair") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: pos(*)
      integer(c_size_t), intent(inout) :: oi, oj
      real(c_double), intent(inout) :: od
      integer(c_size_t), value :: np
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_linear_closest_approach(r1, v1, r2, v2, dt, out, det) &
        bind(C, name="rm_nbody_linear_closest_approach") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: r1(*), v1(*), r2(*), v2(*)
      real(c_double), intent(inout) :: out(*)
      real(c_double), value :: dt
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_hill_radius(a, e, mub, muc, out, det) &
        bind(C, name="rm_nbody_hill_radius") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: a, e, mub, muc
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_min_free_fall_time(mu, nm, pos, np, out, det) &
        bind(C, name="rm_nbody_min_free_fall_time") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: out
      integer(c_size_t), value :: nm, np
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_min_crossing_time(pos, np, vel, nv, out, det) &
        bind(C, name="rm_nbody_min_crossing_time") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: pos(*), vel(*)
      real(c_double), intent(inout) :: out
      integer(c_size_t), value :: np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_virial_ratio(mu, nm, pos, np, vel, nv, soft, out, det) &
        bind(C, name="rm_nbody_virial_ratio") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: out
      integer(c_size_t), value :: nm, np, nv
      real(c_double), value :: soft
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_strlen(p) bind(C, name="strlen") result(n)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function
  end interface

contains

  ! The version text of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    type(c_ptr) :: p
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    p = c_version()
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function

  ! The kind of a status: 0 success, 1 invalid input, 2 no value, 3 null pointer, 4 panic.
  pure function rm_error_kind(status) result(kind)
    integer, intent(in) :: status
    integer :: kind
    kind = 0
    if (status /= 0) kind = iand(status, 255)
  end function

  subroutine rm_accelerations(mu, pos, softening, acc, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), softening
    real(c_double), intent(inout) :: acc(:, :)
    integer, intent(out) :: status
    status = c_accelerations(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                             softening, acc, size(acc, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  subroutine rm_energy(mu, pos, vel, softening, energy, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :), softening
    real(c_double), intent(out) :: energy
    integer, intent(out) :: status
    real(c_double) :: out(1)
    out = 0
    status = c_energy(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                      vel, size(vel, 2, kind=c_size_t), softening, out, c_null_ptr)
    energy = out(1)
  end subroutine

  subroutine rm_momentum(mu, vel, momentum, status)
    real(c_double), intent(in) :: mu(:), vel(:, :)
    real(c_double), intent(out) :: momentum(3)
    integer, intent(out) :: status
    momentum = 0
    status = c_momentum(mu, size(mu, kind=c_size_t), vel, size(vel, 2, kind=c_size_t), &
                        momentum, c_null_ptr)
  end subroutine

  subroutine rm_angular_momentum(mu, pos, vel, momentum, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(out) :: momentum(3)
    integer, intent(out) :: status
    momentum = 0
    status = c_angular_momentum(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                                vel, size(vel, 2, kind=c_size_t), momentum, c_null_ptr)
  end subroutine

  subroutine rm_center_of_mass(mu, pos, vel, com_pos, com_vel, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(out) :: com_pos(3), com_vel(3)
    integer, intent(out) :: status
    com_pos = 0
    com_vel = 0
    status = c_center_of_mass(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                              vel, size(vel, 2, kind=c_size_t), com_pos, com_vel, c_null_ptr)
  end subroutine

  subroutine rm_to_center_of_mass_frame(mu, pos, vel, status)
    real(c_double), intent(in) :: mu(:)
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(out) :: status
    status = c_to_com_frame(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  subroutine rm_leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_leapfrog_kdk(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                            softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_leapfrog_dkd(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                            softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_yoshida4(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_yoshida4(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                        vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                        softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_triple_jump6(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_triple_jump6(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                            softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_triple_jump8(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_triple_jump8(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                            softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_to_jacobi(mu, pos, vel, jpos, jvel, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(inout) :: jpos(:, :), jvel(:, :)
    integer, intent(out) :: status
    status = c_to_jacobi(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                         vel, size(vel, 2, kind=c_size_t), jpos, size(jpos, 2, kind=c_size_t), &
                         jvel, size(jvel, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  subroutine rm_from_jacobi(mu, jpos, jvel, pos, vel, status)
    real(c_double), intent(in) :: mu(:), jpos(:, :), jvel(:, :)
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(out) :: status
    status = c_from_jacobi(mu, size(mu, kind=c_size_t), jpos, size(jpos, 2, kind=c_size_t), &
                           jvel, size(jvel, 2, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                           vel, size(vel, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  ! i and j are one-based body numbers.
  subroutine rm_closest_pair(pos, i, j, distance, status)
    real(c_double), intent(in) :: pos(:, :)
    integer, intent(out) :: i, j
    real(c_double), intent(out) :: distance
    integer, intent(out) :: status
    integer(c_size_t) :: ci, cj
    ci = 0
    cj = 0
    distance = 0
    status = c_closest_pair(pos, size(pos, 2, kind=c_size_t), ci, cj, distance, c_null_ptr)
    i = int(ci) + 1
    j = int(cj) + 1
  end subroutine

  ! result(1) is the time, result(2) the distance.
  subroutine rm_linear_closest_approach(r1, v1, r2, v2, dt, result, status)
    real(c_double), intent(in) :: r1(3), v1(3), r2(3), v2(3), dt
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    result = 0
    status = c_linear_closest_approach(r1, v1, r2, v2, dt, result, c_null_ptr)
  end subroutine

  subroutine rm_hill_radius(a, e, mu_body, mu_central, radius, status)
    real(c_double), intent(in) :: a, e, mu_body, mu_central
    real(c_double), intent(out) :: radius
    integer, intent(out) :: status
    radius = 0
    status = c_hill_radius(a, e, mu_body, mu_central, radius, c_null_ptr)
  end subroutine

  subroutine rm_min_free_fall_time(mu, pos, time, status)
    real(c_double), intent(in) :: mu(:), pos(:, :)
    real(c_double), intent(out) :: time
    integer, intent(out) :: status
    time = 0
    status = c_min_free_fall_time(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                                  time, c_null_ptr)
  end subroutine

  subroutine rm_min_crossing_time(pos, vel, time, status)
    real(c_double), intent(in) :: pos(:, :), vel(:, :)
    real(c_double), intent(out) :: time
    integer, intent(out) :: status
    time = 0
    status = c_min_crossing_time(pos, size(pos, 2, kind=c_size_t), vel, size(vel, 2, kind=c_size_t), &
                                 time, c_null_ptr)
  end subroutine

  subroutine rm_virial_ratio(mu, pos, vel, softening, ratio, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :), softening
    real(c_double), intent(out) :: ratio
    integer, intent(out) :: status
    ratio = 0
    status = c_virial_ratio(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), softening, ratio, c_null_ptr)
  end subroutine

end module ricemath_nbody

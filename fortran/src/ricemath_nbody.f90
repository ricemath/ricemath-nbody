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
  public :: rm_leapfrog_kdk, rm_leapfrog_dkd, rm_yoshida4, rm_yoshida6, rm_triple_jump6, rm_triple_jump8
  public :: rm_to_jacobi, rm_from_jacobi, rm_closest_pair, rm_linear_closest_approach
  public :: rm_hill_radius, rm_min_free_fall_time, rm_min_crossing_time, rm_virial_ratio
  public :: rm_add, rm_cross, rm_scale, rm_dot, rm_norm, rm_kick, rm_drift
  public :: rm_changeover_weight, rm_changeover_weight_derivative, rm_mutual_hill_radius
  public :: rm_linear_collision_time, rm_merge_pair, rm_suzuki4, rm_suzuki6
  public :: rm_moment_of_inertia, rm_moment_of_inertia_rate, rm_inertia_tensor
  public :: rm_pair_semi_major_axis, rm_pair_eccentricity, rm_min_pair_period
  public :: rm_kepler_drift, rm_wisdom_holman, rm_leapfrog_kdk_compensated
  public :: rm_hybrid_c99, rm_hybrid_dll98, rm_accelerations_tiled_nhp07, rm_accelerations_tree_bh86
  public :: rm_henon_units_hm86, rm_to_henon_hm86, rm_to_physical, rm_from_physical
  ! Numbers with an uncertainty: rm_hill_radius also accepts type(measured) arguments.
  public :: measured, measured_out, rm_hill_radius_u, rm_note_text
  public :: rm_changeover_weight_u, rm_changeover_weight_derivative_u, rm_mutual_hill_radius_u, rm_henon_units_hm86_u
  integer, parameter, public :: rm_bad_std_dev = 6, rm_bad_correlation = 7, rm_unavailable = 8
  integer, parameter, public :: rm_note_none = 0, rm_note_near_limit = 1, rm_note_unavailable = 2

  ! One measured number: a value and its standard deviation (0 is an exact input).
  type :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type

  ! One output: value, std_dev, the note (0 none, otherwise kind + 256 * (input + 1)) and the
  ! gradient, one entry for each input in the order of the arguments (the entries after the last
  ! input are 0).
  type :: measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer :: note = 0
    real(c_double) :: gradient(5) = 0
  end type

  ! The plain procedure and the uncertain one have the same name.
  interface rm_hill_radius
    module procedure rm_hill_radius, rm_hill_radius_u
  end interface
  interface rm_changeover_weight
    module procedure rm_changeover_weight, rm_changeover_weight_u
  end interface
  interface rm_changeover_weight_derivative
    module procedure rm_changeover_weight_derivative, rm_changeover_weight_derivative_u
  end interface
  interface rm_mutual_hill_radius
    module procedure rm_mutual_hill_radius, rm_mutual_hill_radius_u
  end interface
  interface rm_henon_units_hm86
    module procedure rm_henon_units_hm86, rm_henon_units_hm86_u
  end interface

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
    function c_yoshida6(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_yoshida6") result(s)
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
    function c_hill_radius_propagate(v, s, corr, ov, os, on, og, det) &
        bind(C, name="rm_nbody_hill_radius_propagate") result(st)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: v(*), s(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(inout) :: on(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: st
    end function
    function c_strlen(p) bind(C, name="strlen") result(n)
      import :: c_ptr, c_size_t
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function
  end interface

  ! C functions of the second set (capi headers ricemath_nbody.h, _hybrid.h and _x13.h).
  interface
    function c_add(a, b, out, det) bind(C, name="rm_nbody_add") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_cross(a, b, out, det) bind(C, name="rm_nbody_cross") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_scale(factor, a, out, det) bind(C, name="rm_nbody_scale") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: factor
      real(c_double), intent(in) :: a(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_dot(a, b, out, det) bind(C, name="rm_nbody_dot") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: a(*), b(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_norm(a, out, det) bind(C, name="rm_nbody_norm") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: a(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_kick(vel, nv, acc, na, h, det) bind(C, name="rm_nbody_kick") result(s)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(inout) :: vel(*)
      real(c_double), intent(in) :: acc(*)
      integer(c_size_t), value :: nv, na
      real(c_double), value :: h
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_drift(pos, np, vel, nv, h, det) bind(C, name="rm_nbody_drift") result(s)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(inout) :: pos(*)
      real(c_double), intent(in) :: vel(*)
      integer(c_size_t), value :: np, nv
      real(c_double), value :: h
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_changeover_weight(r, rc, out, det) bind(C, name="rm_nbody_changeover_weight") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r, rc
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_changeover_weight_derivative(r, rc, out, det) &
        bind(C, name="rm_nbody_changeover_weight_derivative") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: r, rc
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_mutual_hill_radius(a1, a2, mu1, mu2, muc, out, det) &
        bind(C, name="rm_nbody_mutual_hill_radius") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: a1, a2, mu1, mu2, muc
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_linear_collision_time(r1, v1, r2, v2, rsum, dt, present, out, det) &
        bind(C, name="rm_nbody_linear_collision_time") result(s)
      import :: c_double, c_int32_t, c_ptr, c_size_t
      real(c_double), intent(in) :: r1(*), v1(*), r2(*), v2(*)
      real(c_double), value :: rsum, dt
      integer(c_size_t), intent(inout) :: present
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_merge_pair(mu1, r1, v1, mu2, r2, v2, out, det) &
        bind(C, name="rm_nbody_merge_pair") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: mu1, mu2
      real(c_double), intent(in) :: r1(*), v1(*), r2(*), v2(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_suzuki4(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_suzuki4") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_suzuki6(mu, nm, pos, np, vel, nv, acc, na, soft, dt, steps, det) &
        bind(C, name="rm_nbody_suzuki6") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*)
      integer(c_size_t), value :: nm, np, nv, na
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_moment_of_inertia(mu, nm, pos, np, out, det) &
        bind(C, name="rm_nbody_moment_of_inertia") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_moment_of_inertia_rate(mu, nm, pos, np, vel, nv, out, det) &
        bind(C, name="rm_nbody_moment_of_inertia_rate") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_inertia_tensor(mu, nm, pos, np, out, det) &
        bind(C, name="rm_nbody_inertia_tensor") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_pair_semi_major_axis(mup, dr, dv, out, det) &
        bind(C, name="rm_nbody_pair_semi_major_axis") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: mup
      real(c_double), intent(in) :: dr(*), dv(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_pair_eccentricity(mup, dr, dv, out, det) &
        bind(C, name="rm_nbody_pair_eccentricity") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: mup
      real(c_double), intent(in) :: dr(*), dv(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_min_pair_period(mu, nm, pos, np, vel, nv, out, det) &
        bind(C, name="rm_nbody_min_pair_period") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_kepler_drift(gm, pos, vel, dt, out, det) &
        bind(C, name="rm_nbody_kepler_drift") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: gm, dt
      real(c_double), intent(in) :: pos(*), vel(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_wisdom_holman(mu, nm, pos, np, vel, nv, acc, na, jpos, njp, jvel, njv, dt, steps, det) &
        bind(C, name="rm_nbody_wisdom_holman") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*), jpos(*), jvel(*)
      integer(c_size_t), value :: nm, np, nv, na, njp, njv
      real(c_double), value :: dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_leapfrog_kdk_compensated(mu, nm, pos, np, vel, nv, acc, na, pc, npc, vc, nvc, soft, dt, steps, det) &
        bind(C, name="rm_nbody_leapfrog_kdk_compensated") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*)
      real(c_double), intent(inout) :: pos(*), vel(*), acc(*), pc(*), vc(*)
      integer(c_size_t), value :: nm, np, nv, na, npc, nvc
      real(c_double), value :: soft, dt
      integer(c_int32_t), value :: steps
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_hybrid_c99(mu, nm, pos, np, vel, nv, rc, nrc, q, nq, v, nvv, close, ncl, dt, steps, sub, det) &
        bind(C, name="rm_nbody_hybrid_c99") result(s)
      import :: c_double, c_size_t, c_int32_t, c_int8_t, c_ptr
      real(c_double), intent(in) :: mu(*), rc(*)
      real(c_double), intent(inout) :: pos(*), vel(*), q(*), v(*)
      integer(c_int8_t), intent(inout) :: close(*)
      integer(c_size_t), value :: nm, np, nv, nrc, nq, nvv, ncl
      real(c_double), value :: dt
      integer(c_int32_t), value :: steps, sub
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_hybrid_dll98(mu, nm, pos, np, vel, nv, rc, nrc, q, nq, v, nvv, close, ncl, dt, steps, &
                            levels, sub, ratio, det) bind(C, name="rm_nbody_hybrid_dll98") result(s)
      import :: c_double, c_size_t, c_int32_t, c_int8_t, c_ptr
      real(c_double), intent(in) :: mu(*), rc(*)
      real(c_double), intent(inout) :: pos(*), vel(*), q(*), v(*)
      integer(c_int8_t), intent(inout) :: close(*)
      integer(c_size_t), value :: nm, np, nv, nrc, nq, nvv, ncl
      real(c_double), value :: dt, ratio
      integer(c_int32_t), value :: steps
      integer(c_int8_t), value :: levels, sub
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_changeover_weight_propagate(v, s, corr, ov, os, on, og, det) &
        bind(C, name="rm_nbody_changeover_weight_propagate") result(st)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: v(*), s(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(inout) :: on(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: st
    end function
    function c_changeover_weight_derivative_propagate(v, s, corr, ov, os, on, og, det) &
        bind(C, name="rm_nbody_changeover_weight_derivative_propagate") result(st)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: v(*), s(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(inout) :: on(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: st
    end function
    function c_mutual_hill_radius_propagate(v, s, corr, ov, os, on, og, det) &
        bind(C, name="rm_nbody_mutual_hill_radius_propagate") result(st)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: v(*), s(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(inout) :: on(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: st
    end function
    function c_henon_units_hm86_propagate(v, s, corr, ov, os, on, og, det) &
        bind(C, name="rm_nbody_henon_units_hm86_propagate") result(st)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: v(*), s(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(inout) :: on(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: st
    end function
    function c_tree_node_size() bind(C, name="rm_nbody_tree_node_size") result(n)
      import :: c_size_t
      integer(c_size_t) :: n
    end function
    function c_tree_node_align() bind(C, name="rm_nbody_tree_node_align") result(n)
      import :: c_size_t
      integer(c_size_t) :: n
    end function
    function c_aligned_alloc(align, size) bind(C, name="aligned_alloc") result(p)
      import :: c_size_t, c_ptr
      integer(c_size_t), value :: align, size
      type(c_ptr) :: p
    end function
    subroutine c_free(p) bind(C, name="free")
      import :: c_ptr
      type(c_ptr), value :: p
    end subroutine
    function c_tiled(mu, nm, pos, np, soft, tile, acc, na, det) &
        bind(C, name="rm_nbody_accelerations_tiled_nhp07") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: acc(*)
      integer(c_size_t), value :: nm, np, tile, na
      real(c_double), value :: soft
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_tree(mu, nm, pos, np, soft, theta, nodes, nn, order, no, acc, na, det) &
        bind(C, name="rm_nbody_accelerations_tree_bh86") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(in) :: mu(*), pos(*)
      real(c_double), intent(inout) :: acc(*)
      integer(c_size_t), intent(inout) :: order(*)
      integer(c_size_t), value :: nm, np, nn, no, na
      real(c_double), value :: soft, theta
      type(c_ptr), value :: nodes
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_henon_units(m, r, g, out, det) bind(C, name="rm_nbody_henon_units_hm86") result(s)
      import :: c_double, c_int32_t, c_ptr
      real(c_double), value :: m, r, g
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_to_henon(mu, nm, pos, np, vel, nv, out, det) bind(C, name="rm_nbody_to_henon_hm86") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), intent(inout) :: mu(*), pos(*), vel(*), out(*)
      integer(c_size_t), value :: nm, np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_to_physical(l, m, t, pos, np, vel, nv, det) bind(C, name="rm_nbody_to_physical") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), value :: l, m, t
      real(c_double), intent(inout) :: pos(*), vel(*)
      integer(c_size_t), value :: np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
    end function
    function c_from_physical(l, m, t, pos, np, vel, nv, det) bind(C, name="rm_nbody_from_physical") result(s)
      import :: c_double, c_size_t, c_int32_t, c_ptr
      real(c_double), value :: l, m, t
      real(c_double), intent(inout) :: pos(*), vel(*)
      integer(c_size_t), value :: np, nv
      type(c_ptr), value :: det
      integer(c_int32_t) :: s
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

  subroutine rm_yoshida6(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_yoshida6(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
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

  ! Hill radius with uncertainty. One measured number for each input, in the order of the plain
  ! procedure. corr (optional) is the 4 x 4 correlation matrix; the default is the identity.
  ! A note is not a failure: status is 0 and out%note holds near_limit; read it after each call.
  ! On an error out is zero and status is the status of the C library.
  subroutine rm_hill_radius_u(a, e, mu_body, mu_central, out, status, corr)
    type(measured), intent(in) :: a, e, mu_body, mu_central
    type(measured_out), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), target, optional :: corr(4, 4)
    real(c_double) :: v(4), s(4), ov(1), os(1), og(4)
    integer(c_int32_t) :: on(1)
    type(c_ptr) :: cp
    v = [a%value, e%value, mu_body%value, mu_central%value]
    s = [a%std_dev, e%std_dev, mu_body%std_dev, mu_central%std_dev]
    ov = 0
    os = 0
    og = 0
    on = 0
    cp = c_null_ptr
    if (present(corr)) cp = c_loc(corr)
    status = c_hill_radius_propagate(v, s, cp, ov, os, on, og, c_null_ptr)
    if (status /= 0) return
    out%value = ov(1)
    out%std_dev = os(1)
    out%note = on(1)
    out%gradient(1:4) = og
  end subroutine

  ! The text of a note: empty for none, "near_limit: input N" (N counts from 1) or "unavailable".
  subroutine rm_changeover_weight_u(r, r_crit, out, status, corr)
    type(measured), intent(in) :: r, r_crit
    type(measured_out), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), target, optional :: corr(2, 2)
    real(c_double) :: v(2), s(2), ov(1), os(1), og(2)
    integer(c_int32_t) :: on(1)
    type(c_ptr) :: cp
    v = [r%value, r_crit%value]
    s = [r%std_dev, r_crit%std_dev]
    ov = 0
    os = 0
    og = 0
    on = 0
    cp = c_null_ptr
    if (present(corr)) cp = c_loc(corr)
    status = c_changeover_weight_propagate(v, s, cp, ov, os, on, og, c_null_ptr)
    if (status /= 0) return
    out%value = ov(1)
    out%std_dev = os(1)
    out%note = on(1)
    out%gradient = 0
    out%gradient(1:2) = og
  end subroutine

  subroutine rm_changeover_weight_derivative_u(r, r_crit, out, status, corr)
    type(measured), intent(in) :: r, r_crit
    type(measured_out), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), target, optional :: corr(2, 2)
    real(c_double) :: v(2), s(2), ov(1), os(1), og(2)
    integer(c_int32_t) :: on(1)
    type(c_ptr) :: cp
    v = [r%value, r_crit%value]
    s = [r%std_dev, r_crit%std_dev]
    ov = 0
    os = 0
    og = 0
    on = 0
    cp = c_null_ptr
    if (present(corr)) cp = c_loc(corr)
    status = c_changeover_weight_derivative_propagate(v, s, cp, ov, os, on, og, c_null_ptr)
    if (status /= 0) return
    out%value = ov(1)
    out%std_dev = os(1)
    out%note = on(1)
    out%gradient = 0
    out%gradient(1:2) = og
  end subroutine

  subroutine rm_mutual_hill_radius_u(a1, a2, mu1, mu2, mu_central, out, status, corr)
    type(measured), intent(in) :: a1, a2, mu1, mu2, mu_central
    type(measured_out), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), target, optional :: corr(5, 5)
    real(c_double) :: v(5), s(5), ov(1), os(1), og(5)
    integer(c_int32_t) :: on(1)
    type(c_ptr) :: cp
    v = [a1%value, a2%value, mu1%value, mu2%value, mu_central%value]
    s = [a1%std_dev, a2%std_dev, mu1%std_dev, mu2%std_dev, mu_central%std_dev]
    ov = 0
    os = 0
    og = 0
    on = 0
    cp = c_null_ptr
    if (present(corr)) cp = c_loc(corr)
    status = c_mutual_hill_radius_propagate(v, s, cp, ov, os, on, og, c_null_ptr)
    if (status /= 0) return
    out%value = ov(1)
    out%std_dev = os(1)
    out%note = on(1)
    out%gradient = 0
    out%gradient(1:5) = og
  end subroutine

  subroutine rm_henon_units_hm86_u(total_mass, virial_radius, g, out, status, corr)
    type(measured), intent(in) :: total_mass, virial_radius, g
    type(measured_out), intent(out) :: out(3)
    integer, intent(out) :: status
    real(c_double), intent(in), target, optional :: corr(3, 3)
    real(c_double) :: v(3), s(3), ov(3), os(3), og(9)
    integer(c_int32_t) :: on(3)
    type(c_ptr) :: cp
    integer :: i
    v = [total_mass%value, virial_radius%value, g%value]
    s = [total_mass%std_dev, virial_radius%std_dev, g%std_dev]
    ov = 0
    os = 0
    og = 0
    on = 0
    cp = c_null_ptr
    if (present(corr)) cp = c_loc(corr)
    status = c_henon_units_hm86_propagate(v, s, cp, ov, os, on, og, c_null_ptr)
    if (status /= 0) return
    do i = 1, 3
      out(i)%value = ov(i)
      out(i)%std_dev = os(i)
      out(i)%note = on(i)
      out(i)%gradient = 0
      out(i)%gradient(1:3) = og(3 * i - 2:3 * i)
    end do
  end subroutine

  function rm_note_text(note) result(text)
    integer, intent(in) :: note
    character(len=:), allocatable :: text
    character(len=12) :: digits
    select case (modulo(note, 256))
    case (1)
      write (digits, '(i0)') note / 256
      text = 'near_limit: input ' // trim(digits)
    case (2)
      text = 'unavailable'
    case default
      text = ''
    end select
  end function

  ! ---- Second set. Vectors have 3 values; arrays of bodies are (3, n). Every procedure sets status.

  subroutine rm_add(a, b, out, status)
    real(c_double), intent(in) :: a(3), b(3)
    real(c_double), intent(out) :: out(3)
    integer, intent(out) :: status
    out = 0
    status = c_add(a, b, out, c_null_ptr)
  end subroutine

  subroutine rm_cross(a, b, out, status)
    real(c_double), intent(in) :: a(3), b(3)
    real(c_double), intent(out) :: out(3)
    integer, intent(out) :: status
    out = 0
    status = c_cross(a, b, out, c_null_ptr)
  end subroutine

  subroutine rm_scale(factor, a, out, status)
    real(c_double), intent(in) :: factor, a(3)
    real(c_double), intent(out) :: out(3)
    integer, intent(out) :: status
    out = 0
    status = c_scale(factor, a, out, c_null_ptr)
  end subroutine

  subroutine rm_dot(a, b, out, status)
    real(c_double), intent(in) :: a(3), b(3)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_dot(a, b, o, c_null_ptr)
    out = o(1)
  end subroutine

  subroutine rm_norm(a, out, status)
    real(c_double), intent(in) :: a(3)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_norm(a, o, c_null_ptr)
    out = o(1)
  end subroutine

  ! vel = vel + h * acc.
  subroutine rm_kick(vel, acc, h, status)
    real(c_double), intent(inout) :: vel(:, :)
    real(c_double), intent(in) :: acc(:, :), h
    integer, intent(out) :: status
    status = c_kick(vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), h, c_null_ptr)
  end subroutine

  ! pos = pos + h * vel.
  subroutine rm_drift(pos, vel, h, status)
    real(c_double), intent(inout) :: pos(:, :)
    real(c_double), intent(in) :: vel(:, :), h
    integer, intent(out) :: status
    status = c_drift(pos, size(pos, 2, kind=c_size_t), vel, size(vel, 2, kind=c_size_t), h, c_null_ptr)
  end subroutine

  subroutine rm_changeover_weight(r, r_crit, weight, status)
    real(c_double), intent(in) :: r, r_crit
    real(c_double), intent(out) :: weight
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_changeover_weight(r, r_crit, o, c_null_ptr)
    weight = o(1)
  end subroutine

  subroutine rm_changeover_weight_derivative(r, r_crit, derivative, status)
    real(c_double), intent(in) :: r, r_crit
    real(c_double), intent(out) :: derivative
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_changeover_weight_derivative(r, r_crit, o, c_null_ptr)
    derivative = o(1)
  end subroutine

  subroutine rm_mutual_hill_radius(a1, a2, mu1, mu2, mu_central, radius, status)
    real(c_double), intent(in) :: a1, a2, mu1, mu2, mu_central
    real(c_double), intent(out) :: radius
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_mutual_hill_radius(a1, a2, mu1, mu2, mu_central, o, c_null_ptr)
    radius = o(1)
  end subroutine

  ! present is .false. when the bodies do not touch within dt; then time is 0.
  subroutine rm_linear_collision_time(r1, v1, r2, v2, radius_sum, dt, present, time, status)
    real(c_double), intent(in) :: r1(3), v1(3), r2(3), v2(3), radius_sum, dt
    logical, intent(out) :: present
    real(c_double), intent(out) :: time
    integer, intent(out) :: status
    integer(c_size_t) :: p
    real(c_double) :: o(1)
    p = 0
    o = 0
    status = c_linear_collision_time(r1, v1, r2, v2, radius_sum, dt, p, o, c_null_ptr)
    present = (status == 0 .and. p /= 0)
    time = o(1)
  end subroutine

  ! The merged body keeps the sum of mu, the mu-weighted position and velocity.
  subroutine rm_merge_pair(mu1, r1, v1, mu2, r2, v2, mu, r, v, status)
    real(c_double), intent(in) :: mu1, r1(3), v1(3), mu2, r2(3), v2(3)
    real(c_double), intent(out) :: mu, r(3), v(3)
    integer, intent(out) :: status
    real(c_double) :: o(7)
    o = 0
    status = c_merge_pair(mu1, r1, v1, mu2, r2, v2, o, c_null_ptr)
    mu = o(1)
    r = o(2:4)
    v = o(5:7)
  end subroutine

  subroutine rm_suzuki4(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_suzuki4(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                       vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                       softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_suzuki6(mu, pos, vel, acc, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_suzuki6(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                       vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                       softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  subroutine rm_moment_of_inertia(mu, pos, inertia, status)
    real(c_double), intent(in) :: mu(:), pos(:, :)
    real(c_double), intent(out) :: inertia
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_moment_of_inertia(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), o, c_null_ptr)
    inertia = o(1)
  end subroutine

  subroutine rm_moment_of_inertia_rate(mu, pos, vel, rate, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(out) :: rate
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_moment_of_inertia_rate(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                                      vel, size(vel, 2, kind=c_size_t), o, c_null_ptr)
    rate = o(1)
  end subroutine

  ! tensor(i, j) is the (i, j) entry of the 3 x 3 tensor (it is symmetric).
  subroutine rm_inertia_tensor(mu, pos, tensor, status)
    real(c_double), intent(in) :: mu(:), pos(:, :)
    real(c_double), intent(out) :: tensor(3, 3)
    integer, intent(out) :: status
    real(c_double) :: o(9)
    o = 0
    status = c_inertia_tensor(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), o, c_null_ptr)
    tensor = reshape(o, [3, 3])
  end subroutine

  subroutine rm_pair_semi_major_axis(mu_pair, dr, dv, axis, status)
    real(c_double), intent(in) :: mu_pair, dr(3), dv(3)
    real(c_double), intent(out) :: axis
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_pair_semi_major_axis(mu_pair, dr, dv, o, c_null_ptr)
    axis = o(1)
  end subroutine

  subroutine rm_pair_eccentricity(mu_pair, dr, dv, ecc, status)
    real(c_double), intent(in) :: mu_pair, dr(3), dv(3)
    real(c_double), intent(out) :: ecc
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_pair_eccentricity(mu_pair, dr, dv, o, c_null_ptr)
    ecc = o(1)
  end subroutine

  subroutine rm_min_pair_period(mu, pos, vel, period, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(out) :: period
    integer, intent(out) :: status
    real(c_double) :: o(1)
    o = 0
    status = c_min_pair_period(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                               vel, size(vel, 2, kind=c_size_t), o, c_null_ptr)
    period = o(1)
  end subroutine

  ! Moves one body on its Kepler orbit around a centre with gm = G M for a time dt.
  subroutine rm_kepler_drift(gm, pos, vel, dt, new_pos, new_vel, status)
    real(c_double), intent(in) :: gm, pos(3), vel(3), dt
    real(c_double), intent(out) :: new_pos(3), new_vel(3)
    integer, intent(out) :: status
    real(c_double) :: o(6)
    o = 0
    status = c_kepler_drift(gm, pos, vel, dt, o, c_null_ptr)
    new_pos = o(1:3)
    new_vel = o(4:6)
  end subroutine

  ! Body 1 is the central body. jpos and jvel are work arrays of shape (3, n).
  subroutine rm_wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps, status)
    real(c_double), intent(in) :: mu(:), dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :), jpos(:, :), jvel(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_wisdom_holman(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                             vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                             jpos, size(jpos, 2, kind=c_size_t), jvel, size(jvel, 2, kind=c_size_t), &
                             dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  ! pos_c and vel_c hold the compensation terms; keep them between calls (start with 0).
  subroutine rm_leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps, status)
    real(c_double), intent(in) :: mu(:), softening, dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :), acc(:, :), pos_c(:, :), vel_c(:, :)
    integer, intent(in) :: steps
    integer, intent(out) :: status
    status = c_leapfrog_kdk_compensated(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                                        vel, size(vel, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), &
                                        pos_c, size(pos_c, 2, kind=c_size_t), vel_c, size(vel_c, 2, kind=c_size_t), &
                                        softening, dt, int(steps, c_int32_t), c_null_ptr)
  end subroutine

  ! Body 1 is central. r_crit(n) is the changeover radius of each body. The work arrays are inside.
  subroutine rm_hybrid_c99(mu, pos, vel, r_crit, dt, steps, substeps, status)
    real(c_double), intent(in) :: mu(:), r_crit(:), dt
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(in) :: steps, substeps
    integer, intent(out) :: status
    real(c_double), allocatable :: q(:, :), v(:, :)
    integer(c_int8_t), allocatable :: cl(:)
    allocate (q(3, size(pos, 2)), v(3, size(pos, 2)), cl(size(pos, 2)))
    q = 0
    v = 0
    cl = 0_c_int8_t
    status = c_hybrid_c99(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                          vel, size(vel, 2, kind=c_size_t), r_crit, size(r_crit, kind=c_size_t), &
                          q, size(q, 2, kind=c_size_t), v, size(v, 2, kind=c_size_t), &
                          cl, size(cl, kind=c_size_t), dt, int(steps, c_int32_t), &
                          int(substeps, c_int32_t), c_null_ptr)
  end subroutine

  ! levels is at most 8, substeps at least 1, ratio in (0, 1).
  subroutine rm_hybrid_dll98(mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio, status)
    real(c_double), intent(in) :: mu(:), r_crit(:), dt, ratio
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(in) :: steps, levels, substeps
    integer, intent(out) :: status
    real(c_double), allocatable :: q(:, :), v(:, :)
    integer(c_int8_t), allocatable :: cl(:)
    if (levels < 0 .or. levels > 255 .or. substeps < 0 .or. substeps > 255) then
      status = 1
      return
    end if
    allocate (q(3, size(pos, 2)), v(3, size(pos, 2)), cl(size(pos, 2)))
    q = 0
    v = 0
    cl = 0_c_int8_t
    status = c_hybrid_dll98(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                            vel, size(vel, 2, kind=c_size_t), r_crit, size(r_crit, kind=c_size_t), &
                            q, size(q, 2, kind=c_size_t), v, size(v, 2, kind=c_size_t), &
                            cl, size(cl, kind=c_size_t), dt, int(steps, c_int32_t), &
                            int(levels, c_int8_t), int(substeps, c_int8_t), ratio, c_null_ptr)
  end subroutine

  subroutine rm_accelerations_tiled_nhp07(mu, pos, softening, tile, acc, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), softening
    integer, intent(in) :: tile
    real(c_double), intent(inout) :: acc(:, :)
    integer, intent(out) :: status
    status = c_tiled(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), softening, &
                     int(max(tile, 0), c_size_t), acc, size(acc, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  ! theta is the opening angle (0 gives the direct sum). The tree cells are inside.
  subroutine rm_accelerations_tree_bh86(mu, pos, softening, theta, acc, status)
    real(c_double), intent(in) :: mu(:), pos(:, :), softening, theta
    real(c_double), intent(inout) :: acc(:, :)
    integer, intent(out) :: status
    integer(c_size_t) :: cell, align, count, bytes
    integer(c_size_t), allocatable :: order(:)
    type(c_ptr) :: nodes
    cell = c_tree_node_size()
    align = c_tree_node_align()
    count = 16_c_size_t * size(pos, 2, kind=c_size_t) + 64_c_size_t
    bytes = ((count * cell + align - 1_c_size_t) / align) * align
    nodes = c_aligned_alloc(align, bytes)
    if (.not. c_associated(nodes)) then
      status = 4
      return
    end if
    allocate (order(max(size(pos, 2), 1)))
    order = 0
    status = c_tree(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), softening, theta, &
                    nodes, count, order, size(pos, 2, kind=c_size_t), acc, size(acc, 2, kind=c_size_t), c_null_ptr)
    call c_free(nodes)
  end subroutine

  ! units = [length, mass, time] of the Henon system.
  subroutine rm_henon_units_hm86(total_mass, virial_radius, g, units, status)
    real(c_double), intent(in) :: total_mass, virial_radius, g
    real(c_double), intent(out) :: units(3)
    integer, intent(out) :: status
    units = 0
    status = c_henon_units(total_mass, virial_radius, g, units, c_null_ptr)
  end subroutine

  ! mu, pos and vel change in place. units = [length, mass, time] of the scaling.
  subroutine rm_to_henon_hm86(mu, pos, vel, units, status)
    real(c_double), intent(inout) :: mu(:), pos(:, :), vel(:, :)
    real(c_double), intent(out) :: units(3)
    integer, intent(out) :: status
    units = 0
    status = c_to_henon(mu, size(mu, kind=c_size_t), pos, size(pos, 2, kind=c_size_t), &
                        vel, size(vel, 2, kind=c_size_t), units, c_null_ptr)
  end subroutine

  subroutine rm_to_physical(length, mass, time, pos, vel, status)
    real(c_double), intent(in) :: length, mass, time
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(out) :: status
    status = c_to_physical(length, mass, time, pos, size(pos, 2, kind=c_size_t), &
                           vel, size(vel, 2, kind=c_size_t), c_null_ptr)
  end subroutine

  subroutine rm_from_physical(length, mass, time, pos, vel, status)
    real(c_double), intent(in) :: length, mass, time
    real(c_double), intent(inout) :: pos(:, :), vel(:, :)
    integer, intent(out) :: status
    status = c_from_physical(length, mass, time, pos, size(pos, 2, kind=c_size_t), &
                             vel, size(vel, 2, kind=c_size_t), c_null_ptr)
  end subroutine

end module ricemath_nbody

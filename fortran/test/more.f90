! Reference tests of the second set of procedures. The reference files are the ones of the Rust
! tests, read in place (tests/data/ and tests/fixtures/); no value is typed here.
! Route O: |y - o| <= k * eps * scale, with the k and scale of the row.
program more
  use, intrinsic :: iso_c_binding, only: c_double
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf, ieee_is_nan
  use rm_testkit
  use ricemath_nbody
  implicit none

  call init_paths()
  call load_systems()
  call test_changeover()
  call test_inertia()
  call test_pair_elements()
  call test_collision()
  call test_kepler_drift()
  call test_integrators('suzuki.tsv')
  call test_integrators('leapfrog_compensated.tsv')
  call test_wisdom_holman()
  call test_tree_and_tiled()
  call test_units()
  call test_hybrid()
  call test_vectors()
  call test_data_vectors()
  call test_invalid_inputs()
  print '(a,i0,a,i0,a)', 'more: ', checks, ' checks, ', bad, ' failures'
  if (bad /= 0 .or. checks < 1500) error stop 'more: FAILED'
  print '(a)', 'more: ok'

contains

  function open_data(name) result(u)
    character(len=*), intent(in) :: name
    integer :: u
    open (newunit=u, file=datadir // '/' // name, status='old', action='read')
  end function

  function next_row(u, line) result(ok)
    integer, intent(in) :: u
    character(len=*), intent(inout) :: line
    logical :: ok
    integer :: ios
    ok = .false.
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) return
      if (is_data(line)) then
        ok = .true.
        return
      end if
    end do
  end function

  ! Columns: function case args error o scale k x
  subroutine test_changeover()
    character(len=:), allocatable :: line, fn
    real(dp), allocatable :: a(:)
    real(dp) :: y, o, scale, k
    integer :: u, status
    allocate (character(len=20000) :: line)
    u = open_data('changeover.tsv')
    do while (next_row(u, line))
      fn = field(line, 1)
      a = nums(field(line, 3))
      select case (fn)
      case ('changeover_weight')
        call rm_changeover_weight(a(1), a(2), y, status)
      case ('changeover_weight_derivative')
        call rm_changeover_weight_derivative(a(1), a(2), y, status)
      case ('mutual_hill_radius')
        call rm_mutual_hill_radius(a(1), a(2), a(3), a(4), a(5), y, status)
      case default
        error stop 'changeover.tsv: unknown function'
      end select
      if (field(line, 4) /= '-') then
        call check_error(fn // ' ' // field(line, 2), status, field(line, 4))
        cycle
      end if
      if (status /= 0) then
        call fail(fn // ' ' // field(line, 2), 'unexpected error')
        cycle
      end if
      o = num1(field(line, 5))
      scale = num1(field(line, 6))
      k = num1(field(line, 7))
      call check(fn // ' ' // field(line, 2), y, o, scale, k)
    end do
    close (u)
  end subroutine

  ! Columns: function case mu pos vel error o scale k x. o and scale are lists for the tensor.
  subroutine test_inertia()
    character(len=:), allocatable :: line, fn, tag
    real(dp), allocatable :: mu(:), p(:), v(:), o(:), sc(:)
    real(dp), allocatable :: pos(:, :), vel(:, :)
    real(dp) :: y, k, t(3, 3), flat(9)
    integer :: u, status, n, i
    allocate (character(len=20000) :: line)
    u = open_data('inertia.tsv')
    do while (next_row(u, line))
      fn = field(line, 1)
      tag = fn // ' ' // field(line, 2)
      mu = nums(field(line, 3))
      p = nums(field(line, 4))
      v = nums(field(line, 5))
      n = size(mu)
      pos = reshape(p, [3, size(p) / 3])
      vel = reshape(v, [3, max(size(v) / 3, 0)])
      if (field(line, 2) == 'short_pos') pos = pos(:, 1:size(pos, 2) - 1)
      if (field(line, 2) == 'short_vel') vel = vel(:, 1:size(vel, 2) - 1)
      select case (fn)
      case ('moment_of_inertia')
        call rm_moment_of_inertia(mu, pos, y, status)
        flat = 0
        flat(1) = y
      case ('moment_of_inertia_rate')
        call rm_moment_of_inertia_rate(mu, pos, vel, y, status)
        flat = 0
        flat(1) = y
      case ('inertia_tensor')
        call rm_inertia_tensor(mu, pos, t, status)
        flat = reshape(t, [9])
      case default
        error stop 'inertia.tsv: unknown function'
      end select
      if (field(line, 6) /= '-') then
        call check_error(tag, status, field(line, 6))
        cycle
      end if
      if (status /= 0) then
        call fail(tag, 'unexpected error')
        cycle
      end if
      o = nums(field(line, 7))
      sc = nums(field(line, 8))
      k = num1(field(line, 9))
      do i = 1, size(o)
        call check(tag, flat(i), o(i), sc(min(i, size(sc))), k)
      end do
    end do
    close (u)
    if (n < 0) error stop 'unreachable'
  end subroutine

  ! Columns: function case mu pos vel error o scale k x. min_pair_period lists bodies with ';'.
  subroutine test_pair_elements()
    character(len=:), allocatable :: line, fn, tag
    real(dp), allocatable :: mu(:), p(:), v(:)
    real(dp) :: y, o, scale, k
    integer :: u, status
    allocate (character(len=20000) :: line)
    u = open_data('pair_elements.tsv')
    do while (next_row(u, line))
      fn = field(line, 1)
      tag = fn // ' ' // field(line, 2)
      mu = nums(field(line, 3))
      p = nums(field(line, 4))
      v = nums(field(line, 5))
      select case (fn)
      case ('pair_semi_major_axis')
        call rm_pair_semi_major_axis(mu(1), p, v, y, status)
      case ('pair_eccentricity')
        call rm_pair_eccentricity(mu(1), p, v, y, status)
      case ('min_pair_period')
        call rm_min_pair_period(mu, reshape(p, [3, size(p) / 3]), reshape(v, [3, size(v) / 3]), y, status)
      case default
        error stop 'pair_elements.tsv: unknown function'
      end select
      if (field(line, 6) /= '-') then
        call check_error(tag, status, field(line, 6))
        cycle
      end if
      if (status /= 0) then
        call fail(tag, 'unexpected error')
        cycle
      end if
      o = num1(field(line, 7))
      scale = num1(field(line, 8))
      k = num1(field(line, 9))
      call check(tag, y, o, scale, k)
    end do
    close (u)
  end subroutine

  ! Columns: function case args error t. linear_collision_time: bound 4 eps max(|t|, 1).
  subroutine test_collision()
    character(len=:), allocatable :: line, fn, tag
    real(dp), allocatable :: a(:)
    real(dp) :: t, m, r(3), v(3), mu
    logical :: present
    integer :: u, status
    allocate (character(len=20000) :: line)
    u = open_data('collision.tsv')
    do while (next_row(u, line))
      fn = field(line, 1)
      tag = fn // ' ' // field(line, 2)
      a = nums(field(line, 3))
      if (fn == 'linear_collision_time') then
        call rm_linear_collision_time(a(1:3), a(4:6), a(7:9), a(10:12), a(13), a(14), present, t, status)
        if (field(line, 4) /= '-') then
          call check_error(tag, status, field(line, 4))
        else if (status /= 0) then
          call fail(tag, 'unexpected error')
        else if (field(line, 5) == 'none') then
          checks = checks + 1
          if (present) call fail(tag, 'a time was found')
        else
          checks = checks + 1
          m = num1(field(line, 5))
          if (.not. present) then
            call fail(tag, 'no time found')
          else if (abs(t - m) > 4 * epsilon(1.0_dp) * max(abs(m), 1.0_dp)) then
            call fail(tag, 'time')
          end if
        end if
      else
        ! merge_pair row: the reference is the combined mu; position and velocity are the
        ! mu-weighted means.
        call rm_merge_pair(a(1), a(2:4), a(5:7), a(8), a(9:11), a(12:14), mu, r, v, status)
        if (status /= 0) then
          call fail(tag, 'unexpected error')
          cycle
        end if
        m = num1(field(line, 5))
        call check(tag, mu, m, m, 4.0_dp)
        call check(tag // ' pos', r(1), (a(1) * a(2) + a(8) * a(9)) / (a(1) + a(8)), abs(a(2)) + abs(a(9)) + 1, 8.0_dp)
        call check(tag // ' vel', v(2), (a(1) * a(6) + a(8) * a(13)) / (a(1) + a(8)), abs(a(6)) + abs(a(13)) + 1, 8.0_dp)
      end if
    end do
    close (u)
  end subroutine

  ! Columns: function case args system index error o scale k x. args: gm, pos, vel, dt.
  subroutine test_kepler_drift()
    character(len=:), allocatable :: line, tag
    real(dp), allocatable :: a(:)
    real(dp) :: np(3), nv(3), res(6)
    integer :: u, status, idx
    allocate (character(len=20000) :: line)
    u = open_data('kepler_drift.tsv')
    do while (next_row(u, line))
      tag = 'kepler_drift ' // field(line, 2)
      a = nums(field(line, 3))
      call rm_kepler_drift(a(1), a(2:4), a(5:7), a(8), np, nv, status)
      if (field(line, 6) /= '-') then
        call check_error(tag, status, field(line, 6))
        cycle
      end if
      if (status /= 0) then
        call fail(tag, 'unexpected error')
        cycle
      end if
      res = [np, nv]
      idx = nint(num1(field(line, 5)))
      call check(tag, res(idx + 1), num1(field(line, 7)), num1(field(line, 8)), num1(field(line, 9)))
    end do
    close (u)
  end subroutine

  ! suzuki and the compensated leapfrog. Columns: function case args system index error o scale k x.
  subroutine test_integrators(file)
    character(len=*), intent(in) :: file
    character(len=:), allocatable :: line, fn, label, sysid, tag
    real(dp), allocatable :: a(:), mu(:), res(:)
    real(dp), allocatable :: pos(:, :), vel(:, :), acc(:, :), pc(:, :), vc(:, :)
    integer :: u, status, n, np, nv, nw, npc, nvc, si, s, i, idx, steps
    allocate (character(len=200000) :: line)
    u = open_data(file)
    do while (next_row(u, line))
      fn = field(line, 1)
      label = field(line, 2)
      tag = fn // ' ' // label
      a = nums(field(line, 3))
      sysid = field(line, 4)
      if (sysid == 'circular') sysid = 'kepler'
      idx = nint(num1(field(line, 5)))
      si = 0
      do s = 1, nsys
        if (trim(sysname(s)) == sysid) si = s
      end do
      if (si == 0) then
        print '(a)', 'unknown system: ' // sysid // ' in ' // tag
        error stop 'unknown system'
      end if
      n = sysn(si)
      np = n
      nv = n
      nw = n
      if (label == 'short_pos' .and. n > 0) np = n - 1
      if (label == 'short_vel' .and. n > 0) nv = n - 1
      if (label == 'short_acc' .and. n > 0) nw = n - 1
      npc = n
      nvc = n
      if (label == 'short_pos_c' .and. n > 0) npc = n - 1
      if (label == 'short_vel_c' .and. n > 0) nvc = n - 1
      allocate (mu(n), pos(3, np), vel(3, nv), acc(3, nw), pc(3, npc), vc(3, nvc))
      do i = 1, n
        mu(i) = sysvals(7 * i - 6, si)
      end do
      do i = 1, np
        pos(:, i) = sysvals(7 * i - 5:7 * i - 3, si)
      end do
      do i = 1, nv
        vel(:, i) = sysvals(7 * i - 2:7 * i, si)
      end do
      acc = 0
      pc = 0
      vc = 0
      if (field(line, 4) == 'circular') then
        mu(2) = 0
        vel(:, 2) = [0.0_dp, 1.0_dp, 0.0_dp]
      end if
      if (label == 'nan_pos_c') pc(2, 1) = ieee_value(1.0_dp, ieee_quiet_nan)
      if (label == 'nan_vel_c') vc(2, 1) = ieee_value(1.0_dp, ieee_quiet_nan)
      if (label == 'inf_pos_c') pc(3, 1) = ieee_value(1.0_dp, ieee_positive_inf)
      if (label == 'inf_vel_c') vc(3, 1) = ieee_value(1.0_dp, ieee_positive_inf)
      steps = nint(a(3))
      select case (fn)
      case ('suzuki4')
        call rm_suzuki4(mu, pos, vel, acc, a(1), a(2), steps, status)
      case ('suzuki6')
        call rm_suzuki6(mu, pos, vel, acc, a(1), a(2), steps, status)
      case ('leapfrog_kdk_compensated')
        call rm_leapfrog_kdk_compensated(mu, pos, vel, acc, pc, vc, a(1), a(2), steps, status)
      case default
        error stop 'unknown integrator'
      end select
      if (field(line, 6) /= '-') then
        call check_error(tag, status, field(line, 6))
      else if (status /= 0) then
        call fail(tag, 'unexpected error')
      else
        allocate (res(6 * n))
        do i = 1, n
          res(6 * i - 5:6 * i - 3) = pos(:, i)
          res(6 * i - 2:6 * i) = vel(:, i)
        end do
        call check(tag, res(idx + 1), num1(field(line, 7)), num1(field(line, 8)), num1(field(line, 9)))
        deallocate (res)
      end if
      deallocate (mu, pos, vel, acc, pc, vc)
    end do
    close (u)
  end subroutine

  ! Columns: function case mu pos vel dt steps error o scale k x. o: p and v of each body.
  subroutine test_wisdom_holman()
    character(len=:), allocatable :: line, tag
    real(dp), allocatable :: mu(:), p(:), v(:), o(:)
    real(dp), allocatable :: pos(:, :), vel(:, :), acc(:, :), jp(:, :), jv(:, :)
    real(dp) :: k, scale
    integer :: u, status, i, n, steps
    allocate (character(len=20000) :: line)
    u = open_data('wisdom_holman.tsv')
    do while (next_row(u, line))
      if (field(line, 8) /= '-') cycle
      tag = 'wisdom_holman ' // field(line, 2)
      mu = nums(field(line, 3))
      p = nums(field(line, 4))
      v = nums(field(line, 5))
      n = size(mu)
      pos = reshape(p, [3, n])
      vel = reshape(v, [3, n])
      allocate (acc(3, n), jp(3, n), jv(3, n))
      acc = 0
      jp = 0
      jv = 0
      steps = nint(num1(field(line, 7)))
      call rm_wisdom_holman(mu, pos, vel, acc, jp, jv, num1(field(line, 6)), steps, status)
      if (status /= 0) then
        call fail(tag, 'unexpected error')
      else
        o = nums(field(line, 9))
        scale = num1(field(line, 10))
        k = num1(field(line, 11))
        do i = 1, n
          call check(tag, pos(1, i), o(6 * i - 5), scale, k)
          call check(tag, pos(2, i), o(6 * i - 4), scale, k)
          call check(tag, pos(3, i), o(6 * i - 3), scale, k)
          call check(tag, vel(1, i), o(6 * i - 2), scale, k)
          call check(tag, vel(2, i), o(6 * i - 1), scale, k)
          call check(tag, vel(3, i), o(6 * i), scale, k)
        end do
      end if
      deallocate (acc, jp, jv)
    end do
    close (u)
  end subroutine

  ! tree.tsv: mu x y z ax ay az, softening 0.05. Error: |got - ref| / |ref| per body.
  subroutine read_tree(mu, pos, ref)
    real(dp), allocatable, intent(out) :: mu(:), pos(:, :), ref(:, :)
    character(len=:), allocatable :: line
    real(dp), allocatable :: x(:), mut(:), post(:, :), reft(:, :)
    integer :: u, n
    allocate (character(len=2000) :: line)
    allocate (mut(200), post(3, 200), reft(3, 200))
    n = 0
    u = open_data('tree.tsv')
    do while (next_row(u, line))
      n = n + 1
      x = nums(replace_tabs(line))
      mut(n) = x(1)
      post(:, n) = x(2:4)
      reft(:, n) = x(5:7)
    end do
    close (u)
    mu = mut(1:n)
    pos = post(:, 1:n)
    ref = reft(:, 1:n)
  end subroutine

  function replace_tabs(s) result(t)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: t
    integer :: i
    t = trim(s)
    do i = 1, len(t)
      if (t(i:i) == achar(9)) t(i:i) = ','
    end do
  end function

  function worst_error(acc, ref) result(w)
    real(dp), intent(in) :: acc(:, :), ref(:, :)
    real(dp) :: w
    integer :: i
    w = 0
    do i = 1, size(ref, 2)
      w = max(w, norm2(acc(:, i) - ref(:, i)) / norm2(ref(:, i)))
    end do
  end function

  subroutine test_tree_and_tiled()
    real(dp), allocatable :: mu(:), pos(:, :), ref(:, :), acc(:, :)
    integer, parameter :: tiles(5) = [1, 5, 16, 48, 1000]
    integer :: i, status
    real(dp) :: w
    call read_tree(mu, pos, ref)
    allocate (acc(3, size(mu)))
    do i = 1, size(tiles)
      acc = 0
      call rm_accelerations_tiled_nhp07(mu, pos, 0.05_dp, tiles(i), acc, status)
      checks = checks + 1
      if (status /= 0) then
        call fail('tiled', 'unexpected error')
      else if (worst_error(acc, ref) >= 1.0e-12_dp) then
        call fail('tiled', 'reference')
      end if
    end do
    acc = 0
    call rm_accelerations_tree_bh86(mu, pos, 0.05_dp, 0.0_dp, acc, status)
    w = worst_error(acc, ref)
    checks = checks + 1
    if (status /= 0 .or. w >= 1.0e-12_dp) call fail('tree theta 0', 'reference')
    acc = 0
    call rm_accelerations_tree_bh86(mu, pos, 0.05_dp, 0.3_dp, acc, status)
    checks = checks + 1
    if (status /= 0 .or. worst_error(acc, ref) >= 1.0e-2_dp) call fail('tree theta 0.3', 'reference')
    acc = 0
    call rm_accelerations_tree_bh86(mu, pos, 0.05_dp, 0.7_dp, acc, status)
    w = worst_error(acc, ref)
    checks = checks + 1
    if (status /= 0 .or. w >= 1.0e-1_dp .or. w <= 1.0e-6_dp) call fail('tree theta 0.7', 'reference')
  end subroutine

  ! units.tsv: 14 numbers per body (mu pos vel before and after the scaling); last row: M L T.
  subroutine test_units()
    character(len=:), allocatable :: line
    real(dp), allocatable :: x(:), all(:, :)
    real(dp), allocatable :: mu(:), pos(:, :), vel(:, :), p0(:, :), v0(:, :)
    real(dp) :: unit(3), last(3), tm, e0, e1
    integer :: u, n, i, status
    allocate (character(len=4000) :: line)
    allocate (all(14, 100))
    n = 0
    u = open_data('units.tsv')
    do while (next_row(u, line))
      x = nums(replace_tabs(line))
      if (size(x) == 14) then
        n = n + 1
        all(:, n) = x
      else
        last = x(1:3)
      end if
    end do
    close (u)
    allocate (mu(n), pos(3, n), vel(3, n), p0(3, n), v0(3, n))
    do i = 1, n
      mu(i) = all(1, i)
      pos(:, i) = all(2:4, i)
      vel(:, i) = all(5:7, i)
    end do
    p0 = pos
    v0 = vel
    call rm_to_center_of_mass_frame(mu, p0, v0, status)
    call rm_to_henon_hm86(mu, pos, vel, unit, status)
    checks = checks + 1
    if (status /= 0) then
      call fail('to_henon_hm86', 'unexpected error')
      return
    end if
    ! unit = [length, mass, time]; the file has mass, length, time.
    call check_rel('henon mass', unit(2), last(1), 1.0e-12_dp)
    call check_rel('henon length', unit(1), last(2), 1.0e-12_dp)
    call check_rel('henon time', unit(3), last(3), 1.0e-12_dp)
    do i = 1, n
      call check_rel('henon mu', mu(i), all(8, i), 1.0e-12_dp)
      call check_rel('henon x', pos(1, i), all(9, i), 1.0e-12_dp)
      call check_rel('henon y', pos(2, i), all(10, i), 1.0e-12_dp)
      call check_rel('henon z', pos(3, i), all(11, i), 1.0e-12_dp)
      call check_rel('henon vx', vel(1, i), all(12, i), 1.0e-12_dp)
      call check_rel('henon vy', vel(2, i), all(13, i), 1.0e-12_dp)
      call check_rel('henon vz', vel(3, i), all(14, i), 1.0e-12_dp)
    end do
    ! The definition of the units: M = 1, G = 1, E = -1/4.
    call rm_energy(mu, pos, vel, 0.0_dp, e1, status)
    call check_rel('henon mass sum', sum(mu), 1.0_dp, 1.0e-14_dp)
    call check_rel('henon energy', e1, -0.25_dp, 1.0e-13_dp)
    ! Round trip: to_physical returns the centre-of-mass frame start values.
    call rm_to_physical(unit(1), unit(2), unit(3), pos, vel, status)
    if (status /= 0) call fail('to_physical', 'unexpected error')
    do i = 1, n
      call check_rel('to_physical x', pos(1, i), p0(1, i), 1.0e-12_dp)
      call check_rel('to_physical vy', vel(2, i), v0(2, i), 1.0e-12_dp)
    end do
    call rm_from_physical(unit(1), unit(2), unit(3), pos, vel, status)
    if (status /= 0) call fail('from_physical', 'unexpected error')
    do i = 1, n
      call check_rel('from_physical x', pos(1, i), all(9, i), 1.0e-12_dp)
      call check_rel('from_physical vy', vel(2, i), all(13, i), 1.0e-12_dp)
    end do
    ! henon_units_hm86: the time unit is sqrt(r^3 / (G M)) by the definition.
    call rm_henon_units_hm86(2.0_dp * last(1), 3.0_dp * last(2), 1.0_dp + last(3), unit, status)
    tm = sqrt((3.0_dp * last(2))**3 / ((1.0_dp + last(3)) * 2.0_dp * last(1)))
    call check_rel('henon_units time', unit(3), tm, 1.0e-14_dp)
    call check_rel('henon_units length', unit(1), 3.0_dp * last(2), 1.0e-15_dp)
    call check_rel('henon_units mass', unit(2), 2.0_dp * last(1), 1.0e-15_dp)
    e0 = e1
    if (e0 > 1.0e300_dp) error stop 'unreachable'
  end subroutine

  ! hybrid.tsv: body mu x0 y0 vx0 vy0 x y vx vy at t = 6 (planar). dt = 0.1, 60 steps,
  ! r_crit 0.08. Bounds of the Rust test: error below 5e-5 for both methods.
  subroutine test_hybrid()
    character(len=:), allocatable :: line
    real(dp), allocatable :: x(:), tab(:, :)
    real(dp), allocatable :: mu(:), pos(:, :), vel(:, :), rc(:)
    real(dp) :: worst
    integer :: u, n, i, status, method
    allocate (character(len=2000) :: line)
    allocate (tab(10, 50))
    n = 0
    u = open_data('hybrid.tsv')
    do while (next_row(u, line))
      x = nums(replace_tabs(line))
      n = n + 1
      tab(:, n) = x
    end do
    close (u)
    allocate (mu(n), pos(3, n), vel(3, n), rc(n))
    do method = 1, 2
      do i = 1, n
        mu(i) = tab(2, i)
        pos(:, i) = [tab(3, i), tab(4, i), 0.0_dp]
        vel(:, i) = [tab(5, i), tab(6, i), 0.0_dp]
      end do
      rc = 0.08_dp
      if (method == 1) then
        call rm_hybrid_c99(mu, pos, vel, rc, 0.1_dp, 60, 8, status)
      else
        call rm_hybrid_dll98(mu, pos, vel, rc, 0.1_dp, 60, 4, 3, 0.5_dp, status)
      end if
      checks = checks + 1
      if (status /= 0) then
        call fail('hybrid', 'unexpected error')
        cycle
      end if
      worst = 0
      do i = 1, n
        worst = max(worst, abs(pos(1, i) - tab(7, i)), abs(pos(2, i) - tab(8, i)), &
                    abs(vel(1, i) - tab(9, i)), abs(vel(2, i) - tab(10, i)))
      end do
      if (worst >= 5.0e-5_dp) call fail('hybrid', 'reference')
    end do
  end subroutine

  ! add, dot, norm, kick and drift on the bodies of the systems against the Fortran intrinsics.
  subroutine test_vectors()
    real(dp) :: a(3), b(3), c(3), d, h
    real(dp), allocatable :: pos(:, :), vel(:, :), acc(:, :), p2(:, :), v2(:, :)
    integer :: s, n, i, status
    h = 0.125_dp
    do s = 1, nsys
      n = sysn(s)
      if (n < 2) cycle
      if (any(.not. (abs(sysvals(1:7 * n, s)) < huge(1.0_dp)))) cycle
      allocate (pos(3, n), vel(3, n), acc(3, n))
      do i = 1, n
        pos(:, i) = sysvals(7 * i - 5:7 * i - 3, s)
        vel(:, i) = sysvals(7 * i - 2:7 * i, s)
      end do
      acc = pos - vel
      a = pos(:, 1)
      b = vel(:, 2)
      call rm_add(a, b, c, status)
      checks = checks + 1
      if (status /= 0 .or. any(abs(c - (a + b)) > 0.0_dp)) call fail('add', 'sum')
      call rm_scale(h, a, c, status)
      checks = checks + 1
      if (status /= 0 .or. any(abs(c - h * a) > 0.0_dp)) call fail('scale', 'product')
      call rm_cross(a, b, c, status)
      checks = checks + 1
      if (status /= 0) call fail('cross', 'status')
      call check('cross x', c(1), a(2)*b(3)-a(3)*b(2), abs(a(2)*b(3))+abs(a(3)*b(2)), 4.0_dp)
      call check('cross y', c(2), a(3)*b(1)-a(1)*b(3), abs(a(3)*b(1))+abs(a(1)*b(3)), 4.0_dp)
      call check('cross z', c(3), a(1)*b(2)-a(2)*b(1), abs(a(1)*b(2))+abs(a(2)*b(1)), 4.0_dp)
      call rm_dot(a, b, d, status)
      call check('dot', d, dot_product(a, b), sum(abs(a * b)), 16.0_dp)
      call rm_norm(a, d, status)
      call check('norm', d, norm2(a), norm2(a), 4.0_dp)
      p2 = pos
      v2 = vel
      call rm_kick(v2, acc, h, status)
      checks = checks + 1
      if (status /= 0 .or. any(abs(v2 - (vel + h * acc)) > 4 * epsilon(1.0_dp) * (abs(vel) + abs(h * acc)))) &
        call fail('kick', 'value')
      call rm_drift(p2, vel, h, status)
      checks = checks + 1
      if (status /= 0 .or. any(abs(p2 - (pos + h * vel)) > 4 * epsilon(1.0_dp) * (abs(pos) + abs(h * vel)))) &
        call fail('drift', 'value')
      deallocate (pos, vel, acc)
    end do
  end subroutine

  ! Given the reference positions and forces, replay cross and scale against scalar arithmetic.
  subroutine test_data_vectors()
    character(len=4000) :: line
    real(dp) :: a(3), b(3), c(3), factor, want(3)
    integer :: u, status, i, rows
    rows = 0
    u = open_data('tree.tsv')
    do while (next_row(u, line))
      factor = num1(field(line, 1))
      do i = 1, 3
        a(i) = num1(field(line, i + 1))
        b(i) = num1(field(line, i + 4))
      end do
      call rm_scale(factor, a, c, status)
      if (status /= 0) call fail('scale data', 'status')
      do i = 1, 3
        call check_rel('scale data', c(i), factor * a(i), 1.0e-12_dp)
      end do
      call rm_cross(a, b, c, status)
      if (status /= 0) call fail('cross data', 'status')
      want = [a(2)*b(3)-a(3)*b(2), a(3)*b(1)-a(1)*b(3), a(1)*b(2)-a(2)*b(1)]
      do i = 1, 3
        call check_rel('cross data', c(i), want(i), 1.0e-12_dp)
      end do
      rows = rows + 1
    end do
    close(u)
    if (rows == 0) call fail('vector data', 'empty')
    call rm_scale(0.0_dp, b, c, status)
    if (status /= 0 .or. any(abs(c) > 0.0_dp)) call fail('scale zero', 'value')
    call rm_cross(b, b, c, status)
    if (status /= 0 .or. any(abs(c) > 0.0_dp)) call fail('cross self', 'value')
  end subroutine

  ! One invalid input for each procedure: the process goes on and the status has kind 1.
  subroutine test_invalid_inputs()
    real(dp) :: mu(2), pos(3, 2), vel(3, 2), acc(3, 2), jp(3, 2), jv(3, 2), pc(3, 2), vc(3, 2)
    real(dp) :: mz(2), tens(3, 3), v3(3), w3(3), x, nan, units(3), rc(2), r(3), mm
    logical :: present
    integer :: status
    nan = ieee_nan()
    mu = [1.0_dp, 1.0e-3_dp]
    pos = reshape([0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp, 0.0_dp], [3, 2])
    vel = reshape([0.0_dp, 0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp], [3, 2])
    acc = 0
    jp = 0
    jv = 0
    pc = 0
    vc = 0
    rc = 0.1_dp
    v3 = [1.0_dp, 0.0_dp, 0.0_dp]
    w3 = [0.0_dp, nan, 0.0_dp]
    ! These five check no input (documented): a NaN gives status 0 and a NaN result.
    call rm_add(v3, w3, r, status)
    checks = checks + 1
    if (status /= 0 .or. .not. ieee_is_nan(r(2))) call fail('add nan', 'must pass the NaN on')
    call rm_dot(v3, w3, x, status)
    checks = checks + 1
    if (status /= 0 .or. .not. ieee_is_nan(x)) call fail('dot nan', 'must pass the NaN on')
    call rm_norm(w3, x, status)
    checks = checks + 1
    if (status /= 0 .or. .not. ieee_is_nan(x)) call fail('norm nan', 'must pass the NaN on')
    acc = 0
    call rm_kick(vel, acc(:, 1:1), 0.1_dp, status)
    checks = checks + 1
    if (status /= 0) call fail('kick short', 'a short acc is used up to its length')
    call rm_drift(pos, vel(:, 1:1), 0.1_dp, status)
    checks = checks + 1
    if (status /= 0) call fail('drift short', 'a short vel is used up to its length')
    call rm_changeover_weight(-1.0_dp, 1.0_dp, x, status)
    call check_bad('changeover_weight', status)
    call rm_changeover_weight_derivative(1.0_dp, -1.0_dp, x, status)
    call check_bad('changeover_weight_derivative', status)
    call rm_mutual_hill_radius(1.0_dp, 1.0_dp, 1.0_dp, 1.0_dp, -1.0_dp, x, status)
    call check_bad('mutual_hill_radius', status)
    call rm_linear_collision_time(v3, v3, v3, v3, -1.0_dp, 1.0_dp, present, x, status)
    call check_bad('linear_collision_time', status)
    call rm_merge_pair(-1.0_dp, v3, v3, 1.0_dp, v3, v3, mm, r, w3, status)
    call check_bad('merge_pair', status)
    call rm_suzuki4(mu, pos, vel, acc, -1.0_dp, 0.1_dp, 1, status)
    call check_bad('suzuki4', status)
    call rm_suzuki6(mu(1:1), pos, vel, acc, 0.0_dp, 0.1_dp, 1, status)
    call check_bad('suzuki6', status)
    call rm_moment_of_inertia(mu(1:1), pos, x, status)
    call check_bad('moment_of_inertia', status)
    call rm_moment_of_inertia_rate(mu, pos, vel(:, 1:1), x, status)
    call check_bad('moment_of_inertia_rate', status)
    call rm_inertia_tensor(mu(1:1), pos, tens, status)
    call check_bad('inertia_tensor', status)
    call rm_pair_semi_major_axis(-1.0_dp, v3, v3, x, status)
    call check_bad('pair_semi_major_axis', status)
    call rm_pair_eccentricity(-1.0_dp, v3, v3, x, status)
    call check_bad('pair_eccentricity', status)
    call rm_min_pair_period(mu(1:1), pos, vel, x, status)
    call check_bad('min_pair_period', status)
    call rm_kepler_drift(-1.0_dp, v3, v3, 0.1_dp, r, w3, status)
    call check_bad('kepler_drift', status)
    call rm_wisdom_holman(mu, pos, vel, acc, jp(:, 1:1), jv, 0.1_dp, 1, status)
    call check_bad('wisdom_holman', status)
    call rm_leapfrog_kdk_compensated(mu, pos, vel, acc, pc(:, 1:1), vc, 0.0_dp, 0.1_dp, 1, status)
    call check_bad('leapfrog_kdk_compensated', status)
    call rm_hybrid_c99(mu, pos, vel, rc, 0.1_dp, 1, 0, status)
    call check_bad('hybrid_c99', status)
    call rm_hybrid_dll98(mu, pos, vel, rc, 0.1_dp, 1, 99, 1, 0.5_dp, status)
    call check_bad('hybrid_dll98', status)
    call rm_accelerations_tiled_nhp07(mu, pos, 0.0_dp, 0, acc, status)
    call check_bad('accelerations_tiled_nhp07', status)
    call rm_accelerations_tree_bh86(mu, pos, 0.0_dp, nan, acc, status)
    call check_bad('accelerations_tree_bh86', status)
    call rm_henon_units_hm86(0.0_dp, 1.0_dp, 1.0_dp, units, status)
    call check_bad('henon_units_hm86', status)
    mz = 0
    call rm_to_henon_hm86(mz, pos, vel, units, status)
    call check_bad('to_henon_hm86', status)
    call rm_to_physical(0.0_dp, 1.0_dp, 1.0_dp, pos, vel, status)
    call check_bad('to_physical', status)
    call rm_from_physical(1.0_dp, 1.0_dp, nan, pos, vel, status)
    call check_bad('from_physical', status)
  end subroutine

  function ieee_nan() result(x)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(dp) :: x
    x = ieee_value(1.0_dp, ieee_quiet_nan)
  end function

end program more

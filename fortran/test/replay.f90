! Replays the cases of tests/fixtures/cases.tsv for the bound functions.
! Route O: |y - o| <= k * eps * scale; a row with scale 0 must give o exactly.
! An error row must give a status of the stated kind, and the process must go on.
! The folder of the fixtures comes from the variable RICEMATH_FIXTURES (default ../tests/fixtures).
program replay
  use, intrinsic :: iso_c_binding, only: c_double
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_nbody
  implicit none
  integer, parameter :: dp = c_double
  integer, parameter :: maxn = 64
  real(dp), allocatable :: sysvals(:, :)
  character(len=32), allocatable :: sysname(:)
  integer, allocatable :: sysn(:)
  integer :: nsys = 0, rows = 0, errrows = 0, bad = 0
  character(len=:), allocatable :: dir

  call load_systems()
  call run_cases()
  call extra_checks()
  print '(a,i0,a,i0,a,i0,a)', 'replay: ', rows, ' rows, ', errrows, ' error rows, ', bad, ' failures'
  if (bad /= 0 .or. rows < 1000 .or. errrows < 50) error stop 'replay: FAILED'
  print '(a)', 'replay: ok'

contains

  function fixtures_dir() result(d)
    character(len=:), allocatable :: d
    character(len=1024) :: buf
    integer :: n, st
    call get_environment_variable('RICEMATH_FIXTURES', buf, n, st)
    if (st == 0 .and. n > 0) then
      d = trim(buf)
    else
      d = '../tests/fixtures'
    end if
  end function

  function field(line, k) result(s)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: s
    integer :: i, start, cnt
    cnt = 1
    start = 1
    do i = 1, len_trim(line)
      if (line(i:i) == achar(9)) then
        if (cnt == k) then
          s = line(start:i - 1)
          return
        end if
        cnt = cnt + 1
        start = i + 1
      end if
    end do
    if (cnt == k) then
      s = line(start:len_trim(line))
    else
      s = ''
    end if
  end function

  function nums(s) result(v)
    character(len=*), intent(in) :: s
    real(dp), allocatable :: v(:)
    integer :: i, start, cnt, k
    if (s == '-' .or. len_trim(s) == 0) then
      allocate (v(0))
      return
    end if
    cnt = 1
    do i = 1, len(s)
      if (s(i:i) == ',') cnt = cnt + 1
    end do
    allocate (v(cnt))
    start = 1
    k = 0
    do i = 1, len(s) + 1
      if (i == len(s) + 1 .or. s(min(i, len(s)):min(i, len(s))) == ',') then
        if (i <= len(s) .or. start <= len(s)) then
          k = k + 1
          read (s(start:i - 1), *) v(k)
        end if
        start = i + 1
      end if
    end do
  end function

  subroutine load_systems()
    character(len=:), allocatable :: line
    integer :: u, ios, n
    character(len=:), allocatable :: fs
    real(dp), allocatable :: vals(:)
    allocate (character(len=200000) :: line)
    allocate (sysvals(7 * maxn, 40), sysname(40), sysn(40))
    dir = fixtures_dir()
    open (newunit=u, file=dir // '/systems.tsv', status='old', action='read')
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:6) == 'system') cycle
      nsys = nsys + 1
      sysname(nsys) = field(line, 1)
      fs = field(line, 2)
      read (fs, *) n
      vals = nums(field(line, 3))
      if (size(vals) /= 7 * n) error stop 'systems.tsv: bad row'
      sysn(nsys) = n
      sysvals(1:7 * n, nsys) = vals
    end do
    close (u)
  end subroutine

  subroutine run_cases()
    character(len=:), allocatable :: line
    integer :: u, ios
    allocate (character(len=200000) :: line)
    open (newunit=u, file=dir // '/cases.tsv', status='old', action='read')
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call one_row(line)
    end do
    close (u)
  end subroutine

  subroutine one_row(line)
    character(len=*), intent(in) :: line
    character(len=:), allocatable :: fs, fn, label, sysid, want
    real(dp), allocatable :: args(:), res(:)
    real(dp), allocatable :: mu(:), pos(:, :), vel(:, :), acc(:, :), jp(:, :), jv(:, :)
    real(dp) :: o, scale, k, y, unit, tmp(3), tmp2(3), d, one
    integer :: idx, s, n, np, nv, nw, si, i, j, status, nsteps, kind
    logical :: ok

    fn = field(line, 1)
    label = field(line, 2)
    args = nums(field(line, 3))
    sysid = field(line, 4)
    fs = field(line, 5)
    read (fs, *) idx
    want = field(line, 6)
    ! An error row has '-' for o, scale and k: they are read only for a value row.
    o = 0
    scale = 0
    k = 0
    if (want == '-') then
      fs = field(line, 7)
      read (fs, *) o
      fs = field(line, 8)
      read (fs, *) scale
      fs = field(line, 9)
      read (fs, *) k
    end if
    n = 0
    si = 0
    if (sysid /= '-') then
      do s = 1, nsys
        if (trim(sysname(s)) == sysid) si = s
      end do
      if (si == 0) error stop 'unknown system'
      n = sysn(si)
    end if
    np = n
    nv = n
    nw = n
    if (label == 'short_pos' .and. n > 0) np = n - 1
    if (label == 'short_vel' .and. n > 0) nv = n - 1
    if ((label == 'short_acc' .or. label == 'short_out') .and. n > 0) nw = n - 1
    allocate (mu(n), pos(3, np), vel(3, nv), acc(3, nw), jp(3, nw), jv(3, n))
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
    jp = 0
    jv = 0
    allocate (res(0))
    status = -1

    select case (fn)
    case ('accelerations')
      call rm_accelerations(mu, pos, argv(args, 0), acc, status)
      res = reshape(acc, [3 * nw])
    case ('energy')
      call rm_energy(mu, pos, vel, argv(args, 0), one, status)
      res = [one]
    case ('momentum')
      call rm_momentum(mu, vel, tmp, status)
      res = tmp
    case ('angular_momentum')
      call rm_angular_momentum(mu, pos, vel, tmp, status)
      res = tmp
    case ('center_of_mass')
      call rm_center_of_mass(mu, pos, vel, tmp, tmp2, status)
      res = [tmp, tmp2]
    case ('to_center_of_mass_frame')
      call rm_to_center_of_mass_frame(mu, pos, vel, status)
      res = interleave(pos, vel)
    case ('leapfrog_kdk', 'leapfrog_dkd', 'yoshida4', 'yoshida6', 'triple_jump6', 'triple_jump8')
      nsteps = int(argv(args, 2))
      select case (fn)
      case ('leapfrog_kdk')
        call rm_leapfrog_kdk(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      case ('leapfrog_dkd')
        call rm_leapfrog_dkd(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      case ('yoshida4')
        call rm_yoshida4(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      case ('yoshida6')
        call rm_yoshida6(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      case ('triple_jump6')
        call rm_triple_jump6(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      case default
        call rm_triple_jump8(mu, pos, vel, acc, argv(args, 0), argv(args, 1), nsteps, status)
      end select
      res = interleave(pos, vel)
    case ('to_jacobi')
      call rm_to_jacobi(mu, pos, vel, jp, jv, status)
      res = interleave(jp, jv)
    case ('from_jacobi')
      call rm_from_jacobi(mu, pos, vel, jp, jv, status)
      res = interleave(jp, jv)
    case ('closest_pair')
      call rm_closest_pair(pos, i, j, d, status)
      res = [real(i - 1, dp), real(j - 1, dp), d]
    case ('linear_closest_approach')
      call rm_linear_closest_approach(args(1:3), args(4:6), args(7:9), args(10:12), args(13), tmp(1:2), status)
      res = tmp(1:2)
    case ('hill_radius')
      call rm_hill_radius(argv(args, 0), argv(args, 1), argv(args, 2), argv(args, 3), one, status)
      res = [one]
    case ('min_free_fall_time')
      call rm_min_free_fall_time(mu, pos, one, status)
      res = [one]
    case ('min_crossing_time')
      call rm_min_crossing_time(pos, vel, one, status)
      res = [one]
    case ('virial_ratio')
      call rm_virial_ratio(mu, pos, vel, argv(args, 0), one, status)
      res = [one]
    case default
      error stop 'unknown function in cases.tsv'
    end select

    rows = rows + 1
    if (want /= '-') then
      errrows = errrows + 1
      kind = rm_invalid_input
      if (want == 'NoValue') kind = rm_no_value
      if (status == 0 .or. rm_error_kind(status) /= kind) call fail(fn, label, 'wrong error kind')
      return
    end if
    if (status /= 0) then
      call fail(fn, label, 'unexpected error status')
      return
    end if
    if (idx + 1 > size(res)) then
      call fail(fn, label, 'missing component')
      return
    end if
    y = res(idx + 1)
    unit = epsilon(1.0_dp) * scale
    ok = .not. ieee_is_nan(y) .and. abs(y - o) <= k * unit
    if (.not. ok) call fail(fn, label, 'route O')

  end subroutine

  function argv(args, m) result(a)
    real(dp), intent(in) :: args(:)
    integer, intent(in) :: m
    real(dp) :: a
    a = 0
    if (m + 1 <= size(args)) a = args(m + 1)
  end function

  function interleave(p, v) result(r)
    real(dp), intent(in) :: p(:, :), v(:, :)
    real(dp), allocatable :: r(:)
    integer :: i, m
    m = min(size(p, 2), size(v, 2))
    allocate (r(6 * m))
    do i = 1, m
      r(6 * i - 5:6 * i - 3) = p(:, i)
      r(6 * i - 2:6 * i) = v(:, i)
    end do
  end function

  subroutine fail(fn, label, why)
    character(len=*), intent(in) :: fn, label, why
    bad = bad + 1
    if (bad <= 20) print '(a)', 'FAIL ' // fn // ' ' // label // ': ' // why
  end subroutine

  ! The process must go on after bad input: null-sized and short arrays give a status.
  subroutine extra_checks()
    real(dp) :: mu(2), pos(3, 2), vel(3, 2), acc(3, 2), e, three(3)
    integer :: status
    mu = [1.0_dp, 1.0e-3_dp]
    pos = reshape([0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp, 0.0_dp], [3, 2])
    vel = 0
    acc = 0
    call rm_energy(mu, pos, vel, -1.0_dp, e, status)
    if (status == 0 .or. rm_error_kind(status) /= rm_invalid_input) call fail('energy', 'softening', 'no error')
    call rm_momentum(mu(1:1), vel, three, status)
    if (status == 0) call fail('momentum', 'length', 'no error')
    call rm_energy(mu, pos, vel, 0.0_dp, e, status)
    if (status /= 0) call fail('energy', 'valid', 'error')
    if (len(rm_version()) == 0) call fail('version', '', 'empty')
    rows = rows + 4
    errrows = errrows + 2
  end subroutine

end program replay

! Helpers of the reference tests in more.f90: paths, tab fields, number lists and the systems.
module rm_testkit
  use, intrinsic :: iso_c_binding, only: c_double
  implicit none
  integer, parameter :: dp = c_double
  integer, parameter :: maxn = 64
  real(dp), allocatable :: sysvals(:, :)
  character(len=32), allocatable :: sysname(:)
  integer, allocatable :: sysn(:)
  integer :: nsys = 0, checks = 0, bad = 0
  character(len=:), allocatable :: fixdir, datadir

contains

  subroutine init_paths()
    character(len=1024) :: buf
    integer :: n, st
    call get_environment_variable('RICEMATH_FIXTURES', buf, n, st)
    if (st == 0 .and. n > 0) then
      fixdir = trim(buf)
    else
      fixdir = '../tests/fixtures'
    end if
    datadir = fixdir // '/../data'
  end subroutine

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

  ! A list of numbers separated by commas or semicolons; '-' gives an empty list.
  function nums(s0) result(v)
    character(len=*), intent(in) :: s0
    real(dp), allocatable :: v(:)
    character(len=:), allocatable :: s
    integer :: i, start, cnt, k
    s = s0
    do i = 1, len(s)
      if (s(i:i) == ';') s(i:i) = ','
    end do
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
      if (i == len(s) + 1) then
        k = k + 1
        read (s(start:i - 1), *) v(k)
      else if (s(i:i) == ',') then
        k = k + 1
        read (s(start:i - 1), *) v(k)
        start = i + 1
      end if
    end do
  end function

  function num1(s) result(x)
    character(len=*), intent(in) :: s
    real(dp) :: x
    read (s, *) x
  end function

  function is_data(line) result(yes)
    character(len=*), intent(in) :: line
    logical :: yes
    yes = len_trim(line) > 0 .and. line(1:1) /= '#' .and. line(1:8) /= 'function'
  end function

  subroutine load_systems()
    character(len=:), allocatable :: line, fs
    integer :: u, ios, n
    real(dp), allocatable :: vals(:)
    allocate (character(len=200000) :: line)
    allocate (sysvals(7 * maxn, 40), sysname(40), sysn(40))
    open (newunit=u, file=fixdir // '/systems.tsv', status='old', action='read')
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

  ! Route O check: |y - o| <= k eps scale; scale 0 needs y == o.
  subroutine check(what, y, o, scale, k)
    character(len=*), intent(in) :: what
    real(dp), intent(in) :: y, o, scale, k
    checks = checks + 1
    if (.not. (abs(y - o) <= k * epsilon(1.0_dp) * scale)) call fail(what, 'value')
  end subroutine

  subroutine check_rel(what, y, o, tol)
    character(len=*), intent(in) :: what
    real(dp), intent(in) :: y, o, tol
    checks = checks + 1
    if (.not. (abs(y - o) <= tol * max(abs(o), 1.0e-3_dp))) call fail(what, 'relative value')
  end subroutine

  ! An error row: the status must be of the stated kind (1 invalid input, 2 no value).
  subroutine check_error(what, status, want)
    character(len=*), intent(in) :: what, want
    integer, intent(in) :: status
    integer :: kind
    checks = checks + 1
    kind = 1
    if (want == 'NoValue') kind = 2
    if (status == 0 .or. iand(status, 255) /= kind) call fail(what, 'wrong error kind')
  end subroutine

  subroutine check_bad(what, status)
    character(len=*), intent(in) :: what
    integer, intent(in) :: status
    checks = checks + 1
    if (status == 0 .or. iand(status, 255) /= 1) call fail(what, 'invalid input not rejected')
  end subroutine

  subroutine fail(what, why)
    character(len=*), intent(in) :: what, why
    bad = bad + 1
    if (bad <= 30) print '(a)', 'FAIL ' // what // ': ' // why
  end subroutine

end module rm_testkit

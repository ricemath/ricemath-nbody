! Numbers with an uncertainty: the generic rm_hill_radius with measured arguments.
! Replays the hill_radius rows of tests/data/uncertain_reference.tsv, then checks the plain call,
! the near_limit note, the errors and the correlation argument.
! The file comes from the variable RICEMATH_UNCERTAIN_REFERENCE (default ../tests/data/uncertain_reference.tsv).
program uncertain
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_nbody
  use rm_testkit, only: field, nums
  implicit none
  integer, parameter :: dp = c_double
  integer :: bad = 0, rows = 0

  call replay()
  call replay_more()
  call plain_call()
  call notes_and_errors()
  call correlation()
  print '(a,i0,a,i0,a)', 'uncertain: ', rows, ' reference rows, ', bad, ' failures'
  if (bad /= 0 .or. rows < 12) error stop 'uncertain: FAILED'
  print '(a)', 'uncertain: ok'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      bad = bad + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine

  logical function near(got, want)
    real(dp), intent(in) :: got, want
    near = abs(got - want) <= 1.0e-9_dp * abs(want) + 1.0e-12_dp
  end function

  ! Given the reference table, when the uncertain call runs, then value, std_dev and gradient agree.
  subroutine replay()
    character(len=4096) :: line
    character(len=1024) :: path
    integer :: u, ios, n, t(6), k, i, p
    real(dp) :: v(4), s(4), g(4), want, std
    type(measured_out) :: out
    integer :: status
    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', path, n, status)
    if (status /= 0 .or. n == 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'uncertain: cannot open the reference table'
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      if (line(1:11) /= 'hill_radius' .or. line(12:12) /= achar(9)) cycle
      ! t(k) is the position of the k-th tab.
      k = 0
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) then
          k = k + 1
          t(k) = i
        end if
      end do
      read (line(t(2) + 1:t(3) - 1), *) v
      read (line(t(3) + 1:t(4) - 1), *) s
      read (line(t(4) + 1:t(5) - 1), *) want
      read (line(t(5) + 1:t(6) - 1), *) g
      read (line(t(6) + 1:len_trim(line)), *) std
      call rm_hill_radius(measured(v(1), s(1)), measured(v(2), s(2)), measured(v(3), s(3)), &
                          measured(v(4), s(4)), out, status)
      call check(status == 0, 'hill_radius status')
      call check(near(out%value, want), 'hill_radius value')
      call check(near(out%std_dev, std), 'hill_radius std_dev')
      do p = 1, 4
        call check(near(out%gradient(p), g(p)), 'hill_radius gradient')
      end do
      call check(out%note == 0, 'hill_radius no note')
      rows = rows + 1
    end do
    close (u)
  end subroutine

  ! The rows of the other functions: changeover_weight, changeover_weight_derivative,
  ! mutual_hill_radius and the three outputs of henon_units_hm86.
  subroutine replay_more()
    character(len=:), allocatable :: line, fn
    character(len=1024) :: path
    real(dp), allocatable :: v(:), sd(:), g(:), w(:), z(:)
    real(dp) :: want, std
    type(measured_out) :: out, o3(3)
    integer :: u, ios, n, status, st, i, which
    allocate (character(len=4096) :: line)
    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', path, n, st)
    if (st /= 0 .or. n == 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'uncertain: cannot open the reference table'
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      fn = field(line, 1)
      if (fn == 'hill_radius') cycle
      v = nums(field(line, 3))
      sd = nums(field(line, 4))
      w = nums(field(line, 5))
      want = w(1)
      g = nums(field(line, 6))
      z = nums(field(line, 7))
      std = z(1)
      select case (fn)
      case ('changeover_weight')
        call rm_changeover_weight(measured(v(1), sd(1)), measured(v(2), sd(2)), out, status)
      case ('changeover_weight_derivative')
        call rm_changeover_weight_derivative(measured(v(1), sd(1)), measured(v(2), sd(2)), out, status)
      case ('mutual_hill_radius')
        call rm_mutual_hill_radius(measured(v(1), sd(1)), measured(v(2), sd(2)), measured(v(3), sd(3)), &
                                   measured(v(4), sd(4)), measured(v(5), sd(5)), out, status)
      case default
        call rm_henon_units_hm86(measured(v(1), sd(1)), measured(v(2), sd(2)), measured(v(3), sd(3)), o3, status)
        which = 1
        if (fn == 'henon_units_hm86_mass') which = 2
        if (fn == 'henon_units_hm86_time') which = 3
        out = o3(which)
      end select
      call check(status == 0, fn // ' status')
      call check(near(out%value, want), fn // ' value')
      call check(near(out%std_dev, std), fn // ' std_dev')
      do i = 1, size(g)
        call check(near(out%gradient(i), g(i)), fn // ' gradient')
      end do
      rows = rows + 1
    end do
    close (u)
  end subroutine

  ! Given plain arguments, when the generic name is called, then the plain procedure runs; the
  ! uncertain value has the same bits.
  subroutine plain_call()
    real(dp) :: radius
    integer :: status
    type(measured_out) :: out
    call rm_hill_radius(1.0_dp, 0.2_dp, 0.0003_dp, 1.3_dp, radius, status)
    call check(status == 0, 'plain status')
    call rm_hill_radius(measured(1.0_dp, 0.01_dp), measured(0.2_dp, 0.02_dp), &
                        measured(0.0003_dp, 1.0e-5_dp), measured(1.3_dp, 0.03_dp), out, status)
    call check(out%value == radius, 'same bits as the plain call')
  end subroutine

  ! Given an input near its limit, then the result is complete with the note and status 0; given a
  ! bad std_dev or a nominal value out of range, then the status is an error.
  subroutine notes_and_errors()
    type(measured_out) :: out
    integer :: status
    real(dp) :: radius
    ! e = 0.01 with std_dev 0.01: within 2 std_dev of the limit e >= 0.
    call rm_hill_radius(measured(1.0_dp, 0.0_dp), measured(0.01_dp, 0.01_dp), &
                        measured(0.0003_dp, 0.0_dp), measured(1.3_dp, 0.0_dp), out, status)
    call check(status == 0, 'near_limit status stays 0')
    call check(modulo(out%note, 256) == rm_note_near_limit, 'near_limit note')
    call check(rm_note_text(out%note) == 'near_limit: input 2', 'near_limit text: ' // rm_note_text(out%note))
    call check(out%value > 0, 'near_limit gives the result')
    call rm_hill_radius(measured(1.0_dp, 0.0_dp), measured(0.2_dp, -1.0_dp), &
                        measured(0.0003_dp, 0.0_dp), measured(1.3_dp, 0.0_dp), out, status)
    call check(rm_error_kind(status) == rm_bad_std_dev .or. modulo(status, 256) == rm_bad_std_dev, &
               'negative std_dev is an error')
    call rm_hill_radius(measured(1.0_dp, 0.0_dp), measured(1.5_dp, 0.0_dp), &
                        measured(0.0003_dp, 0.0_dp), measured(1.3_dp, 0.0_dp), out, status)
    call check(status /= 0, 'e outside the range is an error')
    call rm_hill_radius(1.0_dp, 1.5_dp, 0.0003_dp, 1.3_dp, radius, status)
    call check(status /= 0, 'the plain call gives the same error')
    call check(rm_note_text(0) == '', 'no note, no text')
    call check(rm_note_text(2) == 'unavailable', 'unavailable text')
  end subroutine

  ! Given an identity matrix, the result is the one without a matrix; a full correlation changes it.
  subroutine correlation()
    type(measured_out) :: a, b, c
    integer :: status, i
    real(dp) :: r(4, 4)
    type(measured) :: x(4)
    x = [measured(1.0_dp, 0.01_dp), measured(0.2_dp, 0.02_dp), measured(0.0003_dp, 1.0e-5_dp), &
         measured(1.3_dp, 0.03_dp)]
    r = 0
    do i = 1, 4
      r(i, i) = 1
    end do
    call rm_hill_radius(x(1), x(2), x(3), x(4), a, status)
    call rm_hill_radius(x(1), x(2), x(3), x(4), b, status, r)
    call check(a%std_dev == b%std_dev, 'identity matrix equals no matrix')
    r(1, 4) = 0.5_dp
    r(4, 1) = 0.5_dp
    call rm_hill_radius(x(1), x(2), x(3), x(4), c, status, r)
    call check(status == 0 .and. c%std_dev /= a%std_dev, 'correlation changes std_dev')
  end subroutine

end program uncertain

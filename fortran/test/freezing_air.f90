! Compare t_freezing_air and ct_freezing_air with tests/data/freezing_air.tsv (f64) and
! tests/data/freezing_air_f32.tsv (f32), read in place, at the tolerance of the Rust test:
! |y - o| <= k * eps * scale. A row with an error name must give a status other than OK.
! The directory comes from RICEMATH_TEOS10_DATA, else ../tests/data (fpm runs in fortran/).
program freezing_air
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  use ricemath_teos10_bulk, only: teos10_bulk_output_count
  implicit none
  character(len=1024) :: dir
  integer :: nlen, total, bad
  total = 0
  bad = 0
  call get_environment_variable('RICEMATH_TEOS10_DATA', dir, nlen)
  if (nlen <= 0) dir = '../tests/data'
  call run_file(trim(dir) // '/freezing_air.tsv', .false., total, bad)
  call run_file(trim(dir) // '/freezing_air_f32.tsv', .true., total, bad)
  print '(a,i0,a,i0,a)', 'freezing_air: ', total, ' rows, ', bad, ' differences'
  if (total < 200 .or. bad /= 0) error stop 1
contains
  subroutine split(line, f, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: f(8)
    integer, intent(out) :: n
    integer :: pos, start
    f = ''
    n = 0
    start = 1
    do pos = 1, len_trim(line) + 1
      if (pos == len_trim(line) + 1 .or. line(min(pos, len(line)):min(pos, len(line))) == char(9)) then
        n = n + 1
        if (n <= 8 .and. pos > start) f(n) = line(start:pos - 1)
        start = pos + 1
      end if
    end do
  end subroutine

  subroutine run_file(path, single, total, bad)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    integer, intent(inout) :: total, bad
    character(len=4096) :: line
    character(len=64) :: f(8)
    integer :: unit, ios, n, status
    real(c_double) :: sa, p, sf, o, scale, k, y, tol
    real(c_float) :: sa4, p4, sf4, y4
    open(newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', path
      error stop 2
    end if
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f, n)
      if (n < 8) cycle
      ! Given a generated scalar row, when queried, then its bulk output count is one.
      if (teos10_bulk_output_count(trim(f(1))) /= 1) error stop 3
      read(f(2), *) sa
      read(f(3), *) p
      read(f(4), *) sf
      total = total + 1
      status = -1
      y = 0.0_c_double
      sa4 = real(sa, c_float)
      p4 = real(p, c_float)
      sf4 = real(sf, c_float)
      select case (trim(f(1)))
      case ('t_freezing_air')
        if (single) then
          status = teos10_t_freezing_air_f32(sa4, p4, sf4, y4)
          y = real(y4, c_double)
        else
          status = teos10_t_freezing_air(sa, p, sf, y)
        end if
      case ('ct_freezing_air')
        if (single) then
          status = teos10_ct_freezing_air_f32(sa4, p4, sf4, y4)
          y = real(y4, c_double)
        else
          status = teos10_ct_freezing_air(sa, p, sf, y)
        end if
      case default
        bad = bad + 1
        cycle
      end select
      if (trim(f(5)) /= '-') then
        ! invalid input: the status is the error of this language
        if (status == TEOS10_OK .or. teos10_error_kind(status) /= TEOS10_INVALID_INPUT) bad = bad + 1
      else
        read(f(6), *) o
        read(f(7), *) scale
        read(f(8), *) k
        if (single) then
          tol = k * real(epsilon(1.0_c_float), c_double) * scale
        else
          tol = k * epsilon(1.0_c_double) * scale
        end if
        if (status /= TEOS10_OK .or. abs(y - o) > tol) then
          bad = bad + 1
          print '(2a,3(1x,es12.4),a,es12.4)', 'differs: ', trim(f(1)), sa, p, sf, ' diff ', y - o
        end if
      end if
    end do
    close(unit)
  end subroutine
end program freezing_air

! Given a column with one bad row, when the bulk call runs, then the good rows equal the plain
! call and the bad row has NaN and its status code. A constant column is used for every row.
program bulk
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  use ricemath_teos10_bulk
  implicit none
  real(c_double) :: inputs(3, 3), out(3), plain
  integer(c_int32_t) :: status(3)
  integer :: code, i
  ! Given known and unknown names, when queried, then count is one or minus one.
  if (teos10_bulk_output_count('rho') /= 1) error stop 11
  if (teos10_bulk_output_count('no_such') /= -1) error stop 12
  inputs(:, 1) = [35.0_c_double, -1.0_c_double, 34.0_c_double]
  inputs(:, 2) = [10.0_c_double, 8.0_c_double, 5.0_c_double]
  inputs(:, 3) = [0.0_c_double, 500.0_c_double, 1000.0_c_double]
  code = teos10_bulk('rho', inputs, out, status)
  if (code /= 0) error stop 1
  do i = 1, 3, 2
    if (teos10_rho(inputs(i, 1), inputs(i, 2), inputs(i, 3), plain) /= TEOS10_OK) error stop 2
    if (transfer(out(i), 0_c_int64_t) /= transfer(plain, 0_c_int64_t)) error stop 3
    if (status(i) /= 0) error stop 4
  end do
  if (status(2) == 0) error stop 5
  if (out(2) == out(2)) error stop 6
  ! constant temperature and pressure: only the first value of those columns is used
  code = teos10_bulk('rho', inputs, out, status, [.false., .true., .true.])
  if (code /= 0) error stop 7
  if (teos10_rho(inputs(3, 1), inputs(1, 2), inputs(1, 3), plain) /= TEOS10_OK) error stop 8
  if (transfer(out(3), 0_c_int64_t) /= transfer(plain, 0_c_int64_t)) error stop 9
  if (teos10_bulk('no_such_function', inputs, out, status) /= TEOS10_BULK_UNKNOWN_FUNCTION) error stop 10
  print '(a)', 'bulk: ok'
end program bulk

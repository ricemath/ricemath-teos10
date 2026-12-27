! Given a column with one bad row, when the bulk call gets the optional statistics argument, then
! the fields equal the statistics of the results; the call without it is unchanged; the merge of
! two parts equals the statistics of the whole run.
program bulk_stats
  use, intrinsic :: iso_c_binding
  use ricemath_teos10_bulk
  implicit none
  integer, parameter :: n = 6
  real(c_double) :: inputs(n, 3), out(n), plain(n), good(5), mean, tol
  integer(c_int32_t) :: status(n), ids(n)
  type(teos10_bulk_stats) :: whole, a, b
  integer :: code, i
  inputs(:, 1) = [35.0_c_double, 36.0_c_double, -1.0_c_double, 34.0_c_double, 35.5_c_double, 33.0_c_double]
  inputs(:, 2) = [10.0_c_double, 8.0_c_double, 8.0_c_double, 5.0_c_double, 3.0_c_double, 1.0_c_double]
  inputs(:, 3) = [0.0_c_double, 500.0_c_double, 500.0_c_double, 1000.0_c_double, 10.0_c_double, 20.0_c_double]
  ids = [0, 1, 0, 1, 0, 1]
  code = teos10_bulk('rho', inputs, plain, status)
  if (code /= 0) error stop 1
  good = [plain(1), plain(2), plain(4), plain(5), plain(6)]
  mean = sum(good) / 5.0_c_double
  tol = 1.0e-12_c_double * abs(mean)

  call teos10_bulk_stats_init(whole, limits=[1027.0_c_double], hist_low=1020.0_c_double, &
                              hist_high=1030.0_c_double, bins=5, group_ids=ids, n_groups=2)
  code = teos10_bulk('rho', inputs, out, status, stats=whole)
  if (code /= 0) error stop 2
  ! the stored column is the call of before
  do i = 1, n
    if (transfer(out(i), 0_c_int64_t) /= transfer(plain(i), 0_c_int64_t)) error stop 3
  end do
  if (whole%summary%count /= 5 .or. whole%summary%failed /= 1) error stop 4
  if (abs(whole%summary%mean - mean) > tol) error stop 5
  if (whole%summary%min_value /= minval(good) .or. whole%summary%max_value /= maxval(good)) error stop 6
  if (whole%summary%min_row /= minloc(plain, 1, mask=status == 0) - 1) error stop 7
  if (whole%summary%max_row /= maxloc(plain, 1, mask=status == 0) - 1) error stop 8
  if (whole%below(1) + whole%at_or_above(1) /= 5) error stop 9
  if (sum(whole%hist_counts) + whole%hist_below + whole%hist_above /= 5) error stop 10
  if (whole%groups(1)%count + whole%groups(2)%count /= 5 .or. whole%groups(1)%failed /= 1) error stop 11
  if (whole%first_row /= n) error stop 12

  ! two parts, then the merge
  call teos10_bulk_stats_init(a, limits=[1027.0_c_double], hist_low=1020.0_c_double, &
                              hist_high=1030.0_c_double, bins=5, group_ids=ids, n_groups=2)
  call teos10_bulk_stats_init(b, limits=[1027.0_c_double], hist_low=1020.0_c_double, &
                              hist_high=1030.0_c_double, bins=5, group_ids=ids, n_groups=2)
  code = teos10_bulk('rho', inputs(1:3, :), out(1:3), status(1:3), stats=a)
  if (code /= 0) error stop 13
  b%first_row = 3
  code = teos10_bulk('rho', inputs(4:6, :), out(4:6), status(4:6), stats=b)
  if (code /= 0) error stop 14
  if (teos10_bulk_stats_merge(a, b) /= 0) error stop 15
  if (a%summary%count /= whole%summary%count .or. a%summary%failed /= whole%summary%failed) error stop 16
  if (abs(a%summary%mean - whole%summary%mean) > tol) error stop 17
  if (abs(a%summary%m2 - whole%summary%m2) > 1.0e-9_c_double * abs(whole%summary%m2)) error stop 18
  if (a%summary%min_row /= whole%summary%min_row .or. a%summary%max_row /= whole%summary%max_row) error stop 19
  if (any(a%below /= whole%below) .or. any(a%hist_counts /= whole%hist_counts)) error stop 20
  if (a%groups(2)%count /= whole%groups(2)%count) error stop 21

  ! other limits do not merge; a bad group number is refused
  call teos10_bulk_stats_init(b, limits=[1.0_c_double])
  if (teos10_bulk_stats_merge(a, b) /= TEOS10_BULK_STATS_MISMATCH) error stop 22
  ids(2) = 7
  call teos10_bulk_stats_init(b, group_ids=ids, n_groups=2)
  if (teos10_bulk('rho', inputs, out, status, stats=b) /= TEOS10_BULK_STATS_BAD) error stop 23
  print '(a)', 'bulk_stats: ok'
end program bulk_stats

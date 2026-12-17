! A call the C library rejects returns a status; the program goes on.
program errors
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  implicit none
  real(c_double) :: out, nan, sa(3), ct(3), p(3), n2(2), pm(2)
  integer :: status
  nan = transfer(int(z'7FF8000000000000', c_int64_t), nan)
  out = 42.0_c_double
  status = teos10_rho(nan, 10.0_c_double, 100.0_c_double, out)
  if (status == TEOS10_OK) error stop 1
  if (teos10_error_kind(status) /= TEOS10_INVALID_INPUT) error stop 2
  if (out /= 42.0_c_double) error stop 3
  if (teos10_error_kind_name(TEOS10_INVALID_INPUT) /= 'invalid_input') error stop 4
  status = teos10_rho(35.0_c_double, 10.0_c_double, 100.0_c_double, out)
  if (status /= TEOS10_OK) error stop 5
  if (out < 1000.0_c_double .or. out > 1100.0_c_double) error stop 6
  if (len(teos10_version()) == 0) error stop 7
  sa = [34.0_c_double, 35.0_c_double, 35.5_c_double]
  ct = [20.0_c_double, 10.0_c_double, 5.0_c_double]
  p = [0.0_c_double, 100.0_c_double, 200.0_c_double]
  status = teos10_n_squared_profile(sa, ct, p, 9.81_c_double, n2, pm)
  if (status /= TEOS10_OK) error stop 8
  if (n2(1) <= 0.0_c_double) error stop 9
  ! n2 too short for the profile: the wrapper refuses before the C call
  status = teos10_n_squared_profile(sa, ct, p, 9.81_c_double, n2(1:1), pm)
  if (status == TEOS10_OK) error stop 10
  sa(2) = nan
  status = teos10_n_squared_profile(sa, ct, p, 9.81_c_double, n2, pm)
  if (status == TEOS10_OK) error stop 11
  print '(a)', 'errors: ok'
end program errors

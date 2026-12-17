program demo
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  implicit none
  real(c_double) :: density
  integer :: status
  status = teos10_rho(35.0_c_double, 10.0_c_double, 100.0_c_double, density)
  if (status /= TEOS10_OK) then
    print '(2a)', 'error: ', teos10_error_kind_name(status)
    stop 1
  end if
  print '(a,f10.4)', 'rho = ', density
end program demo

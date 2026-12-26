# Fortran module

The Fortran module `ricemath_teos10` gives you the TEOS-10 functions as Fortran procedures. It calls the C library, so build the C library first (`cargo build --release`), then build the module with `fpm`.

## Plain call

Each function returns a status. The result comes back in the last argument. Check the status before you use the result.

```fortran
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
```

To run the checked example, use `fpm run --example demo` in the `fortran` folder.

## Values with an uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Each function has a second form with the same name. It takes `measured` values: a value and a standard deviation. The module picks the form from the type of the arguments.

```fortran
type(measured) :: sa, ct, p, rho
integer :: status
real(c_double) :: grad(3)
sa = measured(35.0_c_double, 0.02_c_double)
ct = measured(10.0_c_double, 0.01_c_double)
p  = measured(100.0_c_double)          ! std_dev 0: an exact value

status = teos10_rho(35.0_c_double, 10.0_c_double, 100.0_c_double, density)  ! plain
status = teos10_rho(sa, ct, p, rho, grad=grad)                              ! uncertain
```

The `value` of `rho` has the same bits as `density`. `rho%std_dev` is the square root of the sum over i and j of g(i) g(j) u(i) u(j) r(i,j). Here g is the gradient, u the standard deviations and r the correlation matrix. Give the matrix as the optional argument `corr`. When you give none, r is the identity matrix. When all inputs are exact, `std_dev` is 0. A negative, infinite or NaN `std_dev` gives an error that names `std_dev`. A nominal value outside the range gives the same error as the plain call.

### How to read the note

Each `measured` result has a `note` component. `note = 0` means nothing to report. Call `teos10_note_text(rho)` to get the text, `teos10_note_kind(rho%note)` for the kind and `teos10_note_input(rho%note)` for the number of the input that the note names.

- `TEOS10_NOTE_NEAR_LIMIT`: the nominal value plus or minus 2 `std_dev` leaves the range. You get the full result and the success status. The text names the input.
- When the nominal value is closer than 0.01 `std_dev` to a seam, `std_dev` is larger (u + s) and the gradient is scaled, with the near-limit note.
- `TEOS10_NOTE_UNAVAILABLE`: that output has no usable uncertainty. Its value and `std_dev` are NaN, and the text gives the reason. The other outputs are normal. When no output is left, the call gives an error.

Plain calls do not change: same arguments, same errors, same result bits.

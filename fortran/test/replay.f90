! Replay the native fixture results of the repository through the Fortran module.
! Files come from RICEMATH_TEOS10_RESULTS and RICEMATH_TEOS10_ICE_RESULTS (made by the
! fixture_results example of ricemath-teos10-wasm). Result bits and codes must match.
program replay
  use, intrinsic :: iso_c_binding
  use replay_dispatch
  implicit none
  integer :: total, bad
  total = 0
  bad = 0
  call replay_file('RICEMATH_TEOS10_RESULTS', total, bad)
  call replay_file('RICEMATH_TEOS10_ICE_RESULTS', total, bad)
  print '(a,i0,a,i0,a)', 'replayed ', total, ' rows, ', bad, ' differences'
  if (total < 1000 .or. bad /= 0) error stop 1
contains
  subroutine replay_file(varname, total, bad)
    character(len=*), intent(in) :: varname
    integer, intent(inout) :: total, bad
    character(len=1024) :: path
    character(len=4096) :: line
    integer :: unit, ios, nlen
    call get_environment_variable(varname, path, nlen)
    if (nlen <= 0) then
      print '(2a)', 'missing environment variable ', varname
      error stop 2
    end if
    open(newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 3
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:2) /= 'R' // char(9)) cycle
      call check_row(line, total, bad)
    end do
    close(unit)
  end subroutine

  subroutine get_field(line, k, text)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=*), intent(out) :: text
    integer :: pos, count, start, n
    text = ''
    count = 1
    start = 1
    n = len_trim(line)
    do pos = 1, n + 1
      if (pos == n + 1) then
        if (count == k .and. pos > start) text = line(start:pos - 1)
        return
      end if
      if (line(pos:pos) == char(9)) then
        if (count == k) then
          if (pos > start) text = line(start:pos - 1)
          return
        end if
        count = count + 1
        start = pos + 1
      end if
    end do
  end subroutine

  subroutine check_row(line, total, bad)
    character(len=*), intent(in) :: line
    integer, intent(inout) :: total, bad
    real(c_double) :: args(8), res(3), want(3)
    integer :: nargs, nres, nwant, status, code, i, ios
    character(len=4096) :: list
    character(len=64) :: precision, name, codetext
    call get_field(line, 2, precision)
    call get_field(line, 3, name)
    call get_field(line, 5, list)
    nargs = 0
    call decode_list(list, args, nargs)
    call get_field(line, 6, codetext)
    read(codetext, *, iostat=ios) code
    total = total + 1
    if (trim(precision) == 'f32') then
      status = call_f32(trim(name), args(1:nargs), res, nres)
    else
      status = call_f64(trim(name), args(1:nargs), res, nres)
    end if
    if (status /= code) then
      bad = bad + 1
      if (bad <= 10) print '(5a,2(a,i0))', trim(precision), ' ', trim(name), ' ', '', ' want ', code, ' got ', status
      return
    end if
    if (code /= 0) return
    call get_field(line, 7, list)
    nwant = 0
    call decode_list(list, want, nwant)
    if (nwant /= nres) then
      bad = bad + 1
      return
    end if
    do i = 1, nres
      if (transfer(res(i), 0_c_int64_t) /= transfer(want(i), 0_c_int64_t)) then
        bad = bad + 1
        if (bad <= 10) print '(4a)', 'bits differ: ', trim(precision), ' ', trim(name)
        return
      end if
    end do
  end subroutine

  subroutine decode_list(list, values, n)
    character(len=*), intent(in) :: list
    real(c_double), intent(out) :: values(:)
    integer, intent(out) :: n
    integer :: pos, start, len_l
    n = 0
    len_l = len_trim(list)
    if (len_l == 0) return
    if (list(1:1) == '-') return
    start = 1
    do pos = 1, len_l + 1
      if (pos == len_l + 1) then
        n = n + 1
        values(n) = from_bits(list(start:pos - 1))
      else if (list(pos:pos) == ',') then
        n = n + 1
        values(n) = from_bits(list(start:pos - 1))
        start = pos + 1
      end if
    end do
  end subroutine

  function from_bits(hex) result(x)
    character(len=*), intent(in) :: hex
    real(c_double) :: x
    integer(c_int64_t) :: bits
    integer :: i, d
    bits = 0_c_int64_t
    do i = 1, len(hex)
      d = index('0123456789abcdef', hex(i:i)) - 1
      bits = ior(ishft(bits, 4), int(d, c_int64_t))
    end do
    x = transfer(bits, x)
  end function
end program replay

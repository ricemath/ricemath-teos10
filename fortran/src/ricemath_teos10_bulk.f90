! Bulk call: one call into the C library for a whole column of data.
! Copyright (c) 2026 Kevin J. Rice
module ricemath_teos10_bulk
  use, intrinsic :: iso_c_binding
  implicit none
  private
  integer, parameter, public :: TEOS10_BULK_UNKNOWN_FUNCTION = 7
  integer, parameter, public :: TEOS10_BULK_INPUT_COUNT = 8
  public :: teos10_bulk
  interface
    function c_bulk_function_id(name) bind(c, name='rm_teos10_bulk_function_id') result(id)
      import :: c_char, c_int64_t
      character(kind=c_char), intent(in) :: name(*)
      integer(c_int64_t) :: id
    end function c_bulk_function_id
    function c_bulk_input_count(f) bind(c, name='rm_teos10_bulk_input_count') result(n)
      import :: c_int32_t
      integer(c_int32_t), value :: f
      integer(c_int32_t) :: n
    end function c_bulk_input_count
    function c_bulk_call(f, rows, inputs, n_in, outputs, n_out, status) &
        bind(c, name='rm_teos10_bulk_call') result(code)
      import :: c_int32_t, c_size_t, c_ptr
      integer(c_int32_t), value :: f
      integer(c_size_t), value :: rows, n_in, n_out
      type(c_ptr), intent(in) :: inputs(*), outputs(*)
      type(c_ptr), value :: status
      integer(c_int32_t) :: code
    end function c_bulk_call
  end interface
contains
  ! Runs the function `name` for size(status) rows with one C call. inputs(row, column) has one
  ! column for each input of the function. A column marked in `constant` uses only its first
  ! value for every row. A bad row has NaN in out and its code in status (0 for a good row).
  ! The result is 0, or the code of an error of the call (then nothing is written).
  function teos10_bulk(name, inputs, out, status, constant) result(code)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: inputs(:, :)
    real(c_double), target, intent(out) :: out(:)
    integer(c_int32_t), target, intent(out) :: status(:)
    logical, intent(in), optional :: constant(:)
    integer :: code
    real(c_double), target, allocatable :: wide(:, :)
    type(c_ptr) :: in_ptr(8), out_ptr(1)
    integer(c_int64_t) :: id
    integer :: k, n_in, rows
    id = c_bulk_function_id(trim(name)//c_null_char)
    if (id < 0) then
      code = TEOS10_BULK_UNKNOWN_FUNCTION
      return
    end if
    n_in = int(c_bulk_input_count(int(id, c_int32_t)))
    rows = size(status)
    if (n_in /= size(inputs, 2) .or. n_in > 8 .or. size(out) /= rows) then
      code = TEOS10_BULK_INPUT_COUNT
      return
    end if
    if (rows == 0) then
      code = 0
      return
    end if
    allocate (wide(rows, n_in))
    do k = 1, n_in
      if (present(constant)) then
        if (size(constant) >= k) then
          if (constant(k)) then
            wide(:, k) = inputs(1, k)
            cycle
          end if
        end if
      end if
      if (size(inputs, 1) < rows) then
        code = TEOS10_BULK_INPUT_COUNT
        return
      end if
      wide(:, k) = inputs(1:rows, k)
    end do
    do k = 1, n_in
      in_ptr(k) = c_loc(wide(1, k))
    end do
    out_ptr(1) = c_loc(out(1))
    code = int(c_bulk_call(int(id, c_int32_t), int(rows, c_size_t), in_ptr, int(n_in, c_size_t), &
                           out_ptr, 1_c_size_t, c_loc(status(1))))
  end function teos10_bulk
end module ricemath_teos10_bulk

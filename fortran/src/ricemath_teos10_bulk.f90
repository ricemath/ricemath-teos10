! Bulk call: one call into the C library for a whole column of data.
! Copyright (c) 2026 Kevin J. Rice
module ricemath_teos10_bulk
  use, intrinsic :: iso_c_binding
  implicit none
  private
  integer, parameter, public :: TEOS10_BULK_UNKNOWN_FUNCTION = 7
  integer, parameter, public :: TEOS10_BULK_INPUT_COUNT = 8
  integer, parameter, public :: TEOS10_BULK_STATS_MISMATCH = 11
  integer, parameter, public :: TEOS10_BULK_STATS_BAD = 12
  public :: teos10_bulk_output_count
  public :: teos10_bulk, teos10_bulk_stats_init, teos10_bulk_stats_merge, teos10_summary_merge
  ! The summary of the results of a bulk call. All zero is an empty summary. min_* and max_* are
  ! valid when count > 0. A failed row (status /= 0, or a result that is not finite) is counted
  ! in failed and left out of the rest. The Rust core calculates the values.
  type, public :: teos10_summary
    integer(c_int64_t) :: count = 0, failed = 0
    real(c_double) :: mean = 0, m2 = 0
    integer(c_int64_t) :: min_row = 0, max_row = 0
    real(c_double) :: min_value = 0, max_value = 0
  end type teos10_summary
  ! The statistics of a bulk call. Make it with teos10_bulk_stats_init. Row numbers count from 0
  ! as in the other languages; first_row is the row number of the first row of the next call.
  type, public :: teos10_bulk_stats
    integer(c_int64_t) :: first_row = 0
    type(teos10_summary) :: summary
    real(c_double), allocatable :: limits(:)
    integer(c_int64_t), allocatable :: below(:), at_or_above(:)
    real(c_double) :: hist_low = 0, hist_high = 0
    integer(c_int64_t), allocatable :: hist_counts(:)
    integer(c_int64_t) :: hist_below = 0, hist_above = 0
    integer(c_int32_t), allocatable :: group_ids(:)
    type(teos10_summary), allocatable :: groups(:)
  end type teos10_bulk_stats
  type, bind(c) :: c_summary
    integer(c_int64_t) :: count, failed
    real(c_double) :: mean, m2
    integer(c_int64_t) :: min_row
    real(c_double) :: min_value
    integer(c_int64_t) :: max_row
    real(c_double) :: max_value
  end type c_summary
  type, bind(c) :: c_limit
    real(c_double) :: limit
    integer(c_int64_t) :: below, at_or_above
  end type c_limit
  type, bind(c) :: c_bulk_stats
    integer(c_size_t) :: size
    integer(c_int64_t) :: first_row
    type(c_summary) :: summary
    type(c_ptr) :: limits
    integer(c_size_t) :: n_limits
    real(c_double) :: hist_low, hist_high
    type(c_ptr) :: hist_counts
    integer(c_size_t) :: hist_bins
    integer(c_int64_t) :: hist_below, hist_above
    type(c_ptr) :: group_ids
    integer(c_size_t) :: n_group_ids
    type(c_ptr) :: groups
    integer(c_size_t) :: n_groups
  end type c_bulk_stats
  interface
    function c_bulk_function_id(name) bind(c, name='rm_teos10_bulk_function_id') result(id)
      import :: c_char, c_int64_t
      character(kind=c_char), intent(in) :: name(*)
      integer(c_int64_t) :: id
    end function c_bulk_function_id
    function c_bulk_output_count(f) bind(c, name='rm_teos10_bulk_output_count') result(n)
      import :: c_int32_t
      integer(c_int32_t), value :: f
      integer(c_int32_t) :: n
    end function c_bulk_output_count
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
    function c_bulk_stats_size() bind(c, name='rm_teos10_bulk_stats_size') result(n)
      import :: c_size_t
      integer(c_size_t) :: n
    end function c_bulk_stats_size
    function c_bulk_call_stats(f, rows, inputs, n_in, outputs, n_out, status, stats) &
        bind(c, name='rm_teos10_bulk_call_stats') result(code)
      import :: c_int32_t, c_size_t, c_ptr, c_bulk_stats
      integer(c_int32_t), value :: f
      integer(c_size_t), value :: rows, n_in, n_out
      type(c_ptr), intent(in) :: inputs(*), outputs(*)
      type(c_ptr), value :: status
      type(c_bulk_stats), intent(inout) :: stats
      integer(c_int32_t) :: code
    end function c_bulk_call_stats
    function c_stats_merge(dst, other) bind(c, name='rm_teos10_bulk_stats_merge') result(code)
      import :: c_int32_t, c_bulk_stats
      type(c_bulk_stats), intent(inout) :: dst
      type(c_bulk_stats), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_stats_merge
    function c_summary_merge(dst, other) bind(c, name='rm_teos10_bulk_summary_merge') result(code)
      import :: c_int32_t, c_summary
      type(c_summary), intent(inout) :: dst
      type(c_summary), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_summary_merge
  end interface
contains
  ! Returns the number of result columns, or -1 for an unknown bulk name.
  function teos10_bulk_output_count(name) result(n)
    character(len=*), intent(in) :: name
    integer :: n
    integer(c_int64_t) :: id
    id = c_bulk_function_id(trim(name)//c_null_char)
    n = -1
    if (id >= 0) n = int(c_bulk_output_count(int(id, c_int32_t)))
  end function teos10_bulk_output_count

  ! Runs the function `name` for size(status) rows with one C call. inputs(row, column) has one
  ! column for each input of the function. A column marked in `constant` uses only its first
  ! value for every row. A bad row has NaN in out and its code in status (0 for a good row).
  ! The result is 0, or the code of an error of the call (then nothing is written).
  ! With `stats` (made by teos10_bulk_stats_init) the library also calculates the statistics of
  ! the results and adds them to `stats`; a call without it is the call of before.
  function teos10_bulk(name, inputs, out, status, constant, stats) result(code)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: inputs(:, :)
    real(c_double), target, intent(out) :: out(:)
    integer(c_int32_t), target, intent(out) :: status(:)
    logical, intent(in), optional :: constant(:)
    type(teos10_bulk_stats), target, intent(inout), optional :: stats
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
    if (present(stats)) then
      code = call_with_stats(int(id, c_int32_t), rows, in_ptr, n_in, out_ptr, status, stats)
      return
    end if
    code = int(c_bulk_call(int(id, c_int32_t), int(rows, c_size_t), in_ptr, int(n_in, c_size_t), &
                           out_ptr, 1_c_size_t, c_loc(status(1))))
  end function teos10_bulk

  ! Makes statistics with the given limits (counts below and at or above each), a histogram of
  ! `bins` equal bins from hist_low (included) to hist_high (excluded), and `n_groups` groups
  ! with the group number (0 to n_groups - 1) of each row of the whole file in group_ids.
  subroutine teos10_bulk_stats_init(stats, limits, hist_low, hist_high, bins, group_ids, n_groups)
    type(teos10_bulk_stats), intent(out) :: stats
    real(c_double), intent(in), optional :: limits(:), hist_low, hist_high
    integer, intent(in), optional :: bins, n_groups
    integer(c_int32_t), intent(in), optional :: group_ids(:)
    if (present(limits)) then
      stats%limits = limits
      allocate (stats%below(size(limits)), stats%at_or_above(size(limits)))
      stats%below = 0
      stats%at_or_above = 0
    end if
    if (present(bins) .and. present(hist_low) .and. present(hist_high)) then
      stats%hist_low = hist_low
      stats%hist_high = hist_high
      allocate (stats%hist_counts(bins))
      stats%hist_counts = 0
    end if
    if (present(group_ids) .and. present(n_groups)) then
      stats%group_ids = group_ids
      allocate (stats%groups(n_groups))
    end if
  end subroutine teos10_bulk_stats_init

  ! Adds the statistics `other` to `dst`: the statistics of two parts of a split run. Both need
  ! the same limits, histogram edges and number of groups. The result is 0, or
  ! TEOS10_BULK_STATS_MISMATCH (nothing changes), or TEOS10_BULK_STATS_BAD.
  function teos10_bulk_stats_merge(dst, other) result(code)
    type(teos10_bulk_stats), target, intent(inout) :: dst
    type(teos10_bulk_stats), intent(in) :: other
    integer :: code
    type(teos10_bulk_stats), target :: o
    type(c_bulk_stats) :: cd, co
    type(c_limit), allocatable, target :: ld(:), lo(:)
    type(c_summary), allocatable, target :: gd(:), go(:)
    o = other
    if (.not. consistent(dst) .or. .not. consistent(o)) then
      code = TEOS10_BULK_STATS_BAD
      return
    end if
    call pack(dst, cd, ld, gd)
    call pack(o, co, lo, go)
    code = int(c_stats_merge(cd, co))
    if (code == 0) call unpack(cd, ld, gd, dst)
  end function teos10_bulk_stats_merge

  ! Adds the summary `other` to the summary `dst`.
  function teos10_summary_merge(dst, other) result(code)
    type(teos10_summary), intent(inout) :: dst
    type(teos10_summary), intent(in) :: other
    integer :: code
    type(c_summary) :: a, b
    a = to_c(dst)
    b = to_c(other)
    code = int(c_summary_merge(a, b))
    if (code == 0) dst = from_c(a)
  end function teos10_summary_merge

  function call_with_stats(f, rows, in_ptr, n_in, out_ptr, status, stats) result(code)
    integer(c_int32_t), intent(in) :: f
    integer, intent(in) :: rows, n_in
    type(c_ptr), intent(in) :: in_ptr(*), out_ptr(*)
    integer(c_int32_t), target, intent(inout) :: status(:)
    type(teos10_bulk_stats), target, intent(inout) :: stats
    integer :: code
    type(c_bulk_stats) :: cs
    type(c_limit), allocatable, target :: lim(:)
    type(c_summary), allocatable, target :: grp(:)
    if (.not. consistent(stats)) then
      code = TEOS10_BULK_STATS_BAD
      return
    end if
    call pack(stats, cs, lim, grp)
    code = int(c_bulk_call_stats(f, int(rows, c_size_t), in_ptr, int(n_in, c_size_t), out_ptr, &
                                 1_c_size_t, c_loc(status(1)), cs))
    if (code == 0) call unpack(cs, lim, grp, stats)
  end function call_with_stats

  ! True when the arrays of the statistics have the sizes that go together.
  logical function consistent(s)
    type(teos10_bulk_stats), intent(in) :: s
    consistent = .true.
    if (allocated(s%limits)) then
      consistent = allocated(s%below) .and. allocated(s%at_or_above)
      if (consistent) consistent = size(s%below) == size(s%limits) .and. size(s%at_or_above) == size(s%limits)
    end if
    if (allocated(s%group_ids)) consistent = consistent .and. allocated(s%groups)
  end function consistent

  function to_c(s) result(c)
    type(teos10_summary), intent(in) :: s
    type(c_summary) :: c
    c = c_summary(s%count, s%failed, s%mean, s%m2, s%min_row, s%min_value, s%max_row, s%max_value)
  end function to_c

  function from_c(c) result(s)
    type(c_summary), intent(in) :: c
    type(teos10_summary) :: s
    s = teos10_summary(c%count, c%failed, c%mean, c%m2, c%min_row, c%max_row, c%min_value, c%max_value)
  end function from_c

  ! Fills the C structure and its two arrays from the statistics (the other arrays are used in place).
  subroutine pack(s, cs, lim, grp)
    type(teos10_bulk_stats), target, intent(inout) :: s
    type(c_bulk_stats), intent(out) :: cs
    type(c_limit), allocatable, target, intent(out) :: lim(:)
    type(c_summary), allocatable, target, intent(out) :: grp(:)
    integer :: k
    cs%size = c_bulk_stats_size()
    cs%first_row = s%first_row
    cs%summary = to_c(s%summary)
    cs%limits = c_null_ptr
    cs%n_limits = 0
    cs%hist_low = s%hist_low
    cs%hist_high = s%hist_high
    cs%hist_counts = c_null_ptr
    cs%hist_bins = 0
    cs%hist_below = s%hist_below
    cs%hist_above = s%hist_above
    cs%group_ids = c_null_ptr
    cs%n_group_ids = 0
    cs%groups = c_null_ptr
    cs%n_groups = 0
    if (allocated(s%limits)) then
      allocate (lim(size(s%limits)))
      do k = 1, size(lim)
        lim(k) = c_limit(s%limits(k), s%below(k), s%at_or_above(k))
      end do
      if (size(lim) > 0) cs%limits = c_loc(lim(1))
      cs%n_limits = int(size(lim), c_size_t)
    end if
    if (allocated(s%hist_counts)) then
      if (size(s%hist_counts) > 0) cs%hist_counts = c_loc(s%hist_counts(1))
      cs%hist_bins = int(size(s%hist_counts), c_size_t)
    end if
    if (allocated(s%group_ids)) then
      allocate (grp(size(s%groups)))
      do k = 1, size(grp)
        grp(k) = to_c(s%groups(k))
      end do
      if (size(s%group_ids) > 0) cs%group_ids = c_loc(s%group_ids(1))
      cs%n_group_ids = int(size(s%group_ids), c_size_t)
      if (size(grp) > 0) cs%groups = c_loc(grp(1))
      cs%n_groups = int(size(grp), c_size_t)
    end if
  end subroutine pack

  subroutine unpack(cs, lim, grp, s)
    type(c_bulk_stats), intent(in) :: cs
    type(c_limit), allocatable, intent(in) :: lim(:)
    type(c_summary), allocatable, intent(in) :: grp(:)
    type(teos10_bulk_stats), intent(inout) :: s
    integer :: k
    s%first_row = cs%first_row
    s%summary = from_c(cs%summary)
    s%hist_below = cs%hist_below
    s%hist_above = cs%hist_above
    if (allocated(lim)) then
      do k = 1, size(lim)
        s%below(k) = lim(k)%below
        s%at_or_above(k) = lim(k)%at_or_above
      end do
    end if
    if (allocated(grp)) then
      do k = 1, size(grp)
        s%groups(k) = from_c(grp(k))
      end do
    end if
  end subroutine unpack
end module ricemath_teos10_bulk

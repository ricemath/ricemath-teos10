! Fortran generic calls with measured arguments against tests/data/uncertain_reference.tsv.
! The table path comes from RICEMATH_TEOS10_UNCERTAIN_REFERENCE. Each check runs in well
! under a second.
program uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  implicit none
  real(c_double), parameter :: u = 1.0e-6_c_double
  integer :: rows
  rows = 0
  call reference_rows(rows)
  if (rows /= 14 * 5 + 15 * 5 + 6 * 5 + 10 + 5 * 0 + 0) then
    print '(a,i0)', 'unexpected row count ', rows
    error stop 1
  end if
  call correlation_and_exact()
  call near_limit_note()
  call std_dev_errors()
  print '(a,i0,a)', 'uncertain: ok, ', rows, ' reference rows'
contains
  function m(v) result(r)
    real(c_double), intent(in) :: v
    type(measured) :: r
    r = measured(v, u)
  end function

  function same_bits(a, b) result(ok)
    real(c_double), intent(in) :: a, b
    logical :: ok
    ok = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function

  subroutine reference_rows(count)
    integer, intent(inout) :: count
    character(len=4096) :: line, path
    character(len=64) :: name
    integer :: unit, ios, nlen, tab, line_no
    real(c_double) :: x(7), g(3), pv, scale, var
    type(measured) :: o
    integer :: st, sp, ng, i
    call get_environment_variable('RICEMATH_TEOS10_UNCERTAIN_REFERENCE', path, nlen)
    if (nlen <= 0) error stop 2
    open(newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 3
    line_no = 0
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      line_no = line_no + 1
      if (line_no <= 2) cycle
      tab = index(line, char(9))
      name = line(1:tab - 1)
      line = line(tab + 1:)
      do i = 1, len(line)
        if (line(i:i) == char(9)) line(i:i) = ' '
      end do
      read(line, *) x
      g = 0.0_c_double
      select case (trim(name))
    case ('rho_ice')
      st = teos10_rho_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_rho_ice(x(1), x(2), pv)
      ng = 2
    case ('specvol_ice')
      st = teos10_specvol_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_specvol_ice(x(1), x(2), pv)
      ng = 2
    case ('entropy_ice')
      st = teos10_entropy_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_entropy_ice(x(1), x(2), pv)
      ng = 2
    case ('enthalpy_ice')
      st = teos10_enthalpy_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_enthalpy_ice(x(1), x(2), pv)
      ng = 2
    case ('internal_energy_ice')
      st = teos10_internal_energy_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_internal_energy_ice(x(1), x(2), pv)
      ng = 2
    case ('cp_ice')
      st = teos10_cp_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_cp_ice(x(1), x(2), pv)
      ng = 2
    case ('alpha_wrt_t_ice')
      st = teos10_alpha_wrt_t_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_alpha_wrt_t_ice(x(1), x(2), pv)
      ng = 2
    case ('kappa_t_ice')
      st = teos10_kappa_t_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_kappa_t_ice(x(1), x(2), pv)
      ng = 2
    case ('pt0_from_t_ice')
      st = teos10_pt0_from_t_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_pt0_from_t_ice(x(1), x(2), pv)
      ng = 2
    case ('kappa_ice')
      st = teos10_kappa_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_kappa_ice(x(1), x(2), pv)
      ng = 2
    case ('sound_speed_ice')
      st = teos10_sound_speed_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_sound_speed_ice(x(1), x(2), pv)
      ng = 2
    case ('adiabatic_lapse_rate_ice')
      st = teos10_adiabatic_lapse_rate_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_adiabatic_lapse_rate_ice(x(1), x(2), pv)
      ng = 2
    case ('pressure_coefficient_ice')
      st = teos10_pressure_coefficient_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_pressure_coefficient_ice(x(1), x(2), pv)
      ng = 2
    case ('helmholtz_energy_ice')
      st = teos10_helmholtz_energy_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_helmholtz_energy_ice(x(1), x(2), pv)
      ng = 2
    case ('chem_potential_water_ice')
      st = teos10_chem_potential_water_ice(m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_chem_potential_water_ice(x(1), x(2), pv)
      ng = 2
    case ('sw:rho_t')
      st = teos10_rho_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_rho_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:specvol_t')
      st = teos10_specvol_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_specvol_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:alpha_wrt_t')
      st = teos10_alpha_wrt_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_alpha_wrt_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:beta_const_t')
      st = teos10_beta_const_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_beta_const_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:kappa_t')
      st = teos10_kappa_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_kappa_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:kappa_const_t')
      st = teos10_kappa_const_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_kappa_const_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:sound_speed_t')
      st = teos10_sound_speed_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_sound_speed_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:entropy_t')
      st = teos10_entropy_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_entropy_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:enthalpy_t')
      st = teos10_enthalpy_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_enthalpy_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:internal_energy_t')
      st = teos10_internal_energy_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_internal_energy_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:cp_t')
      st = teos10_cp_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_cp_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:chem_potential_water_t')
      st = teos10_chem_potential_water_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_chem_potential_water_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:chem_potential_relative_t')
      st = teos10_chem_potential_relative_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_chem_potential_relative_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('sw:dilution_coefficient_t')
      st = teos10_dilution_coefficient_t(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_dilution_coefficient_t(x(1), x(2), x(3), pv)
      ng = 3
    case ('pt_from_t_ice')
      st = teos10_pt_from_t_ice(m(x(1)), m(x(2)), m(x(3)), o, grad=g)
      sp = teos10_pt_from_t_ice(x(1), x(2), x(3), pv)
      ng = 3
    case ('gibbs_ice_0_0')
      st = teos10_gibbs_ice(0, 0, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(0, 0, x(1), x(2), pv)
      ng = 2
    case ('gibbs_ice_0_1')
      st = teos10_gibbs_ice(0, 1, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(0, 1, x(1), x(2), pv)
      ng = 2
    case ('gibbs_ice_0_2')
      st = teos10_gibbs_ice(0, 2, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(0, 2, x(1), x(2), pv)
      ng = 2
    case ('gibbs_ice_1_0')
      st = teos10_gibbs_ice(1, 0, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(1, 0, x(1), x(2), pv)
      ng = 2
    case ('gibbs_ice_1_1')
      st = teos10_gibbs_ice(1, 1, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(1, 1, x(1), x(2), pv)
      ng = 2
    case ('gibbs_ice_2_0')
      st = teos10_gibbs_ice(2, 0, m(x(1)), m(x(2)), o, grad=g(1:2))
      sp = teos10_gibbs_ice(2, 0, x(1), x(2), pv)
      ng = 2
      case default
        print '(2a)', 'unknown function ', trim(name)
        error stop 4
      end select
      if (st /= 0 .or. sp /= 0) then
        print '(a,i0)', 'status for line ', line_no
        error stop 5
      end if
      if (.not. same_bits(o%value, pv)) then
        print '(a,i0)', 'value bits differ, line ', line_no
        error stop 6
      end if
      ! p = 0 rows sit within 2 std_dev of the range limit: the near_limit note, full result
      if (o%note /= 0 .and. teos10_note_kind(o%note) /= TEOS10_NOTE_NEAR_LIMIT) error stop 7
      if (abs(o%value - x(4)) > 1.0e-9_c_double * abs(x(4)) + 1.0e-12_c_double) then
        print '(a,i0)', 'value differs from the table, line ', line_no
        error stop 8
      end if
      scale = maxval(abs(x(5:4 + ng)))
      var = 0.0_c_double
      do i = 1, ng
        if (abs(g(i) - x(4 + i)) > 1.0e-9_c_double * abs(x(4 + i)) + 1.0e-11_c_double * scale) then
          print '(a,i0,a,i0)', 'gradient differs, line ', line_no, ' input ', i
          error stop 9
        end if
        var = var + (g(i) * u) ** 2
      end do
      if (o%note == 0 .and. abs(o%std_dev - sqrt(var)) > 1.0e-12_c_double * sqrt(var)) error stop 10
      count = count + 1
    end do
    close(unit)
  end subroutine

  subroutine correlation_and_exact()
    type(measured) :: o, o0
    real(c_double) :: g(2), r(2, 2), var
    integer :: st
    ! default is identity; a matrix with r = 0.5 adds 2 g1 g2 u1 u2 r
    st = teos10_rho_ice(measured(-10.0_c_double, 0.1_c_double), &
        measured(1000.0_c_double, 5.0_c_double), o, grad=g)
    if (st /= 0) error stop 20
    var = (g(1) * 0.1_c_double) ** 2 + (g(2) * 5.0_c_double) ** 2
    if (abs(o%std_dev - sqrt(var)) > 1.0e-12_c_double * sqrt(var)) error stop 21
    r = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    st = teos10_rho_ice(measured(-10.0_c_double, 0.1_c_double), &
        measured(1000.0_c_double, 5.0_c_double), o0, r)
    if (st /= 0) error stop 22
    var = var + 2.0_c_double * g(1) * g(2) * 0.1_c_double * 5.0_c_double * 0.5_c_double
    if (abs(o0%std_dev - sqrt(var)) > 1.0e-12_c_double * sqrt(var)) error stop 23
    ! exact inputs: std_dev 0, same value bits
    st = teos10_rho_ice(measured(-10.0_c_double), measured(1000.0_c_double), o)
    if (st /= 0) error stop 24
    if (o%std_dev /= 0.0_c_double .or. o%note /= 0) error stop 25
  end subroutine

  subroutine near_limit_note()
    type(measured) :: o
    real(c_double) :: plain
    integer :: st
    ! sa = 0.01 with std_dev 0.01: nominal - 2 std_dev leaves the range
    st = teos10_rho_t(measured(0.01_c_double, 0.01_c_double), measured(10.0_c_double, 0.01_c_double), &
        measured(0.0_c_double, 1.0_c_double), o)
    if (st /= TEOS10_OK) error stop 30
    st = teos10_rho_t(0.01_c_double, 10.0_c_double, 0.0_c_double, plain)
    if (transfer(plain, 0_c_int64_t) /= transfer(o%value, 0_c_int64_t)) error stop 31
    if (teos10_note_kind(o%note) /= TEOS10_NOTE_NEAR_LIMIT) error stop 32
    if (teos10_note_input(o%note) /= 1) error stop 33
    print '(2a)', 'note text: ', teos10_note_text(o)
    if (index(teos10_note_text(o), 'sa') == 0) error stop 34
  end subroutine

  subroutine std_dev_errors()
    type(measured) :: o
    real(c_double) :: nan, inf, plain
    integer :: st, sp
    nan = transfer(int(z'7FF8000000000000', c_int64_t), nan)
    inf = transfer(int(z'7FF0000000000000', c_int64_t), inf)
    o = measured(7.0_c_double, 0.0_c_double)
    st = teos10_rho_ice(measured(-10.0_c_double, -1.0_c_double), measured(100.0_c_double), o)
    if (teos10_error_kind(st) /= TEOS10_INVALID_STD_DEV) error stop 40
    st = teos10_rho_ice(measured(-10.0_c_double, inf), measured(100.0_c_double), o)
    if (teos10_error_kind(st) /= TEOS10_INVALID_STD_DEV) error stop 41
    st = teos10_rho_ice(measured(-10.0_c_double), measured(100.0_c_double, nan), o)
    if (teos10_error_kind(st) /= TEOS10_INVALID_STD_DEV) error stop 42
    if (o%value /= 7.0_c_double) error stop 43
    if (index(teos10_error_kind_name(TEOS10_INVALID_STD_DEV), 'std_dev') == 0) error stop 45
    ! nominal value out of range: same status as the plain call
    sp = teos10_rho_t(-1.0_c_double, 10.0_c_double, 0.0_c_double, plain)
    st = teos10_rho_t(measured(-1.0_c_double, 0.01_c_double), measured(10.0_c_double), &
        measured(0.0_c_double), o)
    if (st /= sp .or. st == TEOS10_OK) error stop 44
    if (teos10_error_kind(st) /= teos10_error_kind(sp)) error stop 46
  end subroutine
end program uncertain

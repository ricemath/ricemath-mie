! Every function: the Fortran result equals the direct C result, and a rejected
! input gives the C status while the program goes on.
program test_every_function
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_mie
  use ricemath_mie_c
  implicit none
  integer :: failures = 0
  call check_mie_terms()
  call check_mie_terms_f32()
  call check_mie_work_len()
  call check_mie_work_len_f32()
  call check_mie_coefficients()
  call check_mie_coefficients_f32()
  call check_mie_size_parameter()
  call check_mie_size_parameter_f32()
  call check_mie_relative_index()
  call check_mie_relative_index_f32()
  call check_mie_cross_section()
  call check_mie_cross_section_f32()
  call check_mie_rayleigh_q_sca()
  call check_mie_rayleigh_q_sca_f32()
  call check_mie_rayleigh_q_abs()
  call check_mie_rayleigh_q_abs_f32()
  call check_mie_rayleigh_q_ext()
  call check_mie_rayleigh_q_ext_f32()
  call check_mie_q_ext()
  call check_mie_q_ext_f32()
  call check_mie_q_sca()
  call check_mie_q_sca_f32()
  call check_mie_q_abs()
  call check_mie_q_abs_f32()
  call check_mie_asymmetry()
  call check_mie_asymmetry_f32()
  call check_mie_q_pr()
  call check_mie_q_pr_f32()
  call check_mie_q_back()
  call check_mie_q_back_f32()
  call check_mie_amplitude_s1()
  call check_mie_amplitude_s1_f32()
  call check_mie_amplitude_s2()
  call check_mie_amplitude_s2_f32()
  call check_mie_mueller_s11()
  call check_mie_mueller_s11_f32()
  call check_mie_mueller_s12()
  call check_mie_mueller_s12_f32()
  call check_mie_mueller_s33()
  call check_mie_mueller_s33_f32()
  call check_mie_mueller_s34()
  call check_mie_mueller_s34_f32()
  call check_mie_phase_function()
  call check_mie_phase_function_f32()
  call check_mie_linear_polarization()
  call check_mie_linear_polarization_f32()
  call check_mie_internal_coefficients()
  call check_mie_internal_coefficients_f32()
  call check_mie_forward_amplitude()
  call check_mie_forward_amplitude_f32()
  call check_mie_back_amplitude()
  call check_mie_back_amplitude_f32()
  call check_mie_q_ext_optical_theorem()
  call check_mie_q_ext_optical_theorem_f32()
  call check_mie_lidar_ratio()
  call check_mie_lidar_ratio_f32()
  call check_mie_single_scattering_albedo()
  call check_mie_single_scattering_albedo_f32()
  call check_mie_anomalous_diffraction_q_ext()
  call check_mie_anomalous_diffraction_q_ext_f32()
  call check_mie_anomalous_diffraction_q_abs()
  call check_mie_anomalous_diffraction_q_abs_f32()
  call check_mie_mean_q_ext()
  call check_mie_mean_q_ext_f32()
  call check_mie_mean_q_sca()
  call check_mie_mean_q_sca_f32()
  call check_mie_mean_q_abs()
  call check_mie_mean_q_abs_f32()
  call check_mie_henyey_greenstein_phase()
  call check_mie_henyey_greenstein_phase_f32()
  call check_mie_henyey_greenstein_sample()
  call check_mie_henyey_greenstein_sample_f32()
  call check_mie_rayleigh_phase()
  call check_mie_rayleigh_phase_f32()
  call check_mie_rayleigh_phase_sample()
  call check_mie_rayleigh_phase_sample_f32()
  call check_mie_radius_from_size_parameter()
  call check_mie_radius_from_size_parameter_f32()
  call check_mie_wavelength_from_size_parameter()
  call check_mie_wavelength_from_size_parameter_f32()
  call check_mie_efficiency_from_cross_section()
  call check_mie_efficiency_from_cross_section_f32()
  call check_mie_mass_extinction_coefficient()
  call check_mie_mass_extinction_coefficient_f32()
  call check_mie_rayleigh_q_back()
  call check_mie_rayleigh_q_back_f32()
  call check_mie_rayleigh_q_ext_second_order()
  call check_mie_rayleigh_q_ext_second_order_f32()
  call check_texts()
  if (failures > 0) error stop 'every_function: failed'
  print '(a)', 'every_function: 88 functions agree with the C library'
contains
  subroutine expect(condition, label)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: label
    if (.not. condition) then
      print '(2a)', 'FAILED: ', label
      failures = failures + 1
    end if
  end subroutine
  subroutine check_texts()
    type(rm_mie_error_detail) :: info
    real(c_double) :: q
    integer :: status
    call q_ext(-1.0_c_double, (1.5_c_double, 0.0_c_double), q, status, info)
    call expect(mie_error_kind(status) == mie_invalid_input, 'kind')
    call expect(mie_error_field(info) == 'x', 'field')
    call expect(len(mie_error_reason(info)) > 0, 'reason')
    call expect(len(mie_error_kind_name(status)) > 0, 'kind name')
    call expect(len(mie_version()) > 0, 'version')
  end subroutine
  subroutine check_mie_terms()
    real(c_double) :: x
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    call mie_terms(x, out, status)
    code = rm_mie_terms(x, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_terms status')
    if (status == 0 .and. code == 0) then
      call expect(out == int(c_out), 'mie_terms result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_terms(x, out, status)
    code = rm_mie_terms(x, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_terms rejected input')
  end subroutine
  subroutine check_mie_terms_f32()
    real(c_float) :: x
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    call mie_terms(x, out, status)
    code = rm_mie_terms_f32(x, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_terms_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == int(c_out), 'mie_terms_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_terms(x, out, status)
    code = rm_mie_terms_f32(x, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_terms_f32 rejected input')
  end subroutine
  subroutine check_mie_work_len()
    real(c_double) :: x
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    call mie_work_len(x, out, status)
    code = rm_mie_work_len(x, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_work_len status')
    if (status == 0 .and. code == 0) then
      call expect(out == int(c_out), 'mie_work_len result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_work_len(x, out, status)
    code = rm_mie_work_len(x, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_work_len rejected input')
  end subroutine
  subroutine check_mie_work_len_f32()
    real(c_float) :: x
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    call mie_work_len(x, out, status)
    code = rm_mie_work_len_f32(x, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_work_len_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == int(c_out), 'mie_work_len_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_work_len(x, out, status)
    code = rm_mie_work_len_f32(x, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_work_len_f32 rejected input')
  end subroutine
  subroutine check_mie_coefficients()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: a(16)
    type(rm_mie_complex) :: c_a(16)
    complex(c_double) :: b(16)
    type(rm_mie_complex) :: c_b(16)
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_coefficients(x, m, a, b, out, status)
    code = rm_mie_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, kind=c_size_t), c_b, &
        size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_coefficients status')
    if (status == 0 .and. code == 0) then
      call expect(all(a(:int(c_out))%re == c_a(:int(c_out))%re), 'mie_coefficients result')
      call expect(all(a(:int(c_out))%im == c_a(:int(c_out))%im), 'mie_coefficients result')
      call expect(all(b(:int(c_out))%re == c_b(:int(c_out))%re), 'mie_coefficients result')
      call expect(all(b(:int(c_out))%im == c_b(:int(c_out))%im), 'mie_coefficients result')
      call expect(out == int(c_out), 'mie_coefficients result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_coefficients(x, m, a, b, out, status)
    code = rm_mie_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, kind=c_size_t), c_b, &
        size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_coefficients rejected input')
  end subroutine
  subroutine check_mie_coefficients_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: a(16)
    type(rm_mie_complex_f32) :: c_a(16)
    complex(c_float) :: b(16)
    type(rm_mie_complex_f32) :: c_b(16)
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_coefficients(x, m, a, b, out, status)
    code = rm_mie_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_coefficients_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(all(a(:int(c_out))%re == c_a(:int(c_out))%re), 'mie_coefficients_f32 result')
      call expect(all(a(:int(c_out))%im == c_a(:int(c_out))%im), 'mie_coefficients_f32 result')
      call expect(all(b(:int(c_out))%re == c_b(:int(c_out))%re), 'mie_coefficients_f32 result')
      call expect(all(b(:int(c_out))%im == c_b(:int(c_out))%im), 'mie_coefficients_f32 result')
      call expect(out == int(c_out), 'mie_coefficients_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_coefficients(x, m, a, b, out, status)
    code = rm_mie_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_coefficients_f32 rejected input')
  end subroutine
  subroutine check_mie_size_parameter()
    real(c_double) :: radius
    real(c_double) :: wavelength
    real(c_double) :: n_medium
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    radius = real(1_c_double, c_double)
    wavelength = real(0.5_c_double, c_double)
    n_medium = real(1.33_c_double, c_double)
    call mie_size_parameter(radius, wavelength, n_medium, out, status)
    code = rm_mie_size_parameter(radius, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_size_parameter status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_size_parameter result')
    end if
    radius = ieee_value(1.0_c_double, ieee_quiet_nan)
    wavelength = ieee_value(1.0_c_double, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_size_parameter(radius, wavelength, n_medium, out, status)
    code = rm_mie_size_parameter(radius, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_size_parameter rejected input')
  end subroutine
  subroutine check_mie_size_parameter_f32()
    real(c_float) :: radius
    real(c_float) :: wavelength
    real(c_float) :: n_medium
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    radius = real(1_c_double, c_float)
    wavelength = real(0.5_c_double, c_float)
    n_medium = real(1.33_c_double, c_float)
    call mie_size_parameter(radius, wavelength, n_medium, out, status)
    code = rm_mie_size_parameter_f32(radius, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_size_parameter_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_size_parameter_f32 result')
    end if
    radius = ieee_value(1.0_c_float, ieee_quiet_nan)
    wavelength = ieee_value(1.0_c_float, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_size_parameter(radius, wavelength, n_medium, out, status)
    code = rm_mie_size_parameter_f32(radius, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_size_parameter_f32 rejected input')
  end subroutine
  subroutine check_mie_relative_index()
    complex(c_double) :: m
    real(c_double) :: n_medium
    complex(c_double) :: out
    type(rm_mie_complex) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    m = (1.33_c_double, 0.01_c_double)
    n_medium = real(1.33_c_double, c_double)
    call mie_relative_index(m, n_medium, out, status)
    code = rm_mie_relative_index(rm_mie_complex(m%re, m%im), n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_relative_index status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_relative_index result')
    end if
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    n_medium = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_relative_index(m, n_medium, out, status)
    code = rm_mie_relative_index(rm_mie_complex(m%re, m%im), n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_relative_index rejected input')
  end subroutine
  subroutine check_mie_relative_index_f32()
    complex(c_float) :: m
    real(c_float) :: n_medium
    complex(c_float) :: out
    type(rm_mie_complex_f32) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    m = (1.33_c_float, 0.01_c_float)
    n_medium = real(1.33_c_double, c_float)
    call mie_relative_index(m, n_medium, out, status)
    code = rm_mie_relative_index_f32(rm_mie_complex_f32(m%re, m%im), n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_relative_index_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_relative_index_f32 result')
    end if
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    n_medium = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_relative_index(m, n_medium, out, status)
    code = rm_mie_relative_index_f32(rm_mie_complex_f32(m%re, m%im), n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_relative_index_f32 rejected input')
  end subroutine
  subroutine check_mie_cross_section()
    real(c_double) :: q
    real(c_double) :: radius
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    q = real(2_c_double, c_double)
    radius = real(1_c_double, c_double)
    call mie_cross_section(q, radius, out, status)
    code = rm_mie_cross_section(q, radius, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_cross_section status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_cross_section result')
    end if
    q = ieee_value(1.0_c_double, ieee_quiet_nan)
    radius = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_cross_section(q, radius, out, status)
    code = rm_mie_cross_section(q, radius, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_cross_section rejected input')
  end subroutine
  subroutine check_mie_cross_section_f32()
    real(c_float) :: q
    real(c_float) :: radius
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    q = real(2_c_double, c_float)
    radius = real(1_c_double, c_float)
    call mie_cross_section(q, radius, out, status)
    code = rm_mie_cross_section_f32(q, radius, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_cross_section_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_cross_section_f32 result')
    end if
    q = ieee_value(1.0_c_float, ieee_quiet_nan)
    radius = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_cross_section(q, radius, out, status)
    code = rm_mie_cross_section_f32(q, radius, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_cross_section_f32 rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_sca()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_rayleigh_q_sca(x, m, out, status)
    code = rm_mie_rayleigh_q_sca(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_sca status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_sca result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_rayleigh_q_sca(x, m, out, status)
    code = rm_mie_rayleigh_q_sca(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_sca rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_sca_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_rayleigh_q_sca(x, m, out, status)
    code = rm_mie_rayleigh_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_sca_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_sca_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_rayleigh_q_sca(x, m, out, status)
    code = rm_mie_rayleigh_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_sca_f32 rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_rayleigh_q_abs(x, m, out, status)
    code = rm_mie_rayleigh_q_abs(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_abs status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_abs result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_rayleigh_q_abs(x, m, out, status)
    code = rm_mie_rayleigh_q_abs(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_abs rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_rayleigh_q_abs(x, m, out, status)
    code = rm_mie_rayleigh_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_abs_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_abs_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_rayleigh_q_abs(x, m, out, status)
    code = rm_mie_rayleigh_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_abs_f32 rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_rayleigh_q_ext(x, m, out, status)
    code = rm_mie_rayleigh_q_ext(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_ext status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_ext result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_rayleigh_q_ext(x, m, out, status)
    code = rm_mie_rayleigh_q_ext(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_ext rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_rayleigh_q_ext(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_ext_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_ext_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_rayleigh_q_ext(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_ext_f32 rejected input')
  end subroutine
  subroutine check_mie_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_ext(x, m, out, status)
    code = rm_mie_q_ext(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_ext status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_ext result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_ext(x, m, out, status)
    code = rm_mie_q_ext(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_ext rejected input')
  end subroutine
  subroutine check_mie_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_ext(x, m, out, status)
    code = rm_mie_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_ext_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_ext_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_ext(x, m, out, status)
    code = rm_mie_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_ext_f32 rejected input')
  end subroutine
  subroutine check_mie_q_sca()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_sca(x, m, out, status)
    code = rm_mie_q_sca(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_sca status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_sca result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_sca(x, m, out, status)
    code = rm_mie_q_sca(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_sca rejected input')
  end subroutine
  subroutine check_mie_q_sca_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_sca(x, m, out, status)
    code = rm_mie_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_sca_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_sca_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_sca(x, m, out, status)
    code = rm_mie_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_sca_f32 rejected input')
  end subroutine
  subroutine check_mie_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_abs(x, m, out, status)
    code = rm_mie_q_abs(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_abs status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_abs result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_abs(x, m, out, status)
    code = rm_mie_q_abs(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_abs rejected input')
  end subroutine
  subroutine check_mie_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_abs(x, m, out, status)
    code = rm_mie_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_abs_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_abs_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_abs(x, m, out, status)
    code = rm_mie_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_abs_f32 rejected input')
  end subroutine
  subroutine check_mie_asymmetry()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_asymmetry(x, m, out, status)
    code = rm_mie_asymmetry(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_asymmetry status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_asymmetry result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_asymmetry(x, m, out, status)
    code = rm_mie_asymmetry(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_asymmetry rejected input')
  end subroutine
  subroutine check_mie_asymmetry_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_asymmetry(x, m, out, status)
    code = rm_mie_asymmetry_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_asymmetry_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_asymmetry_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_asymmetry(x, m, out, status)
    code = rm_mie_asymmetry_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_asymmetry_f32 rejected input')
  end subroutine
  subroutine check_mie_q_pr()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_pr(x, m, out, status)
    code = rm_mie_q_pr(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_pr status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_pr result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_pr(x, m, out, status)
    code = rm_mie_q_pr(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_pr rejected input')
  end subroutine
  subroutine check_mie_q_pr_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_pr(x, m, out, status)
    code = rm_mie_q_pr_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_pr_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_pr_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_pr(x, m, out, status)
    code = rm_mie_q_pr_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_pr_f32 rejected input')
  end subroutine
  subroutine check_mie_q_back()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_back(x, m, out, status)
    code = rm_mie_q_back(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_back status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_back result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_back(x, m, out, status)
    code = rm_mie_q_back(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_back rejected input')
  end subroutine
  subroutine check_mie_q_back_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_back(x, m, out, status)
    code = rm_mie_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_back_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_back_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_back(x, m, out, status)
    code = rm_mie_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_back_f32 rejected input')
  end subroutine
  subroutine check_mie_amplitude_s1()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    complex(c_double) :: out
    type(rm_mie_complex) :: c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_amplitude_s1(x, m, mu, out, status)
    code = rm_mie_amplitude_s1(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_amplitude_s1 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_amplitude_s1 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_amplitude_s1(x, m, mu, out, status)
    code = rm_mie_amplitude_s1(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_amplitude_s1 rejected input')
  end subroutine
  subroutine check_mie_amplitude_s1_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    complex(c_float) :: out
    type(rm_mie_complex_f32) :: c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_amplitude_s1(x, m, mu, out, status)
    code = rm_mie_amplitude_s1_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_amplitude_s1_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_amplitude_s1_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_amplitude_s1(x, m, mu, out, status)
    code = rm_mie_amplitude_s1_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_amplitude_s1_f32 rejected input')
  end subroutine
  subroutine check_mie_amplitude_s2()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    complex(c_double) :: out
    type(rm_mie_complex) :: c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_amplitude_s2(x, m, mu, out, status)
    code = rm_mie_amplitude_s2(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_amplitude_s2 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_amplitude_s2 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_amplitude_s2(x, m, mu, out, status)
    code = rm_mie_amplitude_s2(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_amplitude_s2 rejected input')
  end subroutine
  subroutine check_mie_amplitude_s2_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    complex(c_float) :: out
    type(rm_mie_complex_f32) :: c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_amplitude_s2(x, m, mu, out, status)
    code = rm_mie_amplitude_s2_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_amplitude_s2_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_amplitude_s2_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_amplitude_s2(x, m, mu, out, status)
    code = rm_mie_amplitude_s2_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_amplitude_s2_f32 rejected input')
  end subroutine
  subroutine check_mie_mueller_s11()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_mueller_s11(x, m, mu, out, status)
    code = rm_mie_mueller_s11(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s11 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s11 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_mueller_s11(x, m, mu, out, status)
    code = rm_mie_mueller_s11(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s11 rejected input')
  end subroutine
  subroutine check_mie_mueller_s11_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_mueller_s11(x, m, mu, out, status)
    code = rm_mie_mueller_s11_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s11_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s11_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_mueller_s11(x, m, mu, out, status)
    code = rm_mie_mueller_s11_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s11_f32 rejected input')
  end subroutine
  subroutine check_mie_mueller_s12()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_mueller_s12(x, m, mu, out, status)
    code = rm_mie_mueller_s12(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s12 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s12 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_mueller_s12(x, m, mu, out, status)
    code = rm_mie_mueller_s12(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s12 rejected input')
  end subroutine
  subroutine check_mie_mueller_s12_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_mueller_s12(x, m, mu, out, status)
    code = rm_mie_mueller_s12_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s12_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s12_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_mueller_s12(x, m, mu, out, status)
    code = rm_mie_mueller_s12_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s12_f32 rejected input')
  end subroutine
  subroutine check_mie_mueller_s33()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_mueller_s33(x, m, mu, out, status)
    code = rm_mie_mueller_s33(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s33 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s33 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_mueller_s33(x, m, mu, out, status)
    code = rm_mie_mueller_s33(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s33 rejected input')
  end subroutine
  subroutine check_mie_mueller_s33_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_mueller_s33(x, m, mu, out, status)
    code = rm_mie_mueller_s33_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s33_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s33_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_mueller_s33(x, m, mu, out, status)
    code = rm_mie_mueller_s33_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s33_f32 rejected input')
  end subroutine
  subroutine check_mie_mueller_s34()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_mueller_s34(x, m, mu, out, status)
    code = rm_mie_mueller_s34(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s34 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s34 result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_mueller_s34(x, m, mu, out, status)
    code = rm_mie_mueller_s34(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s34 rejected input')
  end subroutine
  subroutine check_mie_mueller_s34_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_mueller_s34(x, m, mu, out, status)
    code = rm_mie_mueller_s34_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mueller_s34_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mueller_s34_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_mueller_s34(x, m, mu, out, status)
    code = rm_mie_mueller_s34_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mueller_s34_f32 rejected input')
  end subroutine
  subroutine check_mie_phase_function()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_phase_function(x, m, mu, out, status)
    code = rm_mie_phase_function(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_phase_function status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_phase_function result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_phase_function(x, m, mu, out, status)
    code = rm_mie_phase_function(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_phase_function rejected input')
  end subroutine
  subroutine check_mie_phase_function_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_phase_function(x, m, mu, out, status)
    code = rm_mie_phase_function_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_phase_function_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_phase_function_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_phase_function(x, m, mu, out, status)
    code = rm_mie_phase_function_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_phase_function_f32 rejected input')
  end subroutine
  subroutine check_mie_linear_polarization()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    mu = real(0.3_c_double, c_double)
    call mie_linear_polarization(x, m, mu, out, status)
    code = rm_mie_linear_polarization(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_linear_polarization status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_linear_polarization result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_linear_polarization(x, m, mu, out, status)
    code = rm_mie_linear_polarization(x, rm_mie_complex(m%re, m%im), mu, work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_linear_polarization rejected input')
  end subroutine
  subroutine check_mie_linear_polarization_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    mu = real(0.3_c_double, c_float)
    call mie_linear_polarization(x, m, mu, out, status)
    code = rm_mie_linear_polarization_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_linear_polarization_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_linear_polarization_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_linear_polarization(x, m, mu, out, status)
    code = rm_mie_linear_polarization_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_linear_polarization_f32 rejected input')
  end subroutine
  subroutine check_mie_internal_coefficients()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: a(16)
    type(rm_mie_complex) :: c_a(16)
    complex(c_double) :: b(16)
    type(rm_mie_complex) :: c_b(16)
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_internal_coefficients(x, m, a, b, out, status)
    code = rm_mie_internal_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_internal_coefficients status')
    if (status == 0 .and. code == 0) then
      call expect(all(a(:int(c_out))%re == c_a(:int(c_out))%re), 'mie_internal_coefficients result')
      call expect(all(a(:int(c_out))%im == c_a(:int(c_out))%im), 'mie_internal_coefficients result')
      call expect(all(b(:int(c_out))%re == c_b(:int(c_out))%re), 'mie_internal_coefficients result')
      call expect(all(b(:int(c_out))%im == c_b(:int(c_out))%im), 'mie_internal_coefficients result')
      call expect(out == int(c_out), 'mie_internal_coefficients result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_internal_coefficients(x, m, a, b, out, status)
    code = rm_mie_internal_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_internal_coefficients rejected input')
  end subroutine
  subroutine check_mie_internal_coefficients_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: a(16)
    type(rm_mie_complex_f32) :: c_a(16)
    complex(c_float) :: b(16)
    type(rm_mie_complex_f32) :: c_b(16)
    integer :: out
    integer(c_size_t) :: c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_internal_coefficients(x, m, a, b, out, status)
    code = rm_mie_internal_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_internal_coefficients_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(all(a(:int(c_out))%re == c_a(:int(c_out))%re), 'mie_internal_coefficients_f32 &
          result')
      call expect(all(a(:int(c_out))%im == c_a(:int(c_out))%im), 'mie_internal_coefficients_f32 &
          result')
      call expect(all(b(:int(c_out))%re == c_b(:int(c_out))%re), 'mie_internal_coefficients_f32 &
          result')
      call expect(all(b(:int(c_out))%im == c_b(:int(c_out))%im), 'mie_internal_coefficients_f32 &
          result')
      call expect(out == int(c_out), 'mie_internal_coefficients_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_internal_coefficients(x, m, a, b, out, status)
    code = rm_mie_internal_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_internal_coefficients_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_forward_amplitude()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: out
    type(rm_mie_complex) :: c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_forward_amplitude(x, m, out, status)
    code = rm_mie_forward_amplitude(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_forward_amplitude status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_forward_amplitude result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_forward_amplitude(x, m, out, status)
    code = rm_mie_forward_amplitude(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_forward_amplitude rejected input')
  end subroutine
  subroutine check_mie_forward_amplitude_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: out
    type(rm_mie_complex_f32) :: c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_forward_amplitude(x, m, out, status)
    code = rm_mie_forward_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_forward_amplitude_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_forward_amplitude_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_forward_amplitude(x, m, out, status)
    code = rm_mie_forward_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_forward_amplitude_f32 rejected input')
  end subroutine
  subroutine check_mie_back_amplitude()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: out
    type(rm_mie_complex) :: c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_back_amplitude(x, m, out, status)
    code = rm_mie_back_amplitude(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_back_amplitude status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_back_amplitude result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_back_amplitude(x, m, out, status)
    code = rm_mie_back_amplitude(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_back_amplitude rejected input')
  end subroutine
  subroutine check_mie_back_amplitude_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: out
    type(rm_mie_complex_f32) :: c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_back_amplitude(x, m, out, status)
    code = rm_mie_back_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_back_amplitude_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out%re == c_out%re .and. out%im == c_out%im, 'mie_back_amplitude_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_back_amplitude(x, m, out, status)
    code = rm_mie_back_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_back_amplitude_f32 rejected input')
  end subroutine
  subroutine check_mie_q_ext_optical_theorem()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_q_ext_optical_theorem(x, m, out, status)
    code = rm_mie_q_ext_optical_theorem(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_ext_optical_theorem status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_ext_optical_theorem result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_q_ext_optical_theorem(x, m, out, status)
    code = rm_mie_q_ext_optical_theorem(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_ext_optical_theorem rejected input')
  end subroutine
  subroutine check_mie_q_ext_optical_theorem_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_q_ext_optical_theorem(x, m, out, status)
    code = rm_mie_q_ext_optical_theorem_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_q_ext_optical_theorem_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_q_ext_optical_theorem_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_q_ext_optical_theorem(x, m, out, status)
    code = rm_mie_q_ext_optical_theorem_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_q_ext_optical_theorem_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_lidar_ratio()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_lidar_ratio(x, m, out, status)
    code = rm_mie_lidar_ratio(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_lidar_ratio status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_lidar_ratio result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_lidar_ratio(x, m, out, status)
    code = rm_mie_lidar_ratio(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_lidar_ratio rejected input')
  end subroutine
  subroutine check_mie_lidar_ratio_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_lidar_ratio(x, m, out, status)
    code = rm_mie_lidar_ratio_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_lidar_ratio_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_lidar_ratio_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_lidar_ratio(x, m, out, status)
    code = rm_mie_lidar_ratio_f32(x, rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_lidar_ratio_f32 rejected input')
  end subroutine
  subroutine check_mie_single_scattering_albedo()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_single_scattering_albedo(x, m, out, status)
    code = rm_mie_single_scattering_albedo(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_single_scattering_albedo status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_single_scattering_albedo result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_single_scattering_albedo(x, m, out, status)
    code = rm_mie_single_scattering_albedo(x, rm_mie_complex(m%re, m%im), work, 512_c_size_t, &
        c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_single_scattering_albedo rejected &
        input')
  end subroutine
  subroutine check_mie_single_scattering_albedo_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_single_scattering_albedo(x, m, out, status)
    code = rm_mie_single_scattering_albedo_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_single_scattering_albedo_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_single_scattering_albedo_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_single_scattering_albedo(x, m, out, status)
    code = rm_mie_single_scattering_albedo_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_single_scattering_albedo_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_anomalous_diffraction_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_anomalous_diffraction_q_ext(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_ext(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_anomalous_diffraction_q_ext status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_anomalous_diffraction_q_ext result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_anomalous_diffraction_q_ext(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_ext(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_anomalous_diffraction_q_ext rejected &
        input')
  end subroutine
  subroutine check_mie_anomalous_diffraction_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_anomalous_diffraction_q_ext(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_anomalous_diffraction_q_ext_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_anomalous_diffraction_q_ext_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_anomalous_diffraction_q_ext(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_anomalous_diffraction_q_ext_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_anomalous_diffraction_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_anomalous_diffraction_q_abs(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_abs(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_anomalous_diffraction_q_abs status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_anomalous_diffraction_q_abs result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_anomalous_diffraction_q_abs(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_abs(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_anomalous_diffraction_q_abs rejected &
        input')
  end subroutine
  subroutine check_mie_anomalous_diffraction_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_anomalous_diffraction_q_abs(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_anomalous_diffraction_q_abs_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_anomalous_diffraction_q_abs_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_anomalous_diffraction_q_abs(x, m, out, status)
    code = rm_mie_anomalous_diffraction_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_anomalous_diffraction_q_abs_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_mean_q_ext()
    real(c_double) :: xs(2)
    real(c_double) :: weights(2)
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_double, 2.0_c_double]
    weights = [1.0_c_double, 1.0_c_double]
    m = (1.33_c_double, 0.01_c_double)
    call mie_mean_q_ext(xs, weights, m, out, status)
    code = rm_mie_mean_q_ext(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_ext status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_ext result')
    end if
    xs = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_mean_q_ext(xs, weights, m, out, status)
    code = rm_mie_mean_q_ext(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_ext rejected input')
  end subroutine
  subroutine check_mie_mean_q_ext_f32()
    real(c_float) :: xs(2)
    real(c_float) :: weights(2)
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_float, 2.0_c_float]
    weights = [1.0_c_float, 1.0_c_float]
    m = (1.33_c_float, 0.01_c_float)
    call mie_mean_q_ext(xs, weights, m, out, status)
    code = rm_mie_mean_q_ext_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_ext_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_ext_f32 result')
    end if
    xs = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_mean_q_ext(xs, weights, m, out, status)
    code = rm_mie_mean_q_ext_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_ext_f32 rejected input')
  end subroutine
  subroutine check_mie_mean_q_sca()
    real(c_double) :: xs(2)
    real(c_double) :: weights(2)
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_double, 2.0_c_double]
    weights = [1.0_c_double, 1.0_c_double]
    m = (1.33_c_double, 0.01_c_double)
    call mie_mean_q_sca(xs, weights, m, out, status)
    code = rm_mie_mean_q_sca(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_sca status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_sca result')
    end if
    xs = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_mean_q_sca(xs, weights, m, out, status)
    code = rm_mie_mean_q_sca(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_sca rejected input')
  end subroutine
  subroutine check_mie_mean_q_sca_f32()
    real(c_float) :: xs(2)
    real(c_float) :: weights(2)
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_float, 2.0_c_float]
    weights = [1.0_c_float, 1.0_c_float]
    m = (1.33_c_float, 0.01_c_float)
    call mie_mean_q_sca(xs, weights, m, out, status)
    code = rm_mie_mean_q_sca_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_sca_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_sca_f32 result')
    end if
    xs = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_mean_q_sca(xs, weights, m, out, status)
    code = rm_mie_mean_q_sca_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_sca_f32 rejected input')
  end subroutine
  subroutine check_mie_mean_q_abs()
    real(c_double) :: xs(2)
    real(c_double) :: weights(2)
    complex(c_double) :: m
    real(c_double) :: out, c_out
    type(rm_mie_complex) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_double, 2.0_c_double]
    weights = [1.0_c_double, 1.0_c_double]
    m = (1.33_c_double, 0.01_c_double)
    call mie_mean_q_abs(xs, weights, m, out, status)
    code = rm_mie_mean_q_abs(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_abs status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_abs result')
    end if
    xs = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_mean_q_abs(xs, weights, m, out, status)
    code = rm_mie_mean_q_abs(xs, size(xs, kind=c_size_t), weights, size(weights, kind=c_size_t), &
        rm_mie_complex(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_abs rejected input')
  end subroutine
  subroutine check_mie_mean_q_abs_f32()
    real(c_float) :: xs(2)
    real(c_float) :: weights(2)
    complex(c_float) :: m
    real(c_float) :: out, c_out
    type(rm_mie_complex_f32) :: work(512)
    integer :: status
    integer(c_int32_t) :: code
    xs = [1.0_c_float, 2.0_c_float]
    weights = [1.0_c_float, 1.0_c_float]
    m = (1.33_c_float, 0.01_c_float)
    call mie_mean_q_abs(xs, weights, m, out, status)
    code = rm_mie_mean_q_abs_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mean_q_abs_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mean_q_abs_f32 result')
    end if
    xs = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_mean_q_abs(xs, weights, m, out, status)
    code = rm_mie_mean_q_abs_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, 512_c_size_t, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mean_q_abs_f32 rejected input')
  end subroutine
  subroutine check_mie_henyey_greenstein_phase()
    real(c_double) :: g
    real(c_double) :: mu
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    g = real(0.5_c_double, c_double)
    mu = real(0.3_c_double, c_double)
    call mie_henyey_greenstein_phase(g, mu, out, status)
    code = rm_mie_henyey_greenstein_phase(g, mu, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_henyey_greenstein_phase status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_henyey_greenstein_phase result')
    end if
    g = ieee_value(1.0_c_double, ieee_quiet_nan)
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_henyey_greenstein_phase(g, mu, out, status)
    code = rm_mie_henyey_greenstein_phase(g, mu, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_henyey_greenstein_phase rejected input')
  end subroutine
  subroutine check_mie_henyey_greenstein_phase_f32()
    real(c_float) :: g
    real(c_float) :: mu
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    g = real(0.5_c_double, c_float)
    mu = real(0.3_c_double, c_float)
    call mie_henyey_greenstein_phase(g, mu, out, status)
    code = rm_mie_henyey_greenstein_phase_f32(g, mu, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_henyey_greenstein_phase_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_henyey_greenstein_phase_f32 result')
    end if
    g = ieee_value(1.0_c_float, ieee_quiet_nan)
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_henyey_greenstein_phase(g, mu, out, status)
    code = rm_mie_henyey_greenstein_phase_f32(g, mu, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_henyey_greenstein_phase_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_henyey_greenstein_sample()
    real(c_double) :: g
    real(c_double) :: u
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    g = real(0.5_c_double, c_double)
    u = real(0.25_c_double, c_double)
    call mie_henyey_greenstein_sample(g, u, out, status)
    code = rm_mie_henyey_greenstein_sample(g, u, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_henyey_greenstein_sample status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_henyey_greenstein_sample result')
    end if
    g = ieee_value(1.0_c_double, ieee_quiet_nan)
    u = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_henyey_greenstein_sample(g, u, out, status)
    code = rm_mie_henyey_greenstein_sample(g, u, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_henyey_greenstein_sample rejected &
        input')
  end subroutine
  subroutine check_mie_henyey_greenstein_sample_f32()
    real(c_float) :: g
    real(c_float) :: u
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    g = real(0.5_c_double, c_float)
    u = real(0.25_c_double, c_float)
    call mie_henyey_greenstein_sample(g, u, out, status)
    code = rm_mie_henyey_greenstein_sample_f32(g, u, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_henyey_greenstein_sample_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_henyey_greenstein_sample_f32 result')
    end if
    g = ieee_value(1.0_c_float, ieee_quiet_nan)
    u = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_henyey_greenstein_sample(g, u, out, status)
    code = rm_mie_henyey_greenstein_sample_f32(g, u, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_henyey_greenstein_sample_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_rayleigh_phase()
    real(c_double) :: mu
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    mu = real(0.3_c_double, c_double)
    call mie_rayleigh_phase(mu, out, status)
    code = rm_mie_rayleigh_phase(mu, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_phase status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_phase result')
    end if
    mu = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_rayleigh_phase(mu, out, status)
    code = rm_mie_rayleigh_phase(mu, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_phase rejected input')
  end subroutine
  subroutine check_mie_rayleigh_phase_f32()
    real(c_float) :: mu
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    mu = real(0.3_c_double, c_float)
    call mie_rayleigh_phase(mu, out, status)
    code = rm_mie_rayleigh_phase_f32(mu, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_phase_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_phase_f32 result')
    end if
    mu = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_rayleigh_phase(mu, out, status)
    code = rm_mie_rayleigh_phase_f32(mu, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_phase_f32 rejected input')
  end subroutine
  subroutine check_mie_rayleigh_phase_sample()
    real(c_double) :: u
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    u = real(0.25_c_double, c_double)
    call mie_rayleigh_phase_sample(u, out, status)
    code = rm_mie_rayleigh_phase_sample(u, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_phase_sample status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_phase_sample result')
    end if
    u = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_rayleigh_phase_sample(u, out, status)
    code = rm_mie_rayleigh_phase_sample(u, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_phase_sample rejected input')
  end subroutine
  subroutine check_mie_rayleigh_phase_sample_f32()
    real(c_float) :: u
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    u = real(0.25_c_double, c_float)
    call mie_rayleigh_phase_sample(u, out, status)
    code = rm_mie_rayleigh_phase_sample_f32(u, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_phase_sample_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_phase_sample_f32 result')
    end if
    u = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_rayleigh_phase_sample(u, out, status)
    code = rm_mie_rayleigh_phase_sample_f32(u, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_phase_sample_f32 rejected &
        input')
  end subroutine
  subroutine check_mie_radius_from_size_parameter()
    real(c_double) :: x
    real(c_double) :: wavelength
    real(c_double) :: n_medium
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    wavelength = real(0.5_c_double, c_double)
    n_medium = real(1.33_c_double, c_double)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status)
    code = rm_mie_radius_from_size_parameter(x, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_radius_from_size_parameter status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_radius_from_size_parameter result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    wavelength = ieee_value(1.0_c_double, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status)
    code = rm_mie_radius_from_size_parameter(x, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_radius_from_size_parameter rejected &
        input')
  end subroutine
  subroutine check_mie_radius_from_size_parameter_f32()
    real(c_float) :: x
    real(c_float) :: wavelength
    real(c_float) :: n_medium
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    wavelength = real(0.5_c_double, c_float)
    n_medium = real(1.33_c_double, c_float)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status)
    code = rm_mie_radius_from_size_parameter_f32(x, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_radius_from_size_parameter_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_radius_from_size_parameter_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    wavelength = ieee_value(1.0_c_float, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status)
    code = rm_mie_radius_from_size_parameter_f32(x, wavelength, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_radius_from_size_parameter_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_wavelength_from_size_parameter()
    real(c_double) :: x
    real(c_double) :: radius
    real(c_double) :: n_medium
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    radius = real(1_c_double, c_double)
    n_medium = real(1.33_c_double, c_double)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status)
    code = rm_mie_wavelength_from_size_parameter(x, radius, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_wavelength_from_size_parameter status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_wavelength_from_size_parameter result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    radius = ieee_value(1.0_c_double, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status)
    code = rm_mie_wavelength_from_size_parameter(x, radius, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_wavelength_from_size_parameter &
        rejected input')
  end subroutine
  subroutine check_mie_wavelength_from_size_parameter_f32()
    real(c_float) :: x
    real(c_float) :: radius
    real(c_float) :: n_medium
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    radius = real(1_c_double, c_float)
    n_medium = real(1.33_c_double, c_float)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status)
    code = rm_mie_wavelength_from_size_parameter_f32(x, radius, n_medium, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_wavelength_from_size_parameter_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_wavelength_from_size_parameter_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    radius = ieee_value(1.0_c_float, ieee_quiet_nan)
    n_medium = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status)
    code = rm_mie_wavelength_from_size_parameter_f32(x, radius, n_medium, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_wavelength_from_size_parameter_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_efficiency_from_cross_section()
    real(c_double) :: c
    real(c_double) :: radius
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    c = real(2_c_double, c_double)
    radius = real(1_c_double, c_double)
    call mie_efficiency_from_cross_section(c, radius, out, status)
    code = rm_mie_efficiency_from_cross_section(c, radius, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_efficiency_from_cross_section status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_efficiency_from_cross_section result')
    end if
    c = ieee_value(1.0_c_double, ieee_quiet_nan)
    radius = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_efficiency_from_cross_section(c, radius, out, status)
    code = rm_mie_efficiency_from_cross_section(c, radius, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_efficiency_from_cross_section &
        rejected input')
  end subroutine
  subroutine check_mie_efficiency_from_cross_section_f32()
    real(c_float) :: c
    real(c_float) :: radius
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    c = real(2_c_double, c_float)
    radius = real(1_c_double, c_float)
    call mie_efficiency_from_cross_section(c, radius, out, status)
    code = rm_mie_efficiency_from_cross_section_f32(c, radius, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_efficiency_from_cross_section_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_efficiency_from_cross_section_f32 result')
    end if
    c = ieee_value(1.0_c_float, ieee_quiet_nan)
    radius = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_efficiency_from_cross_section(c, radius, out, status)
    code = rm_mie_efficiency_from_cross_section_f32(c, radius, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_efficiency_from_cross_section_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_mass_extinction_coefficient()
    real(c_double) :: q_ext
    real(c_double) :: radius
    real(c_double) :: density
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    q_ext = real(2_c_double, c_double)
    radius = real(1_c_double, c_double)
    density = real(1000_c_double, c_double)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status)
    code = rm_mie_mass_extinction_coefficient(q_ext, radius, density, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mass_extinction_coefficient status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mass_extinction_coefficient result')
    end if
    q_ext = ieee_value(1.0_c_double, ieee_quiet_nan)
    radius = ieee_value(1.0_c_double, ieee_quiet_nan)
    density = ieee_value(1.0_c_double, ieee_quiet_nan)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status)
    code = rm_mie_mass_extinction_coefficient(q_ext, radius, density, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mass_extinction_coefficient rejected &
        input')
  end subroutine
  subroutine check_mie_mass_extinction_coefficient_f32()
    real(c_float) :: q_ext
    real(c_float) :: radius
    real(c_float) :: density
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    q_ext = real(2_c_double, c_float)
    radius = real(1_c_double, c_float)
    density = real(1000_c_double, c_float)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status)
    code = rm_mie_mass_extinction_coefficient_f32(q_ext, radius, density, c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_mass_extinction_coefficient_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_mass_extinction_coefficient_f32 result')
    end if
    q_ext = ieee_value(1.0_c_float, ieee_quiet_nan)
    radius = ieee_value(1.0_c_float, ieee_quiet_nan)
    density = ieee_value(1.0_c_float, ieee_quiet_nan)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status)
    code = rm_mie_mass_extinction_coefficient_f32(q_ext, radius, density, c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_mass_extinction_coefficient_f32 &
        rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_back()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_rayleigh_q_back(x, m, out, status)
    code = rm_mie_rayleigh_q_back(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_back status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_back result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_rayleigh_q_back(x, m, out, status)
    code = rm_mie_rayleigh_q_back(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_back rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_back_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_rayleigh_q_back(x, m, out, status)
    code = rm_mie_rayleigh_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_back_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_back_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_rayleigh_q_back(x, m, out, status)
    code = rm_mie_rayleigh_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_back_f32 rejected input')
  end subroutine
  subroutine check_mie_rayleigh_q_ext_second_order()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_double)
    m = (1.33_c_double, 0.01_c_double)
    call mie_rayleigh_q_ext_second_order(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_second_order(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_ext_second_order status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_ext_second_order result')
    end if
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_double, ieee_quiet_nan), 0.0_c_double, c_double)
    call mie_rayleigh_q_ext_second_order(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_second_order(x, rm_mie_complex(m%re, m%im), c_out, c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_ext_second_order rejected &
        input')
  end subroutine
  subroutine check_mie_rayleigh_q_ext_second_order_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out, c_out
    integer :: status
    integer(c_int32_t) :: code
    x = real(1.5_c_double, c_float)
    m = (1.33_c_float, 0.01_c_float)
    call mie_rayleigh_q_ext_second_order(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_second_order_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status == 0 .and. code == 0, 'mie_rayleigh_q_ext_second_order_f32 status')
    if (status == 0 .and. code == 0) then
      call expect(out == c_out, 'mie_rayleigh_q_ext_second_order_f32 result')
    end if
    x = ieee_value(1.0_c_float, ieee_quiet_nan)
    m = cmplx(ieee_value(1.0_c_float, ieee_quiet_nan), 0.0_c_float, c_float)
    call mie_rayleigh_q_ext_second_order(x, m, out, status)
    code = rm_mie_rayleigh_q_ext_second_order_f32(x, rm_mie_complex_f32(m%re, m%im), c_out, &
        c_null_ptr)
    call expect(status /= 0 .and. status == int(code), 'mie_rayleigh_q_ext_second_order_f32 &
        rejected input')
  end subroutine
end program test_every_function

! Mie scattering of a plane wave by a uniform sphere: the ricemath-mie library for Fortran.
! Every subroutine sets status: 0 is success. A rejected input never stops the program.
module ricemath_mie
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_mie_c
  implicit none
  private

  integer, parameter, public :: mie_ok = 0
  integer, parameter, public :: mie_invalid_input = 1
  integer, parameter, public :: mie_no_value = 2
  integer, parameter, public :: mie_null_pointer = 3
  integer, parameter, public :: mie_panic = 4
  integer, parameter, public :: mie_unknown_error = 5
  public :: rm_mie_error_detail
  public :: mie_error_kind, mie_error_kind_name, mie_error_field, mie_error_reason, mie_version
  ! Number of terms of the series for size parameter `x`.
  public :: mie_terms
  interface mie_terms
    module procedure mie_terms_impl, mie_terms_f32_impl
  end interface
  ! Length of the work buffer for size parameter `x`.
  public :: mie_work_len
  interface mie_work_len
    module procedure mie_work_len_impl, mie_work_len_f32_impl
  end interface
  ! Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.
  public :: mie_coefficients
  interface mie_coefficients
    module procedure mie_coefficients_impl, mie_coefficients_f32_impl
  end interface
  ! Size parameter from radius, wavelength and medium index.
  public :: mie_size_parameter
  interface mie_size_parameter
    module procedure mie_size_parameter_impl, mie_size_parameter_f32_impl
  end interface
  ! Relative refractive index of a particle in a medium.
  public :: mie_relative_index
  interface mie_relative_index
    module procedure mie_relative_index_impl, mie_relative_index_f32_impl
  end interface
  ! Cross section from an efficiency and a radius.
  public :: mie_cross_section
  interface mie_cross_section
    module procedure mie_cross_section_impl, mie_cross_section_f32_impl
  end interface
  ! Rayleigh scattering efficiency.
  public :: mie_rayleigh_q_sca
  interface mie_rayleigh_q_sca
    module procedure mie_rayleigh_q_sca_impl, mie_rayleigh_q_sca_f32_impl
  end interface
  ! Rayleigh absorption efficiency.
  public :: mie_rayleigh_q_abs
  interface mie_rayleigh_q_abs
    module procedure mie_rayleigh_q_abs_impl, mie_rayleigh_q_abs_f32_impl
  end interface
  ! Rayleigh extinction efficiency.
  public :: mie_rayleigh_q_ext
  interface mie_rayleigh_q_ext
    module procedure mie_rayleigh_q_ext_impl, mie_rayleigh_q_ext_f32_impl
  end interface
  ! Extinction efficiency.
  public :: mie_q_ext
  interface mie_q_ext
    module procedure mie_q_ext_impl, mie_q_ext_f32_impl
  end interface
  ! Scattering efficiency.
  public :: mie_q_sca
  interface mie_q_sca
    module procedure mie_q_sca_impl, mie_q_sca_f32_impl
  end interface
  ! Absorption efficiency.
  public :: mie_q_abs
  interface mie_q_abs
    module procedure mie_q_abs_impl, mie_q_abs_f32_impl
  end interface
  ! Mean scattering cosine.
  public :: mie_asymmetry
  interface mie_asymmetry
    module procedure mie_asymmetry_impl, mie_asymmetry_f32_impl
  end interface
  ! Radiation pressure efficiency.
  public :: mie_q_pr
  interface mie_q_pr
    module procedure mie_q_pr_impl, mie_q_pr_f32_impl
  end interface
  ! Backscattering efficiency.
  public :: mie_q_back
  interface mie_q_back
    module procedure mie_q_back_impl, mie_q_back_f32_impl
  end interface
  ! Perpendicular complex scattering amplitude at cosine `mu`.
  public :: mie_amplitude_s1
  interface mie_amplitude_s1
    module procedure mie_amplitude_s1_impl, mie_amplitude_s1_f32_impl
  end interface
  ! Parallel complex scattering amplitude at cosine `mu`.
  public :: mie_amplitude_s2
  interface mie_amplitude_s2
    module procedure mie_amplitude_s2_impl, mie_amplitude_s2_f32_impl
  end interface
  ! Mueller intensity element `S11` at cosine `mu`.
  public :: mie_mueller_s11
  interface mie_mueller_s11
    module procedure mie_mueller_s11_impl, mie_mueller_s11_f32_impl
  end interface
  ! Mueller element `S12` at cosine `mu`.
  public :: mie_mueller_s12
  interface mie_mueller_s12
    module procedure mie_mueller_s12_impl, mie_mueller_s12_f32_impl
  end interface
  ! Mueller element `S33` at cosine `mu`.
  public :: mie_mueller_s33
  interface mie_mueller_s33
    module procedure mie_mueller_s33_impl, mie_mueller_s33_f32_impl
  end interface
  ! Mueller element `S34` at cosine `mu`.
  public :: mie_mueller_s34
  interface mie_mueller_s34
    module procedure mie_mueller_s34_impl, mie_mueller_s34_f32_impl
  end interface
  ! Phase function at cosine `mu`, with integral 1 over the sphere.
  public :: mie_phase_function
  interface mie_phase_function
    module procedure mie_phase_function_impl, mie_phase_function_f32_impl
  end interface
  ! Degree of linear polarization, positive perpendicular to the scattering plane.
  public :: mie_linear_polarization
  interface mie_linear_polarization
    module procedure mie_linear_polarization_impl, mie_linear_polarization_f32_impl
  end interface
  ! Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.
  public :: mie_internal_coefficients
  interface mie_internal_coefficients
    module procedure mie_internal_coefficients_impl, mie_internal_coefficients_f32_impl
  end interface
  ! Forward complex scattering amplitude.
  public :: mie_forward_amplitude
  interface mie_forward_amplitude
    module procedure mie_forward_amplitude_impl, mie_forward_amplitude_f32_impl
  end interface
  ! Backward complex scattering amplitude.
  public :: mie_back_amplitude
  interface mie_back_amplitude
    module procedure mie_back_amplitude_impl, mie_back_amplitude_f32_impl
  end interface
  ! Extinction efficiency from the optical theorem.
  public :: mie_q_ext_optical_theorem
  interface mie_q_ext_optical_theorem
    module procedure mie_q_ext_optical_theorem_impl, mie_q_ext_optical_theorem_f32_impl
  end interface
  ! Lidar ratio, extinction over backscatter.
  public :: mie_lidar_ratio
  interface mie_lidar_ratio
    module procedure mie_lidar_ratio_impl, mie_lidar_ratio_f32_impl
  end interface
  ! Single scattering albedo.
  public :: mie_single_scattering_albedo
  interface mie_single_scattering_albedo
    module procedure mie_single_scattering_albedo_impl, mie_single_scattering_albedo_f32_impl
  end interface
  ! Extinction efficiency in the anomalous diffraction approximation.
  public :: mie_anomalous_diffraction_q_ext
  interface mie_anomalous_diffraction_q_ext
    module procedure mie_anomalous_diffraction_q_ext_impl, mie_anomalous_diffraction_q_ext_f32_impl
  end interface
  ! Absorption efficiency in the anomalous diffraction approximation.
  public :: mie_anomalous_diffraction_q_abs
  interface mie_anomalous_diffraction_q_abs
    module procedure mie_anomalous_diffraction_q_abs_impl, mie_anomalous_diffraction_q_abs_f32_impl
  end interface
  ! Weighted mean extinction efficiency over the sizes `xs`.
  public :: mie_mean_q_ext
  interface mie_mean_q_ext
    module procedure mie_mean_q_ext_impl, mie_mean_q_ext_f32_impl
  end interface
  ! Weighted mean scattering efficiency over the sizes `xs`.
  public :: mie_mean_q_sca
  interface mie_mean_q_sca
    module procedure mie_mean_q_sca_impl, mie_mean_q_sca_f32_impl
  end interface
  ! Weighted mean absorption efficiency over the sizes `xs`.
  public :: mie_mean_q_abs
  interface mie_mean_q_abs
    module procedure mie_mean_q_abs_impl, mie_mean_q_abs_f32_impl
  end interface
  ! Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.
  public :: mie_henyey_greenstein_phase
  interface mie_henyey_greenstein_phase
    module procedure mie_henyey_greenstein_phase_impl, mie_henyey_greenstein_phase_f32_impl
  end interface
  ! Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.
  public :: mie_henyey_greenstein_sample
  interface mie_henyey_greenstein_sample
    module procedure mie_henyey_greenstein_sample_impl, mie_henyey_greenstein_sample_f32_impl
  end interface
  ! Rayleigh phase function at cosine `mu`.
  public :: mie_rayleigh_phase
  interface mie_rayleigh_phase
    module procedure mie_rayleigh_phase_impl, mie_rayleigh_phase_f32_impl
  end interface
  ! Rayleigh scattering cosine sampled from `u`.
  public :: mie_rayleigh_phase_sample
  interface mie_rayleigh_phase_sample
    module procedure mie_rayleigh_phase_sample_impl, mie_rayleigh_phase_sample_f32_impl
  end interface
  ! Radius from size parameter, wavelength and medium index.
  public :: mie_radius_from_size_parameter
  interface mie_radius_from_size_parameter
    module procedure mie_radius_from_size_parameter_impl, mie_radius_from_size_parameter_f32_impl
  end interface
  ! Wavelength from size parameter, radius and medium index.
  public :: mie_wavelength_from_size_parameter
  interface mie_wavelength_from_size_parameter
    module procedure mie_wavelength_from_size_parameter_impl, &
        mie_wavelength_from_size_parameter_f32_impl
  end interface
  ! Efficiency from a cross section and a radius.
  public :: mie_efficiency_from_cross_section
  interface mie_efficiency_from_cross_section
    module procedure mie_efficiency_from_cross_section_impl, &
        mie_efficiency_from_cross_section_f32_impl
  end interface
  ! Mass extinction coefficient from efficiency, radius and density.
  public :: mie_mass_extinction_coefficient
  interface mie_mass_extinction_coefficient
    module procedure mie_mass_extinction_coefficient_impl, mie_mass_extinction_coefficient_f32_impl
  end interface
  ! Rayleigh backscattering efficiency.
  public :: mie_rayleigh_q_back
  interface mie_rayleigh_q_back
    module procedure mie_rayleigh_q_back_impl, mie_rayleigh_q_back_f32_impl
  end interface
  ! Rayleigh extinction efficiency with the second-order term.
  public :: mie_rayleigh_q_ext_second_order
  interface mie_rayleigh_q_ext_second_order
    module procedure mie_rayleigh_q_ext_second_order_impl, mie_rayleigh_q_ext_second_order_f32_impl
  end interface

contains

  ! The kind of a status (one of the constants above).
  integer function mie_error_kind(status)
    integer, intent(in) :: status
    mie_error_kind = int(rm_mie_error_kind(int(status, c_int32_t)))
  end function

  ! The name of the kind of a status.
  function mie_error_kind_name(status) result(text)
    integer, intent(in) :: status
    character(len=:), allocatable :: text
    text = from_c(rm_mie_error_kind_name(int(status, c_int32_t)))
  end function

  ! The version of the C library.
  function mie_version() result(text)
    character(len=:), allocatable :: text
    text = from_c(rm_mie_version())
  end function

  ! The name of the rejected input, from the error detail.
  function mie_error_field(detail) result(text)
    type(rm_mie_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%field)
  end function

  ! The reason of the error, from the error detail.
  function mie_error_reason(detail) result(text)
    type(rm_mie_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%reason)
  end function

  function from_chars(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i
    text = ''
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function

  function from_c(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    call c_f_pointer(pointer, chars, [256])
    text = from_chars(chars)
  end function

  ! Number of terms of the series for size parameter `x`.
  subroutine mie_terms_impl(x, out, status, detail)
    real(c_double), intent(in) :: x
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    integer(c_size_t) :: c_out
    c_out = 0
    status = int(rm_mie_terms(x, c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
  end subroutine

  ! Number of terms of the series for size parameter `x`.
  subroutine mie_terms_f32_impl(x, out, status, detail)
    real(c_float), intent(in) :: x
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    integer(c_size_t) :: c_out
    c_out = 0
    status = int(rm_mie_terms_f32(x, c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
  end subroutine

  ! Length of the work buffer for size parameter `x`.
  subroutine mie_work_len_impl(x, out, status, detail)
    real(c_double), intent(in) :: x
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    integer(c_size_t) :: c_out
    c_out = 0
    status = int(rm_mie_work_len(x, c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
  end subroutine

  ! Length of the work buffer for size parameter `x`.
  subroutine mie_work_len_f32_impl(x, out, status, detail)
    real(c_float), intent(in) :: x
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    integer(c_size_t) :: c_out
    c_out = 0
    status = int(rm_mie_work_len_f32(x, c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
  end subroutine

  ! Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.
  subroutine mie_coefficients_impl(x, m, a, b, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    complex(c_double), intent(inout) :: a(:)
    complex(c_double), intent(inout) :: b(:)
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: c_a(:)
    type(rm_mie_complex), allocatable :: c_b(:)
    integer(c_size_t) :: c_out
    allocate (c_a(max(size(a), 1)))
    allocate (c_b(max(size(b), 1)))
    c_out = 0
    status = int(rm_mie_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, kind=c_size_t), &
        c_b, size(b, kind=c_size_t), c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
    if (status == 0) a(:out) = cmplx(c_a(:out)%re, c_a(:out)%im, c_double)
    if (status == 0) b(:out) = cmplx(c_b(:out)%re, c_b(:out)%im, c_double)
  end subroutine

  ! Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.
  subroutine mie_coefficients_f32_impl(x, m, a, b, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    complex(c_float), intent(inout) :: a(:)
    complex(c_float), intent(inout) :: b(:)
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: c_a(:)
    type(rm_mie_complex_f32), allocatable :: c_b(:)
    integer(c_size_t) :: c_out
    allocate (c_a(max(size(a), 1)))
    allocate (c_b(max(size(b), 1)))
    c_out = 0
    status = int(rm_mie_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
    if (status == 0) a(:out) = cmplx(c_a(:out)%re, c_a(:out)%im, c_float)
    if (status == 0) b(:out) = cmplx(c_b(:out)%re, c_b(:out)%im, c_float)
  end subroutine

  ! Size parameter from radius, wavelength and medium index.
  subroutine mie_size_parameter_impl(radius, wavelength, n_medium, out, status, detail)
    real(c_double), intent(in) :: radius
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: n_medium
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_size_parameter(radius, wavelength, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Size parameter from radius, wavelength and medium index.
  subroutine mie_size_parameter_f32_impl(radius, wavelength, n_medium, out, status, detail)
    real(c_float), intent(in) :: radius
    real(c_float), intent(in) :: wavelength
    real(c_float), intent(in) :: n_medium
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_size_parameter_f32(radius, wavelength, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Relative refractive index of a particle in a medium.
  subroutine mie_relative_index_impl(m, n_medium, out, status, detail)
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: n_medium
    complex(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex) :: c_out
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_relative_index(rm_mie_complex(m%re, m%im), n_medium, c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_double)
  end subroutine

  ! Relative refractive index of a particle in a medium.
  subroutine mie_relative_index_f32_impl(m, n_medium, out, status, detail)
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: n_medium
    complex(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32) :: c_out
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_relative_index_f32(rm_mie_complex_f32(m%re, m%im), n_medium, c_out, &
        c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_float)
  end subroutine

  ! Cross section from an efficiency and a radius.
  subroutine mie_cross_section_impl(q, radius, out, status, detail)
    real(c_double), intent(in) :: q
    real(c_double), intent(in) :: radius
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_cross_section(q, radius, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Cross section from an efficiency and a radius.
  subroutine mie_cross_section_f32_impl(q, radius, out, status, detail)
    real(c_float), intent(in) :: q
    real(c_float), intent(in) :: radius
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_cross_section_f32(q, radius, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh scattering efficiency.
  subroutine mie_rayleigh_q_sca_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_sca(x, rm_mie_complex(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh scattering efficiency.
  subroutine mie_rayleigh_q_sca_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh absorption efficiency.
  subroutine mie_rayleigh_q_abs_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_abs(x, rm_mie_complex(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh absorption efficiency.
  subroutine mie_rayleigh_q_abs_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh extinction efficiency.
  subroutine mie_rayleigh_q_ext_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_ext(x, rm_mie_complex(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh extinction efficiency.
  subroutine mie_rayleigh_q_ext_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Extinction efficiency.
  subroutine mie_q_ext_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_ext(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Extinction efficiency.
  subroutine mie_q_ext_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Scattering efficiency.
  subroutine mie_q_sca_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_sca(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Scattering efficiency.
  subroutine mie_q_sca_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_sca_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Absorption efficiency.
  subroutine mie_q_abs_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_abs(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Absorption efficiency.
  subroutine mie_q_abs_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mean scattering cosine.
  subroutine mie_asymmetry_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_asymmetry(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mean scattering cosine.
  subroutine mie_asymmetry_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_asymmetry_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Radiation pressure efficiency.
  subroutine mie_q_pr_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_pr(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Radiation pressure efficiency.
  subroutine mie_q_pr_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_pr_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Backscattering efficiency.
  subroutine mie_q_back_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_back(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Backscattering efficiency.
  subroutine mie_q_back_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Perpendicular complex scattering amplitude at cosine `mu`.
  subroutine mie_amplitude_s1_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    complex(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex) :: c_out
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_amplitude_s1(x, rm_mie_complex(m%re, m%im), mu, work, n_work, c_out, &
        c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_double)
  end subroutine

  ! Perpendicular complex scattering amplitude at cosine `mu`.
  subroutine mie_amplitude_s1_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    complex(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex_f32) :: c_out
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_amplitude_s1_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, &
        c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_float)
  end subroutine

  ! Parallel complex scattering amplitude at cosine `mu`.
  subroutine mie_amplitude_s2_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    complex(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex) :: c_out
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_amplitude_s2(x, rm_mie_complex(m%re, m%im), mu, work, n_work, c_out, &
        c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_double)
  end subroutine

  ! Parallel complex scattering amplitude at cosine `mu`.
  subroutine mie_amplitude_s2_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    complex(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex_f32) :: c_out
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_amplitude_s2_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, &
        c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_float)
  end subroutine

  ! Mueller intensity element `S11` at cosine `mu`.
  subroutine mie_mueller_s11_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s11(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller intensity element `S11` at cosine `mu`.
  subroutine mie_mueller_s11_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s11_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S12` at cosine `mu`.
  subroutine mie_mueller_s12_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s12(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S12` at cosine `mu`.
  subroutine mie_mueller_s12_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s12_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S33` at cosine `mu`.
  subroutine mie_mueller_s33_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s33(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S33` at cosine `mu`.
  subroutine mie_mueller_s33_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s33_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S34` at cosine `mu`.
  subroutine mie_mueller_s34_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s34(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mueller element `S34` at cosine `mu`.
  subroutine mie_mueller_s34_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mueller_s34_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Phase function at cosine `mu`, with integral 1 over the sphere.
  subroutine mie_phase_function_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_phase_function(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Phase function at cosine `mu`, with integral 1 over the sphere.
  subroutine mie_phase_function_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_phase_function_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, n_work, &
        out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Degree of linear polarization, positive perpendicular to the scattering plane.
  subroutine mie_linear_polarization_impl(x, m, mu, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_linear_polarization(x, rm_mie_complex(m%re, m%im), mu, work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Degree of linear polarization, positive perpendicular to the scattering plane.
  subroutine mie_linear_polarization_f32_impl(x, m, mu, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_linear_polarization_f32(x, rm_mie_complex_f32(m%re, m%im), mu, work, &
        n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.
  subroutine mie_internal_coefficients_impl(x, m, a, b, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    complex(c_double), intent(inout) :: a(:)
    complex(c_double), intent(inout) :: b(:)
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: c_a(:)
    type(rm_mie_complex), allocatable :: c_b(:)
    integer(c_size_t) :: c_out
    allocate (c_a(max(size(a), 1)))
    allocate (c_b(max(size(b), 1)))
    c_out = 0
    status = int(rm_mie_internal_coefficients(x, rm_mie_complex(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
    if (status == 0) a(:out) = cmplx(c_a(:out)%re, c_a(:out)%im, c_double)
    if (status == 0) b(:out) = cmplx(c_b(:out)%re, c_b(:out)%im, c_double)
  end subroutine

  ! Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.
  subroutine mie_internal_coefficients_f32_impl(x, m, a, b, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    complex(c_float), intent(inout) :: a(:)
    complex(c_float), intent(inout) :: b(:)
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: c_a(:)
    type(rm_mie_complex_f32), allocatable :: c_b(:)
    integer(c_size_t) :: c_out
    allocate (c_a(max(size(a), 1)))
    allocate (c_b(max(size(b), 1)))
    c_out = 0
    status = int(rm_mie_internal_coefficients_f32(x, rm_mie_complex_f32(m%re, m%im), c_a, size(a, &
        kind=c_size_t), c_b, size(b, kind=c_size_t), c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = int(c_out)
    if (status == 0) a(:out) = cmplx(c_a(:out)%re, c_a(:out)%im, c_float)
    if (status == 0) b(:out) = cmplx(c_b(:out)%re, c_b(:out)%im, c_float)
  end subroutine

  ! Forward complex scattering amplitude.
  subroutine mie_forward_amplitude_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    complex(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex) :: c_out
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_forward_amplitude(x, rm_mie_complex(m%re, m%im), work, n_work, c_out, &
        c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_double)
  end subroutine

  ! Forward complex scattering amplitude.
  subroutine mie_forward_amplitude_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    complex(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex_f32) :: c_out
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_forward_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, &
        c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_float)
  end subroutine

  ! Backward complex scattering amplitude.
  subroutine mie_back_amplitude_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    complex(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex) :: c_out
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_back_amplitude(x, rm_mie_complex(m%re, m%im), work, n_work, c_out, &
        c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_double)
  end subroutine

  ! Backward complex scattering amplitude.
  subroutine mie_back_amplitude_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    complex(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    type(rm_mie_complex_f32) :: c_out
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    c_out%re = ieee_value(c_out%re, ieee_quiet_nan)
    c_out%im = c_out%re
    status = int(rm_mie_back_amplitude_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, &
        c_out, c_loc(info)))
    if (present(detail)) detail = info
    out = cmplx(c_out%re, c_out%im, c_float)
  end subroutine

  ! Extinction efficiency from the optical theorem.
  subroutine mie_q_ext_optical_theorem_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_ext_optical_theorem(x, rm_mie_complex(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Extinction efficiency from the optical theorem.
  subroutine mie_q_ext_optical_theorem_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_q_ext_optical_theorem_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Lidar ratio, extinction over backscatter.
  subroutine mie_lidar_ratio_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_lidar_ratio(x, rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Lidar ratio, extinction over backscatter.
  subroutine mie_lidar_ratio_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_lidar_ratio_f32(x, rm_mie_complex_f32(m%re, m%im), work, n_work, out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Single scattering albedo.
  subroutine mie_single_scattering_albedo_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_single_scattering_albedo(x, rm_mie_complex(m%re, m%im), work, n_work, &
        out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Single scattering albedo.
  subroutine mie_single_scattering_albedo_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(x, n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_single_scattering_albedo_f32(x, rm_mie_complex_f32(m%re, m%im), work, &
        n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Extinction efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_ext_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_anomalous_diffraction_q_ext(x, rm_mie_complex(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Extinction efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_ext_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_anomalous_diffraction_q_ext_f32(x, rm_mie_complex_f32(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Absorption efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_abs_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_anomalous_diffraction_q_abs(x, rm_mie_complex(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Absorption efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_abs_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_anomalous_diffraction_q_abs_f32(x, rm_mie_complex_f32(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean extinction efficiency over the sizes `xs`.
  subroutine mie_mean_q_ext_impl(xs, weights, m, out, status, detail)
    real(c_double), intent(in) :: xs(:)
    real(c_double), intent(in) :: weights(:)
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_ext(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean extinction efficiency over the sizes `xs`.
  subroutine mie_mean_q_ext_f32_impl(xs, weights, m, out, status, detail)
    real(c_float), intent(in) :: xs(:)
    real(c_float), intent(in) :: weights(:)
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_ext_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean scattering efficiency over the sizes `xs`.
  subroutine mie_mean_q_sca_impl(xs, weights, m, out, status, detail)
    real(c_double), intent(in) :: xs(:)
    real(c_double), intent(in) :: weights(:)
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_sca(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean scattering efficiency over the sizes `xs`.
  subroutine mie_mean_q_sca_f32_impl(xs, weights, m, out, status, detail)
    real(c_float), intent(in) :: xs(:)
    real(c_float), intent(in) :: weights(:)
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_sca_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean absorption efficiency over the sizes `xs`.
  subroutine mie_mean_q_abs_impl(xs, weights, m, out, status, detail)
    real(c_double), intent(in) :: xs(:)
    real(c_double), intent(in) :: weights(:)
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_abs(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Weighted mean absorption efficiency over the sizes `xs`.
  subroutine mie_mean_q_abs_f32_impl(xs, weights, m, out, status, detail)
    real(c_float), intent(in) :: xs(:)
    real(c_float), intent(in) :: weights(:)
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    type(rm_mie_complex_f32), allocatable :: work(:)
    integer(c_size_t) :: n_work
    integer(c_int32_t) :: ignored
    n_work = 0
    ignored = rm_mie_work_len_f32(maxval(xs), n_work, c_null_ptr)
    allocate (work(max(n_work, 1_c_size_t)))
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mean_q_abs_f32(xs, size(xs, kind=c_size_t), weights, size(weights, &
        kind=c_size_t), rm_mie_complex_f32(m%re, m%im), work, n_work, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.
  subroutine mie_henyey_greenstein_phase_impl(g, mu, out, status, detail)
    real(c_double), intent(in) :: g
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_henyey_greenstein_phase(g, mu, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.
  subroutine mie_henyey_greenstein_phase_f32_impl(g, mu, out, status, detail)
    real(c_float), intent(in) :: g
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_henyey_greenstein_phase_f32(g, mu, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.
  subroutine mie_henyey_greenstein_sample_impl(g, u, out, status, detail)
    real(c_double), intent(in) :: g
    real(c_double), intent(in) :: u
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_henyey_greenstein_sample(g, u, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.
  subroutine mie_henyey_greenstein_sample_f32_impl(g, u, out, status, detail)
    real(c_float), intent(in) :: g
    real(c_float), intent(in) :: u
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_henyey_greenstein_sample_f32(g, u, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh phase function at cosine `mu`.
  subroutine mie_rayleigh_phase_impl(mu, out, status, detail)
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_phase(mu, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh phase function at cosine `mu`.
  subroutine mie_rayleigh_phase_f32_impl(mu, out, status, detail)
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_phase_f32(mu, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh scattering cosine sampled from `u`.
  subroutine mie_rayleigh_phase_sample_impl(u, out, status, detail)
    real(c_double), intent(in) :: u
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_phase_sample(u, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh scattering cosine sampled from `u`.
  subroutine mie_rayleigh_phase_sample_f32_impl(u, out, status, detail)
    real(c_float), intent(in) :: u
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_phase_sample_f32(u, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Radius from size parameter, wavelength and medium index.
  subroutine mie_radius_from_size_parameter_impl(x, wavelength, n_medium, out, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: n_medium
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_radius_from_size_parameter(x, wavelength, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Radius from size parameter, wavelength and medium index.
  subroutine mie_radius_from_size_parameter_f32_impl(x, wavelength, n_medium, out, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: wavelength
    real(c_float), intent(in) :: n_medium
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_radius_from_size_parameter_f32(x, wavelength, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Wavelength from size parameter, radius and medium index.
  subroutine mie_wavelength_from_size_parameter_impl(x, radius, n_medium, out, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: radius
    real(c_double), intent(in) :: n_medium
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_wavelength_from_size_parameter(x, radius, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Wavelength from size parameter, radius and medium index.
  subroutine mie_wavelength_from_size_parameter_f32_impl(x, radius, n_medium, out, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: radius
    real(c_float), intent(in) :: n_medium
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_wavelength_from_size_parameter_f32(x, radius, n_medium, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Efficiency from a cross section and a radius.
  subroutine mie_efficiency_from_cross_section_impl(c, radius, out, status, detail)
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: radius
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_efficiency_from_cross_section(c, radius, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Efficiency from a cross section and a radius.
  subroutine mie_efficiency_from_cross_section_f32_impl(c, radius, out, status, detail)
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: radius
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_efficiency_from_cross_section_f32(c, radius, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mass extinction coefficient from efficiency, radius and density.
  subroutine mie_mass_extinction_coefficient_impl(q_ext, radius, density, out, status, detail)
    real(c_double), intent(in) :: q_ext
    real(c_double), intent(in) :: radius
    real(c_double), intent(in) :: density
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mass_extinction_coefficient(q_ext, radius, density, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Mass extinction coefficient from efficiency, radius and density.
  subroutine mie_mass_extinction_coefficient_f32_impl(q_ext, radius, density, out, status, detail)
    real(c_float), intent(in) :: q_ext
    real(c_float), intent(in) :: radius
    real(c_float), intent(in) :: density
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_mass_extinction_coefficient_f32(q_ext, radius, density, out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh backscattering efficiency.
  subroutine mie_rayleigh_q_back_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_back(x, rm_mie_complex(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh backscattering efficiency.
  subroutine mie_rayleigh_q_back_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_back_f32(x, rm_mie_complex_f32(m%re, m%im), out, c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh extinction efficiency with the second-order term.
  subroutine mie_rayleigh_q_ext_second_order_impl(x, m, out, status, detail)
    real(c_double), intent(in) :: x
    complex(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_ext_second_order(x, rm_mie_complex(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

  ! Rayleigh extinction efficiency with the second-order term.
  subroutine mie_rayleigh_q_ext_second_order_f32_impl(x, m, out, status, detail)
    real(c_float), intent(in) :: x
    complex(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer, intent(out) :: status
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    out = ieee_value(out, ieee_quiet_nan)
    status = int(rm_mie_rayleigh_q_ext_second_order_f32(x, rm_mie_complex_f32(m%re, m%im), out, &
        c_loc(info)))
    if (present(detail)) detail = info
  end subroutine

end module ricemath_mie

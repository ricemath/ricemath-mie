! Replays the reference results of the repository test cases, bit for bit.
! RICEMATH_MIE_RESULTS names the result files, separated by ':' (see README.md).
program test_replay
  use, intrinsic :: iso_c_binding
  use ricemath_mie
  implicit none
  integer, parameter :: line_len = 400000
  character(len=line_len), allocatable :: line, fields(:)
  character(len=4096) :: paths
  character(len=:), allocatable :: rest, got
  character(len=64) :: key
  real(c_double), allocatable :: args(:)
  type(rm_mie_error_detail) :: info
  integer :: status, unit, ios, rows, failures, colon, code

  allocate (line, fields(10))
  rows = 0
  failures = 0
  call get_environment_variable('RICEMATH_MIE_RESULTS', paths, status=ios)
  if (ios /= 0) error stop 'replay: set RICEMATH_MIE_RESULTS'
  rest = trim(paths)
  do while (len(rest) > 0)
    colon = index(rest, ':')
    if (colon == 0) colon = len(rest) + 1
    open (newunit=unit, file=rest(:colon - 1), status='old', action='read')
    rest = rest(min(colon + 1, len(rest) + 1):)
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:2) /= 'R' // achar(9)) cycle
      call replay_row()
    end do
    close (unit)
  end do
  print '(a, i0, a, i0, a)', 'replay: ', rows, ' cases, ', failures, ' failed'
  if (failures > 0 .or. rows == 0) error stop 'replay: failed'

contains

  ! Columns: R, precision, function, place, inputs, selection, status, results, field.
  subroutine replay_row()
    integer :: first, tab, i, n
    first = 1
    do i = 1, 9
      tab = index(line(first:), achar(9))
      if (tab == 0) tab = len_trim(line(first:)) + 1
      fields(i) = line(first:first + tab - 2)
      first = first + tab
    end do
    n = count_values(fields(5))
    if (allocated(args)) deallocate (args)
    allocate (args(n))
    call parse(fields(5), args)
    got = ''
    info = rm_mie_error_detail()
    rows = rows + 1
    key = trim(fields(3)) // ' ' // trim(fields(2))
    select case (key)
    case ('terms f64')
      call run_mie_terms()
    case ('terms f32')
      call run_mie_terms_f32()
    case ('work_len f64')
      call run_mie_work_len()
    case ('work_len f32')
      call run_mie_work_len_f32()
    case ('coefficients f64')
      call run_mie_coefficients()
    case ('coefficients f32')
      call run_mie_coefficients_f32()
    case ('size_parameter f64')
      call run_mie_size_parameter()
    case ('size_parameter f32')
      call run_mie_size_parameter_f32()
    case ('relative_index f64')
      call run_mie_relative_index()
    case ('relative_index f32')
      call run_mie_relative_index_f32()
    case ('cross_section f64')
      call run_mie_cross_section()
    case ('cross_section f32')
      call run_mie_cross_section_f32()
    case ('rayleigh_q_sca f64')
      call run_mie_rayleigh_q_sca()
    case ('rayleigh_q_sca f32')
      call run_mie_rayleigh_q_sca_f32()
    case ('rayleigh_q_abs f64')
      call run_mie_rayleigh_q_abs()
    case ('rayleigh_q_abs f32')
      call run_mie_rayleigh_q_abs_f32()
    case ('rayleigh_q_ext f64')
      call run_mie_rayleigh_q_ext()
    case ('rayleigh_q_ext f32')
      call run_mie_rayleigh_q_ext_f32()
    case ('q_ext f64')
      call run_mie_q_ext()
    case ('q_ext f32')
      call run_mie_q_ext_f32()
    case ('q_sca f64')
      call run_mie_q_sca()
    case ('q_sca f32')
      call run_mie_q_sca_f32()
    case ('q_abs f64')
      call run_mie_q_abs()
    case ('q_abs f32')
      call run_mie_q_abs_f32()
    case ('asymmetry f64')
      call run_mie_asymmetry()
    case ('asymmetry f32')
      call run_mie_asymmetry_f32()
    case ('q_pr f64')
      call run_mie_q_pr()
    case ('q_pr f32')
      call run_mie_q_pr_f32()
    case ('q_back f64')
      call run_mie_q_back()
    case ('q_back f32')
      call run_mie_q_back_f32()
    case ('amplitude_s1 f64')
      call run_mie_amplitude_s1()
    case ('amplitude_s1 f32')
      call run_mie_amplitude_s1_f32()
    case ('amplitude_s2 f64')
      call run_mie_amplitude_s2()
    case ('amplitude_s2 f32')
      call run_mie_amplitude_s2_f32()
    case ('mueller_s11 f64')
      call run_mie_mueller_s11()
    case ('mueller_s11 f32')
      call run_mie_mueller_s11_f32()
    case ('mueller_s12 f64')
      call run_mie_mueller_s12()
    case ('mueller_s12 f32')
      call run_mie_mueller_s12_f32()
    case ('mueller_s33 f64')
      call run_mie_mueller_s33()
    case ('mueller_s33 f32')
      call run_mie_mueller_s33_f32()
    case ('mueller_s34 f64')
      call run_mie_mueller_s34()
    case ('mueller_s34 f32')
      call run_mie_mueller_s34_f32()
    case ('phase_function f64')
      call run_mie_phase_function()
    case ('phase_function f32')
      call run_mie_phase_function_f32()
    case ('linear_polarization f64')
      call run_mie_linear_polarization()
    case ('linear_polarization f32')
      call run_mie_linear_polarization_f32()
    case ('internal_coefficients f64')
      call run_mie_internal_coefficients()
    case ('internal_coefficients f32')
      call run_mie_internal_coefficients_f32()
    case ('forward_amplitude f64')
      call run_mie_forward_amplitude()
    case ('forward_amplitude f32')
      call run_mie_forward_amplitude_f32()
    case ('back_amplitude f64')
      call run_mie_back_amplitude()
    case ('back_amplitude f32')
      call run_mie_back_amplitude_f32()
    case ('q_ext_optical_theorem f64')
      call run_mie_q_ext_optical_theorem()
    case ('q_ext_optical_theorem f32')
      call run_mie_q_ext_optical_theorem_f32()
    case ('lidar_ratio f64')
      call run_mie_lidar_ratio()
    case ('lidar_ratio f32')
      call run_mie_lidar_ratio_f32()
    case ('single_scattering_albedo f64')
      call run_mie_single_scattering_albedo()
    case ('single_scattering_albedo f32')
      call run_mie_single_scattering_albedo_f32()
    case ('anomalous_diffraction_q_ext f64')
      call run_mie_anomalous_diffraction_q_ext()
    case ('anomalous_diffraction_q_ext f32')
      call run_mie_anomalous_diffraction_q_ext_f32()
    case ('anomalous_diffraction_q_abs f64')
      call run_mie_anomalous_diffraction_q_abs()
    case ('anomalous_diffraction_q_abs f32')
      call run_mie_anomalous_diffraction_q_abs_f32()
    case ('mean_q_ext f64')
      call run_mie_mean_q_ext()
    case ('mean_q_ext f32')
      call run_mie_mean_q_ext_f32()
    case ('mean_q_sca f64')
      call run_mie_mean_q_sca()
    case ('mean_q_sca f32')
      call run_mie_mean_q_sca_f32()
    case ('mean_q_abs f64')
      call run_mie_mean_q_abs()
    case ('mean_q_abs f32')
      call run_mie_mean_q_abs_f32()
    case ('henyey_greenstein_phase f64')
      call run_mie_henyey_greenstein_phase()
    case ('henyey_greenstein_phase f32')
      call run_mie_henyey_greenstein_phase_f32()
    case ('henyey_greenstein_sample f64')
      call run_mie_henyey_greenstein_sample()
    case ('henyey_greenstein_sample f32')
      call run_mie_henyey_greenstein_sample_f32()
    case ('rayleigh_phase f64')
      call run_mie_rayleigh_phase()
    case ('rayleigh_phase f32')
      call run_mie_rayleigh_phase_f32()
    case ('rayleigh_phase_sample f64')
      call run_mie_rayleigh_phase_sample()
    case ('rayleigh_phase_sample f32')
      call run_mie_rayleigh_phase_sample_f32()
    case ('radius_from_size_parameter f64')
      call run_mie_radius_from_size_parameter()
    case ('radius_from_size_parameter f32')
      call run_mie_radius_from_size_parameter_f32()
    case ('wavelength_from_size_parameter f64')
      call run_mie_wavelength_from_size_parameter()
    case ('wavelength_from_size_parameter f32')
      call run_mie_wavelength_from_size_parameter_f32()
    case ('efficiency_from_cross_section f64')
      call run_mie_efficiency_from_cross_section()
    case ('efficiency_from_cross_section f32')
      call run_mie_efficiency_from_cross_section_f32()
    case ('mass_extinction_coefficient f64')
      call run_mie_mass_extinction_coefficient()
    case ('mass_extinction_coefficient f32')
      call run_mie_mass_extinction_coefficient_f32()
    case ('rayleigh_q_back f64')
      call run_mie_rayleigh_q_back()
    case ('rayleigh_q_back f32')
      call run_mie_rayleigh_q_back_f32()
    case ('rayleigh_q_ext_second_order f64')
      call run_mie_rayleigh_q_ext_second_order()
    case ('rayleigh_q_ext_second_order f32')
      call run_mie_rayleigh_q_ext_second_order_f32()
    case default
      status = -1
    end select
    read (fields(7), *) code
    ! The reference cases number the arguments of the mean functions without the array
    ! lengths that the C header has, so only the kind and the field are compared there.
    if (key(1:5) == 'mean_') then
      code = mie_error_kind(code)
      status = mie_error_kind(status)
    end if
    if (status /= code) then
      call complain('status')
    else if (status /= 0) then
      if (trim(fields(9)) /= '-' .and. mie_error_field(info) /= trim(fields(9))) call complain('field')
    else
      if (trim(fields(6)) /= '-') call select_term()
      if (got /= trim(fields(8))) call complain('result')
    end if
  end subroutine

  subroutine complain(what)
    character(len=*), intent(in) :: what
    failures = failures + 1
    if (failures <= 20) print '(5a)', 'FAILED ', what, ': ', trim(key), ' ' // trim(fields(4))
  end subroutine

  ! Keeps the count, then one term of a or b, named "n:part" in the selection column.
  subroutine select_term()
    integer :: colon_at, n, terms, offset
    colon_at = index(fields(6), ':')
    read (fields(6)(:colon_at - 1), *) n
    terms = (len(got) + 1 - 17) / 68
    offset = 1 + 2 * (n - 1)
    if (fields(6)(colon_at + 1:colon_at + 1) == 'b') offset = offset + 2 * terms
    got = got(1:17) // got(17 * offset + 1:17 * offset + 33)
  end subroutine

  integer function count_values(text)
    character(len=*), intent(in) :: text
    integer :: i
    count_values = 0
    if (trim(text) == '-' .or. len_trim(text) == 0) return
    count_values = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ',') count_values = count_values + 1
    end do
  end function

  ! Values are the 16 hex digits of each f64, separated by commas.
  subroutine parse(text, values)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: values(:)
    integer(c_int64_t) :: bits
    integer :: i
    do i = 1, size(values)
      read (text(17 * i - 16:17 * i - 1), '(z16)') bits
      values(i) = transfer(bits, values(i))
    end do
  end subroutine

  subroutine put(values)
    real(c_double), intent(in) :: values(:)
    character(len=17 * size(values)) :: text
    character(len=*), parameter :: digits = '0123456789abcdef'
    integer(c_int64_t) :: bits
    integer :: i, k, d
    if (status /= 0) return
    do i = 1, size(values)
      bits = transfer(values(i), bits)
      do k = 1, 16
        d = int(ibits(bits, 64 - 4 * k, 4)) + 1
        text(17 * (i - 1) + k:17 * (i - 1) + k) = digits(d:d)
      end do
      text(17 * i:17 * i) = ','
    end do
    got = text(:len(text) - 1)
  end subroutine

  subroutine put_terms(n, a, b)
    real(c_double), intent(in) :: n
    complex(c_double), intent(in) :: a(:), b(:)
    real(c_double) :: values(1 + 2 * (size(a) + size(b)))
    integer :: i
    values(1) = n
    do i = 1, size(a)
      values(2 * i) = a(i)%re
      values(2 * i + 1) = a(i)%im
      values(2 * size(a) + 2 * i) = b(i)%re
      values(2 * size(a) + 2 * i + 1) = b(i)%im
    end do
    call put(values)
  end subroutine

  ! Array length for the coefficients; 0 when x is rejected.
  integer function n_terms(x, single)
    real(c_double), intent(in) :: x
    logical, intent(in) :: single
    integer :: ignored
    n_terms = 0
    if (single) then
      call mie_terms(real(x, c_float), n_terms, ignored)
    else
      call mie_terms(x, n_terms, ignored)
    end if
  end function

  subroutine run_mie_terms()
    real(c_double) :: x
    integer :: out
    x = real(args(1), c_double)
    call mie_terms(x, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_terms_f32()
    real(c_float) :: x
    integer :: out
    x = real(args(1), c_float)
    call mie_terms(x, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_work_len()
    real(c_double) :: x
    integer :: out
    x = real(args(1), c_double)
    call mie_work_len(x, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_work_len_f32()
    real(c_float) :: x
    integer :: out
    x = real(args(1), c_float)
    call mie_work_len(x, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_coefficients()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double), allocatable :: a(:)
    complex(c_double), allocatable :: b(:)
    integer :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    allocate (a(n_terms(args(1), .false.)), source=(0.0_c_double, 0.0_c_double))
    allocate (b(n_terms(args(1), .false.)), source=(0.0_c_double, 0.0_c_double))
    call mie_coefficients(x, m, a, b, out, status, info)
    if (status == 0) call put_terms(real(out, c_double), cmplx(a(:out), kind=c_double), &
        cmplx(b(:out), kind=c_double))
  end subroutine
  subroutine run_mie_coefficients_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float), allocatable :: a(:)
    complex(c_float), allocatable :: b(:)
    integer :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    allocate (a(n_terms(args(1), .true.)), source=(0.0_c_float, 0.0_c_float))
    allocate (b(n_terms(args(1), .true.)), source=(0.0_c_float, 0.0_c_float))
    call mie_coefficients(x, m, a, b, out, status, info)
    if (status == 0) call put_terms(real(out, c_double), cmplx(a(:out), kind=c_double), &
        cmplx(b(:out), kind=c_double))
  end subroutine
  subroutine run_mie_size_parameter()
    real(c_double) :: radius
    real(c_double) :: wavelength
    real(c_double) :: n_medium
    real(c_double) :: out
    radius = real(args(1), c_double)
    wavelength = real(args(2), c_double)
    n_medium = real(args(3), c_double)
    call mie_size_parameter(radius, wavelength, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_size_parameter_f32()
    real(c_float) :: radius
    real(c_float) :: wavelength
    real(c_float) :: n_medium
    real(c_float) :: out
    radius = real(args(1), c_float)
    wavelength = real(args(2), c_float)
    n_medium = real(args(3), c_float)
    call mie_size_parameter(radius, wavelength, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_relative_index()
    complex(c_double) :: m
    real(c_double) :: n_medium
    complex(c_double) :: out
    m = cmplx(args(1), args(2), c_double)
    n_medium = real(args(3), c_double)
    call mie_relative_index(m, n_medium, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_relative_index_f32()
    complex(c_float) :: m
    real(c_float) :: n_medium
    complex(c_float) :: out
    m = cmplx(args(1), args(2), c_float)
    n_medium = real(args(3), c_float)
    call mie_relative_index(m, n_medium, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_cross_section()
    real(c_double) :: q
    real(c_double) :: radius
    real(c_double) :: out
    q = real(args(1), c_double)
    radius = real(args(2), c_double)
    call mie_cross_section(q, radius, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_cross_section_f32()
    real(c_float) :: q
    real(c_float) :: radius
    real(c_float) :: out
    q = real(args(1), c_float)
    radius = real(args(2), c_float)
    call mie_cross_section(q, radius, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_sca()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_rayleigh_q_sca(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_sca_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_rayleigh_q_sca(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_rayleigh_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_rayleigh_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_rayleigh_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_rayleigh_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_sca()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_sca(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_sca_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_sca(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_asymmetry()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_asymmetry(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_asymmetry_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_asymmetry(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_pr()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_pr(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_pr_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_pr(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_back()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_back(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_back_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_back(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_amplitude_s1()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    complex(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_amplitude_s1(x, m, mu, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_amplitude_s1_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    complex(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_amplitude_s1(x, m, mu, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_amplitude_s2()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    complex(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_amplitude_s2(x, m, mu, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_amplitude_s2_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    complex(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_amplitude_s2(x, m, mu, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_mueller_s11()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_mueller_s11(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s11_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_mueller_s11(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s12()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_mueller_s12(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s12_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_mueller_s12(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s33()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_mueller_s33(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s33_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_mueller_s33(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s34()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_mueller_s34(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mueller_s34_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_mueller_s34(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_phase_function()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_phase_function(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_phase_function_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_phase_function(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_linear_polarization()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: mu
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    mu = real(args(4), c_double)
    call mie_linear_polarization(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_linear_polarization_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: mu
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    mu = real(args(4), c_float)
    call mie_linear_polarization(x, m, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_internal_coefficients()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double), allocatable :: a(:)
    complex(c_double), allocatable :: b(:)
    integer :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    allocate (a(n_terms(args(1), .false.)), source=(0.0_c_double, 0.0_c_double))
    allocate (b(n_terms(args(1), .false.)), source=(0.0_c_double, 0.0_c_double))
    call mie_internal_coefficients(x, m, a, b, out, status, info)
    if (status == 0) call put_terms(real(out, c_double), cmplx(a(:out), kind=c_double), &
        cmplx(b(:out), kind=c_double))
  end subroutine
  subroutine run_mie_internal_coefficients_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float), allocatable :: a(:)
    complex(c_float), allocatable :: b(:)
    integer :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    allocate (a(n_terms(args(1), .true.)), source=(0.0_c_float, 0.0_c_float))
    allocate (b(n_terms(args(1), .true.)), source=(0.0_c_float, 0.0_c_float))
    call mie_internal_coefficients(x, m, a, b, out, status, info)
    if (status == 0) call put_terms(real(out, c_double), cmplx(a(:out), kind=c_double), &
        cmplx(b(:out), kind=c_double))
  end subroutine
  subroutine run_mie_forward_amplitude()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_forward_amplitude(x, m, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_forward_amplitude_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_forward_amplitude(x, m, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_back_amplitude()
    real(c_double) :: x
    complex(c_double) :: m
    complex(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_back_amplitude(x, m, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_back_amplitude_f32()
    real(c_float) :: x
    complex(c_float) :: m
    complex(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_back_amplitude(x, m, out, status, info)
    call put([real(out%re, c_double), real(out%im, c_double)])
  end subroutine
  subroutine run_mie_q_ext_optical_theorem()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_q_ext_optical_theorem(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_q_ext_optical_theorem_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_q_ext_optical_theorem(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_lidar_ratio()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_lidar_ratio(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_lidar_ratio_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_lidar_ratio(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_single_scattering_albedo()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_single_scattering_albedo(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_single_scattering_albedo_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_single_scattering_albedo(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_anomalous_diffraction_q_ext()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_anomalous_diffraction_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_anomalous_diffraction_q_ext_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_anomalous_diffraction_q_ext(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_anomalous_diffraction_q_abs()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_anomalous_diffraction_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_anomalous_diffraction_q_abs_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_anomalous_diffraction_q_abs(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_ext()
    real(c_double), allocatable :: xs(:)
    real(c_double), allocatable :: weights(:)
    complex(c_double) :: m
    real(c_double) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_double)
    weights = real(args(4 + int(args(3)):size(args)), c_double)
    m = cmplx(args(1), args(2), c_double)
    call mie_mean_q_ext(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_ext_f32()
    real(c_float), allocatable :: xs(:)
    real(c_float), allocatable :: weights(:)
    complex(c_float) :: m
    real(c_float) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_float)
    weights = real(args(4 + int(args(3)):size(args)), c_float)
    m = cmplx(args(1), args(2), c_float)
    call mie_mean_q_ext(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_sca()
    real(c_double), allocatable :: xs(:)
    real(c_double), allocatable :: weights(:)
    complex(c_double) :: m
    real(c_double) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_double)
    weights = real(args(4 + int(args(3)):size(args)), c_double)
    m = cmplx(args(1), args(2), c_double)
    call mie_mean_q_sca(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_sca_f32()
    real(c_float), allocatable :: xs(:)
    real(c_float), allocatable :: weights(:)
    complex(c_float) :: m
    real(c_float) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_float)
    weights = real(args(4 + int(args(3)):size(args)), c_float)
    m = cmplx(args(1), args(2), c_float)
    call mie_mean_q_sca(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_abs()
    real(c_double), allocatable :: xs(:)
    real(c_double), allocatable :: weights(:)
    complex(c_double) :: m
    real(c_double) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_double)
    weights = real(args(4 + int(args(3)):size(args)), c_double)
    m = cmplx(args(1), args(2), c_double)
    call mie_mean_q_abs(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mean_q_abs_f32()
    real(c_float), allocatable :: xs(:)
    real(c_float), allocatable :: weights(:)
    complex(c_float) :: m
    real(c_float) :: out
    xs = real(args(4:4 + int(args(3)) - 1), c_float)
    weights = real(args(4 + int(args(3)):size(args)), c_float)
    m = cmplx(args(1), args(2), c_float)
    call mie_mean_q_abs(xs, weights, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_henyey_greenstein_phase()
    real(c_double) :: g
    real(c_double) :: mu
    real(c_double) :: out
    g = real(args(1), c_double)
    mu = real(args(2), c_double)
    call mie_henyey_greenstein_phase(g, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_henyey_greenstein_phase_f32()
    real(c_float) :: g
    real(c_float) :: mu
    real(c_float) :: out
    g = real(args(1), c_float)
    mu = real(args(2), c_float)
    call mie_henyey_greenstein_phase(g, mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_henyey_greenstein_sample()
    real(c_double) :: g
    real(c_double) :: u
    real(c_double) :: out
    g = real(args(1), c_double)
    u = real(args(2), c_double)
    call mie_henyey_greenstein_sample(g, u, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_henyey_greenstein_sample_f32()
    real(c_float) :: g
    real(c_float) :: u
    real(c_float) :: out
    g = real(args(1), c_float)
    u = real(args(2), c_float)
    call mie_henyey_greenstein_sample(g, u, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_phase()
    real(c_double) :: mu
    real(c_double) :: out
    mu = real(args(1), c_double)
    call mie_rayleigh_phase(mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_phase_f32()
    real(c_float) :: mu
    real(c_float) :: out
    mu = real(args(1), c_float)
    call mie_rayleigh_phase(mu, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_phase_sample()
    real(c_double) :: u
    real(c_double) :: out
    u = real(args(1), c_double)
    call mie_rayleigh_phase_sample(u, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_phase_sample_f32()
    real(c_float) :: u
    real(c_float) :: out
    u = real(args(1), c_float)
    call mie_rayleigh_phase_sample(u, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_radius_from_size_parameter()
    real(c_double) :: x
    real(c_double) :: wavelength
    real(c_double) :: n_medium
    real(c_double) :: out
    x = real(args(1), c_double)
    wavelength = real(args(2), c_double)
    n_medium = real(args(3), c_double)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_radius_from_size_parameter_f32()
    real(c_float) :: x
    real(c_float) :: wavelength
    real(c_float) :: n_medium
    real(c_float) :: out
    x = real(args(1), c_float)
    wavelength = real(args(2), c_float)
    n_medium = real(args(3), c_float)
    call mie_radius_from_size_parameter(x, wavelength, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_wavelength_from_size_parameter()
    real(c_double) :: x
    real(c_double) :: radius
    real(c_double) :: n_medium
    real(c_double) :: out
    x = real(args(1), c_double)
    radius = real(args(2), c_double)
    n_medium = real(args(3), c_double)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_wavelength_from_size_parameter_f32()
    real(c_float) :: x
    real(c_float) :: radius
    real(c_float) :: n_medium
    real(c_float) :: out
    x = real(args(1), c_float)
    radius = real(args(2), c_float)
    n_medium = real(args(3), c_float)
    call mie_wavelength_from_size_parameter(x, radius, n_medium, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_efficiency_from_cross_section()
    real(c_double) :: c
    real(c_double) :: radius
    real(c_double) :: out
    c = real(args(1), c_double)
    radius = real(args(2), c_double)
    call mie_efficiency_from_cross_section(c, radius, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_efficiency_from_cross_section_f32()
    real(c_float) :: c
    real(c_float) :: radius
    real(c_float) :: out
    c = real(args(1), c_float)
    radius = real(args(2), c_float)
    call mie_efficiency_from_cross_section(c, radius, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mass_extinction_coefficient()
    real(c_double) :: q_ext
    real(c_double) :: radius
    real(c_double) :: density
    real(c_double) :: out
    q_ext = real(args(1), c_double)
    radius = real(args(2), c_double)
    density = real(args(3), c_double)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_mass_extinction_coefficient_f32()
    real(c_float) :: q_ext
    real(c_float) :: radius
    real(c_float) :: density
    real(c_float) :: out
    q_ext = real(args(1), c_float)
    radius = real(args(2), c_float)
    density = real(args(3), c_float)
    call mie_mass_extinction_coefficient(q_ext, radius, density, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_back()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_rayleigh_q_back(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_back_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_rayleigh_q_back(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_ext_second_order()
    real(c_double) :: x
    complex(c_double) :: m
    real(c_double) :: out
    x = real(args(1), c_double)
    m = cmplx(args(2), args(3), c_double)
    call mie_rayleigh_q_ext_second_order(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
  subroutine run_mie_rayleigh_q_ext_second_order_f32()
    real(c_float) :: x
    complex(c_float) :: m
    real(c_float) :: out
    x = real(args(1), c_float)
    m = cmplx(args(2), args(3), c_float)
    call mie_rayleigh_q_ext_second_order(x, m, out, status, info)
    call put([real(out, c_double)])
  end subroutine
end program test_replay

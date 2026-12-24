! Measured inputs and results for the plain functions of ricemath_mie: same-name generic
! interfaces that add to the plain ones. A plain call does not change. Each call goes to a
! _propagate function of the C library, which computes the value, the standard deviation,
! the full gradient and the note of each output. The inputs are in plain argument order.
module ricemath_mie_uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_mie_c
  use ricemath_mie
  implicit none
  private

  ! A measured input. A std_dev of 0 means the input is exact.
  type, public :: mie_measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type

  ! A measured complex input.
  type, public :: mie_measured_complex
    type(mie_measured) :: re, im
  end type

  ! One output: value, standard deviation, the full gradient (one entry for each input, also for
  ! exact inputs) and a note. available is .false. when the output has no value (its value and
  ! std_dev are NaN). Look at note after status 0: mie_note_text(note) gives the text.
  type, public :: mie_result
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer :: note = 0
    logical :: available = .false.
    real(c_double), allocatable :: grad(:)
  end type

  ! A complex output.
  type, public :: mie_complex_result
    type(mie_result) :: re, im
  end type

  integer, parameter, public :: mie_bad_std_dev = 6
  integer, parameter, public :: mie_bad_correlation = 7
  integer, parameter, public :: mie_unavailable = 8
  integer, parameter, public :: mie_note_near_limit = 1
  integer, parameter, public :: mie_note_unavailable = 2

  public :: mie_note_text, mie_note_kind

  abstract interface
    function propagate_fn(values, std_devs, correlation, out_value, out_std_dev, out_note, &
        out_grad, detail) result(code) bind(c)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
  end interface

  interface
    function rm_mie_note_text(note) result(r) bind(c, name="rm_mie_note_text")
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: r
    end function

    function rm_mie_anomalous_diffraction_q_ext_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_anomalous_diffraction_q_ext_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_anomalous_diffraction_q_abs_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_anomalous_diffraction_q_abs_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_phase_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_henyey_greenstein_phase_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_sample_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_henyey_greenstein_sample_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_phase_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase_sample_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_phase_sample_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_size_parameter_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_size_parameter_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_relative_index_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_relative_index_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_cross_section_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_cross_section_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_radius_from_size_parameter_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_radius_from_size_parameter_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_wavelength_from_size_parameter_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_wavelength_from_size_parameter_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_efficiency_from_cross_section_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_efficiency_from_cross_section_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mass_extinction_coefficient_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_mass_extinction_coefficient_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_sca_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_q_sca_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_abs_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_q_abs_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_q_ext_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_back_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_q_back_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext_second_order_propagate(values, std_devs, correlation, out_value, out_std_dev, &
        out_note, out_grad, detail) result(code) bind(c, name="rm_mie_rayleigh_q_ext_second_order_propagate")
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
  end interface

  public :: mie_anomalous_diffraction_q_ext
  interface mie_anomalous_diffraction_q_ext
    module procedure mie_anomalous_diffraction_q_ext_u
  end interface
  public :: mie_anomalous_diffraction_q_abs
  interface mie_anomalous_diffraction_q_abs
    module procedure mie_anomalous_diffraction_q_abs_u
  end interface
  public :: mie_henyey_greenstein_phase
  interface mie_henyey_greenstein_phase
    module procedure mie_henyey_greenstein_phase_u
  end interface
  public :: mie_henyey_greenstein_sample
  interface mie_henyey_greenstein_sample
    module procedure mie_henyey_greenstein_sample_u
  end interface
  public :: mie_rayleigh_phase
  interface mie_rayleigh_phase
    module procedure mie_rayleigh_phase_u
  end interface
  public :: mie_rayleigh_phase_sample
  interface mie_rayleigh_phase_sample
    module procedure mie_rayleigh_phase_sample_u
  end interface
  public :: mie_size_parameter
  interface mie_size_parameter
    module procedure mie_size_parameter_u
  end interface
  public :: mie_relative_index
  interface mie_relative_index
    module procedure mie_relative_index_u
  end interface
  public :: mie_cross_section
  interface mie_cross_section
    module procedure mie_cross_section_u
  end interface
  public :: mie_radius_from_size_parameter
  interface mie_radius_from_size_parameter
    module procedure mie_radius_from_size_parameter_u
  end interface
  public :: mie_wavelength_from_size_parameter
  interface mie_wavelength_from_size_parameter
    module procedure mie_wavelength_from_size_parameter_u
  end interface
  public :: mie_efficiency_from_cross_section
  interface mie_efficiency_from_cross_section
    module procedure mie_efficiency_from_cross_section_u
  end interface
  public :: mie_mass_extinction_coefficient
  interface mie_mass_extinction_coefficient
    module procedure mie_mass_extinction_coefficient_u
  end interface
  public :: mie_rayleigh_q_sca
  interface mie_rayleigh_q_sca
    module procedure mie_rayleigh_q_sca_u
  end interface
  public :: mie_rayleigh_q_abs
  interface mie_rayleigh_q_abs
    module procedure mie_rayleigh_q_abs_u
  end interface
  public :: mie_rayleigh_q_ext
  interface mie_rayleigh_q_ext
    module procedure mie_rayleigh_q_ext_u
  end interface
  public :: mie_rayleigh_q_back
  interface mie_rayleigh_q_back
    module procedure mie_rayleigh_q_back_u
  end interface
  public :: mie_rayleigh_q_ext_second_order
  interface mie_rayleigh_q_ext_second_order
    module procedure mie_rayleigh_q_ext_second_order_u
  end interface

contains

  ! The text of a note, such as "near_limit: x". Empty when there is nothing to report.
  function mie_note_text(note) result(text)
    integer, intent(in) :: note
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    type(c_ptr) :: p
    integer :: n
    text = ""
    if (note == 0) return
    p = rm_mie_note_text(int(note, c_int32_t))
    if (.not. c_associated(p)) return
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    text = repeat(" ", n)
    do n = 1, len(text)
      text(n:n) = chars(n)
    end do
  end function

  ! The kind of a note: 0 nothing, 1 near_limit, 2 unavailable.
  pure function mie_note_kind(note) result(kind)
    integer, intent(in) :: note
    integer :: kind
    kind = iand(note, 255)
  end function

  subroutine fill(res, value, std_dev, note, grad)
    type(mie_result), intent(out) :: res
    real(c_double), intent(in) :: value, std_dev, grad(:)
    integer(c_int32_t), intent(in) :: note
    res%value = value
    res%std_dev = std_dev
    res%note = int(note)
    res%available = iand(int(note), 255) /= mie_note_unavailable
    res%grad = grad
  end subroutine

  ! Runs one propagate function. The C library wants a row-major correlation matrix.
  subroutine run(fn, inputs, ov, os, on, og, status, correlation, detail)
    procedure(propagate_fn) :: fn
    type(mie_measured), intent(in) :: inputs(:)
    real(c_double), intent(out) :: ov(:), os(:), og(:)
    integer(c_int32_t), intent(out) :: on(:)
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    type(rm_mie_error_detail), target :: info
    real(c_double), allocatable, target :: ct(:, :)
    real(c_double) :: vals(size(inputs)), sds(size(inputs))
    integer :: n
    n = size(inputs)
    vals = inputs%value
    sds = inputs%std_dev
    ov = ieee_value(1.0_c_double, ieee_quiet_nan)
    os = ov
    og = ov
    on = 0
    if (present(correlation)) then
      if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then
        status = mie_bad_correlation + 256 * 3
        if (present(detail)) detail = info
        return
      end if
      ct = transpose(correlation)
      status = int(fn(vals, sds, c_loc(ct), ov, os, on, og, c_loc(info)))
    else
      status = int(fn(vals, sds, c_null_ptr, ov, os, on, og, c_loc(info)))
    end if
    if (present(detail)) detail = info
  end subroutine

  subroutine run_real(fn, inputs, out, status, correlation, detail)
    procedure(propagate_fn) :: fn
    type(mie_measured), intent(in) :: inputs(:)
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    real(c_double) :: ov(1), os(1), og(size(inputs))
    integer(c_int32_t) :: on(1)
    call run(fn, inputs, ov, os, on, og, status, correlation, detail)
    call fill(out, ov(1), os(1), on(1), og)
    if (status /= 0) out%available = .false.
  end subroutine

  subroutine run_complex(fn, inputs, out, status, correlation, detail)
    procedure(propagate_fn) :: fn
    type(mie_measured), intent(in) :: inputs(:)
    type(mie_complex_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    integer :: n
    real(c_double) :: ov(2), os(2), og(2 * size(inputs))
    integer(c_int32_t) :: on(2)
    n = size(inputs)
    call run(fn, inputs, ov, os, on, og, status, correlation, detail)
    call fill(out%re, ov(1), os(1), on(1), og(1:n))
    call fill(out%im, ov(2), os(2), on(2), og(n + 1:2 * n))
    if (status /= 0) then
      out%re%available = .false.
      out%im%available = .false.
    end if
  end subroutine

  ! Extinction efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_ext_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_anomalous_diffraction_q_ext_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Absorption efficiency in the anomalous diffraction approximation.
  subroutine mie_anomalous_diffraction_q_abs_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_anomalous_diffraction_q_abs_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Henyey-Greenstein phase function.
  subroutine mie_henyey_greenstein_phase_u(g, mu, out, status, correlation, detail)
    type(mie_measured), intent(in) :: g
    type(mie_measured), intent(in) :: mu
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_henyey_greenstein_phase_propagate, [g, mu], out, status, correlation, detail)
  end subroutine

  ! Henyey-Greenstein scattering cosine for a uniform deviate.
  subroutine mie_henyey_greenstein_sample_u(g, u, out, status, correlation, detail)
    type(mie_measured), intent(in) :: g
    type(mie_measured), intent(in) :: u
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_henyey_greenstein_sample_propagate, [g, u], out, status, correlation, detail)
  end subroutine

  ! Rayleigh phase function.
  subroutine mie_rayleigh_phase_u(mu, out, status, correlation, detail)
    type(mie_measured), intent(in) :: mu
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_phase_propagate, [mu], out, status, correlation, detail)
  end subroutine

  ! Rayleigh scattering cosine for a uniform deviate.
  subroutine mie_rayleigh_phase_sample_u(u, out, status, correlation, detail)
    type(mie_measured), intent(in) :: u
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_phase_sample_propagate, [u], out, status, correlation, detail)
  end subroutine

  ! Size parameter from radius, wavelength and medium index.
  subroutine mie_size_parameter_u(radius, wavelength, n_medium, out, status, correlation, detail)
    type(mie_measured), intent(in) :: radius
    type(mie_measured), intent(in) :: wavelength
    type(mie_measured), intent(in) :: n_medium
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_size_parameter_propagate, [radius, wavelength, n_medium], out, status, correlation, detail)
  end subroutine

  ! Relative refractive index of a particle in a medium.
  subroutine mie_relative_index_u(m, n_medium, out, status, correlation, detail)
    type(mie_measured_complex), intent(in) :: m
    type(mie_measured), intent(in) :: n_medium
    type(mie_complex_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_complex(rm_mie_relative_index_propagate, [m%re, m%im, n_medium], out, status, correlation, detail)
  end subroutine

  ! Cross section from an efficiency and a radius.
  subroutine mie_cross_section_u(q, radius, out, status, correlation, detail)
    type(mie_measured), intent(in) :: q
    type(mie_measured), intent(in) :: radius
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_cross_section_propagate, [q, radius], out, status, correlation, detail)
  end subroutine

  ! Radius from a size parameter.
  subroutine mie_radius_from_size_parameter_u(x, wavelength, n_medium, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured), intent(in) :: wavelength
    type(mie_measured), intent(in) :: n_medium
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_radius_from_size_parameter_propagate, [x, wavelength, n_medium], out, status, correlation, detail)
  end subroutine

  ! Wavelength from a size parameter.
  subroutine mie_wavelength_from_size_parameter_u(x, radius, n_medium, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured), intent(in) :: radius
    type(mie_measured), intent(in) :: n_medium
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_wavelength_from_size_parameter_propagate, [x, radius, n_medium], out, status, correlation, detail)
  end subroutine

  ! Efficiency from a cross section and a radius.
  subroutine mie_efficiency_from_cross_section_u(c, radius, out, status, correlation, detail)
    type(mie_measured), intent(in) :: c
    type(mie_measured), intent(in) :: radius
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_efficiency_from_cross_section_propagate, [c, radius], out, status, correlation, detail)
  end subroutine

  ! Mass extinction coefficient.
  subroutine mie_mass_extinction_coefficient_u(q_ext, radius, density, out, status, correlation, detail)
    type(mie_measured), intent(in) :: q_ext
    type(mie_measured), intent(in) :: radius
    type(mie_measured), intent(in) :: density
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_mass_extinction_coefficient_propagate, [q_ext, radius, density], out, status, correlation, detail)
  end subroutine

  ! Rayleigh scattering efficiency.
  subroutine mie_rayleigh_q_sca_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_q_sca_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Rayleigh absorption efficiency.
  subroutine mie_rayleigh_q_abs_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_q_abs_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Rayleigh extinction efficiency.
  subroutine mie_rayleigh_q_ext_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_q_ext_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Rayleigh backscatter efficiency.
  subroutine mie_rayleigh_q_back_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_q_back_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

  ! Rayleigh extinction efficiency, second order.
  subroutine mie_rayleigh_q_ext_second_order_u(x, m, out, status, correlation, detail)
    type(mie_measured), intent(in) :: x
    type(mie_measured_complex), intent(in) :: m
    type(mie_result), intent(out) :: out
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_mie_error_detail), intent(out), optional :: detail
    call run_real(rm_mie_rayleigh_q_ext_second_order_propagate, [x, m%re, m%im], out, status, correlation, detail)
  end subroutine

end module

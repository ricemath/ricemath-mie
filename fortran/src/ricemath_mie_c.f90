! The C functions of capi/include/ricemath_mie.h, one interface for each.
module ricemath_mie_c
  use, intrinsic :: iso_c_binding
  implicit none
  public

  type, bind(c) :: rm_mie_complex
    real(c_double) :: re, im
  end type
  type, bind(c) :: rm_mie_complex_f32
    real(c_float) :: re, im
  end type
  type, bind(c) :: rm_mie_error_detail
    integer(c_int32_t) :: code = 0, set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char, reason(128) = c_null_char
  end type

  interface
    function rm_mie_error_kind(code) result(r) bind(c, name="rm_mie_error_kind")
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function
    function rm_mie_error_kind_name(code) result(r) bind(c, name="rm_mie_error_kind_name")
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function
    function rm_mie_version() result(r) bind(c, name="rm_mie_version")
      import
      type(c_ptr) :: r
    end function
    function rm_mie_terms(x, out, detail) result(code) bind(c, name="rm_mie_terms")
      import
      real(c_double), value :: x
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_terms_f32(x, out, detail) result(code) bind(c, name="rm_mie_terms_f32")
      import
      real(c_float), value :: x
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_work_len(x, out, detail) result(code) bind(c, name="rm_mie_work_len")
      import
      real(c_double), value :: x
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_work_len_f32(x, out, detail) result(code) bind(c, name="rm_mie_work_len_f32")
      import
      real(c_float), value :: x
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_coefficients(x, m, a, a_len, b, b_len, out, detail) result(code) bind(c, &
        name="rm_mie_coefficients")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len
      type(rm_mie_complex), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_coefficients_f32(x, m, a, a_len, b, b_len, out, detail) result(code) bind(c, &
        name="rm_mie_coefficients_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len
      type(rm_mie_complex_f32), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_size_parameter(radius, wavelength, n_medium, out, detail) result(code) &
        bind(c, name="rm_mie_size_parameter")
      import
      real(c_double), value :: radius
      real(c_double), value :: wavelength
      real(c_double), value :: n_medium
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_size_parameter_f32(radius, wavelength, n_medium, out, detail) result(code) &
        bind(c, name="rm_mie_size_parameter_f32")
      import
      real(c_float), value :: radius
      real(c_float), value :: wavelength
      real(c_float), value :: n_medium
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_relative_index(m, n_medium, out, detail) result(code) bind(c, &
        name="rm_mie_relative_index")
      import
      type(rm_mie_complex), value :: m
      real(c_double), value :: n_medium
      type(rm_mie_complex), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_relative_index_f32(m, n_medium, out, detail) result(code) bind(c, &
        name="rm_mie_relative_index_f32")
      import
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: n_medium
      type(rm_mie_complex_f32), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_cross_section(q, radius, out, detail) result(code) bind(c, &
        name="rm_mie_cross_section")
      import
      real(c_double), value :: q
      real(c_double), value :: radius
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_cross_section_f32(q, radius, out, detail) result(code) bind(c, &
        name="rm_mie_cross_section_f32")
      import
      real(c_float), value :: q
      real(c_float), value :: radius
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_sca(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_sca")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_sca_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_sca_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_abs(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_abs")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_abs_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_abs_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_ext")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_ext_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_ext(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_ext")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_ext_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_ext_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_sca(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_sca")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_sca_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_sca_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_abs(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_abs")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_abs_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_abs_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_asymmetry(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_asymmetry")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_asymmetry_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_asymmetry_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_pr(x, m, work, work_len, out, detail) result(code) bind(c, name="rm_mie_q_pr")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_pr_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_pr_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_back(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_back")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_back_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_back_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_amplitude_s1(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_amplitude_s1")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_amplitude_s1_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_amplitude_s1_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex_f32), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_amplitude_s2(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_amplitude_s2")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_amplitude_s2_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_amplitude_s2_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex_f32), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s11(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s11")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s11_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s11_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s12(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s12")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s12_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s12_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s33(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s33")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s33_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s33_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s34(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s34")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mueller_s34_f32(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_mueller_s34_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_phase_function(x, m, mu, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_phase_function")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_phase_function_f32(x, m, mu, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_phase_function_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_linear_polarization(x, m, mu, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_linear_polarization")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), value :: mu
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_linear_polarization_f32(x, m, mu, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_linear_polarization_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), value :: mu
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_internal_coefficients(x, m, a, a_len, b, b_len, out, detail) result(code) &
        bind(c, name="rm_mie_internal_coefficients")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len
      type(rm_mie_complex), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_internal_coefficients_f32(x, m, a, a_len, b, b_len, out, detail) result(code) &
        bind(c, name="rm_mie_internal_coefficients_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len
      type(rm_mie_complex_f32), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      integer(c_size_t), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_forward_amplitude(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_forward_amplitude")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_forward_amplitude_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_forward_amplitude_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex_f32), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_back_amplitude(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_back_amplitude")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_back_amplitude_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_back_amplitude_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_mie_complex_f32), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_ext_optical_theorem(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_q_ext_optical_theorem")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_q_ext_optical_theorem_f32(x, m, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_q_ext_optical_theorem_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_lidar_ratio(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_lidar_ratio")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_lidar_ratio_f32(x, m, work, work_len, out, detail) result(code) bind(c, &
        name="rm_mie_lidar_ratio_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_single_scattering_albedo(x, m, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_single_scattering_albedo")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_single_scattering_albedo_f32(x, m, work, work_len, out, detail) result(code) &
        bind(c, name="rm_mie_single_scattering_albedo_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_anomalous_diffraction_q_ext(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_anomalous_diffraction_q_ext")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_anomalous_diffraction_q_ext_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_anomalous_diffraction_q_ext_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_anomalous_diffraction_q_abs(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_anomalous_diffraction_q_abs")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_anomalous_diffraction_q_abs_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_anomalous_diffraction_q_abs_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_ext(xs, xs_len, weights, weights_len, m, work, work_len, out, detail) &
        result(code) bind(c, name="rm_mie_mean_q_ext")
      import
      real(c_double), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_ext_f32(xs, xs_len, weights, weights_len, m, work, work_len, out, &
        detail) result(code) bind(c, name="rm_mie_mean_q_ext_f32")
      import
      real(c_float), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_sca(xs, xs_len, weights, weights_len, m, work, work_len, out, detail) &
        result(code) bind(c, name="rm_mie_mean_q_sca")
      import
      real(c_double), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_sca_f32(xs, xs_len, weights, weights_len, m, work, work_len, out, &
        detail) result(code) bind(c, name="rm_mie_mean_q_sca_f32")
      import
      real(c_float), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_abs(xs, xs_len, weights, weights_len, m, work, work_len, out, detail) &
        result(code) bind(c, name="rm_mie_mean_q_abs")
      import
      real(c_double), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex), value :: m
      type(rm_mie_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mean_q_abs_f32(xs, xs_len, weights, weights_len, m, work, work_len, out, &
        detail) result(code) bind(c, name="rm_mie_mean_q_abs_f32")
      import
      real(c_float), intent(in) :: xs(*)
      integer(c_size_t), value :: xs_len
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      type(rm_mie_complex_f32), value :: m
      type(rm_mie_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_phase(g, mu, out, detail) result(code) bind(c, &
        name="rm_mie_henyey_greenstein_phase")
      import
      real(c_double), value :: g
      real(c_double), value :: mu
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_phase_f32(g, mu, out, detail) result(code) bind(c, &
        name="rm_mie_henyey_greenstein_phase_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: mu
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_sample(g, u, out, detail) result(code) bind(c, &
        name="rm_mie_henyey_greenstein_sample")
      import
      real(c_double), value :: g
      real(c_double), value :: u
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_henyey_greenstein_sample_f32(g, u, out, detail) result(code) bind(c, &
        name="rm_mie_henyey_greenstein_sample_f32")
      import
      real(c_float), value :: g
      real(c_float), value :: u
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase(mu, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_phase")
      import
      real(c_double), value :: mu
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase_f32(mu, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_phase_f32")
      import
      real(c_float), value :: mu
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase_sample(u, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_phase_sample")
      import
      real(c_double), value :: u
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_phase_sample_f32(u, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_phase_sample_f32")
      import
      real(c_float), value :: u
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_radius_from_size_parameter(x, wavelength, n_medium, out, detail) result(code) &
        bind(c, name="rm_mie_radius_from_size_parameter")
      import
      real(c_double), value :: x
      real(c_double), value :: wavelength
      real(c_double), value :: n_medium
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_radius_from_size_parameter_f32(x, wavelength, n_medium, out, detail) &
        result(code) bind(c, name="rm_mie_radius_from_size_parameter_f32")
      import
      real(c_float), value :: x
      real(c_float), value :: wavelength
      real(c_float), value :: n_medium
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_wavelength_from_size_parameter(x, radius, n_medium, out, detail) result(code) &
        bind(c, name="rm_mie_wavelength_from_size_parameter")
      import
      real(c_double), value :: x
      real(c_double), value :: radius
      real(c_double), value :: n_medium
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_wavelength_from_size_parameter_f32(x, radius, n_medium, out, detail) &
        result(code) bind(c, name="rm_mie_wavelength_from_size_parameter_f32")
      import
      real(c_float), value :: x
      real(c_float), value :: radius
      real(c_float), value :: n_medium
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_efficiency_from_cross_section(c, radius, out, detail) result(code) bind(c, &
        name="rm_mie_efficiency_from_cross_section")
      import
      real(c_double), value :: c
      real(c_double), value :: radius
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_efficiency_from_cross_section_f32(c, radius, out, detail) result(code) &
        bind(c, name="rm_mie_efficiency_from_cross_section_f32")
      import
      real(c_float), value :: c
      real(c_float), value :: radius
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mass_extinction_coefficient(q_ext, radius, density, out, detail) result(code) &
        bind(c, name="rm_mie_mass_extinction_coefficient")
      import
      real(c_double), value :: q_ext
      real(c_double), value :: radius
      real(c_double), value :: density
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_mass_extinction_coefficient_f32(q_ext, radius, density, out, detail) &
        result(code) bind(c, name="rm_mie_mass_extinction_coefficient_f32")
      import
      real(c_float), value :: q_ext
      real(c_float), value :: radius
      real(c_float), value :: density
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_back(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_back")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_back_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_back_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext_second_order(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_ext_second_order")
      import
      real(c_double), value :: x
      type(rm_mie_complex), value :: m
      real(c_double), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
    function rm_mie_rayleigh_q_ext_second_order_f32(x, m, out, detail) result(code) bind(c, &
        name="rm_mie_rayleigh_q_ext_second_order_f32")
      import
      real(c_float), value :: x
      type(rm_mie_complex_f32), value :: m
      real(c_float), intent(inout) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function
  end interface
end module ricemath_mie_c

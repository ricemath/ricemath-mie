! Tests of the measured generic interfaces: plain bits, covariance, exact inputs, errors, notes.
program test_uncertainty
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_mie
  use ricemath_mie_uncertain
  implicit none
  integer :: failures

  failures = 0
  call check_plain_bits()
  call check_covariance()
  call check_exact()
  call check_errors()
  call check_notes()
  call check_complex()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'uncertainty tests passed'

contains

  subroutine require_true(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      print '(2a)', 'FAIL: ', what
      failures = failures + 1
    end if
  end subroutine

  ! Nominal values have the plain result bits.
  subroutine check_plain_bits()
    real(c_double) :: plain
    type(mie_result) :: r
    integer :: st, st2
    call mie_size_parameter(0.5_c_double, 0.55_c_double, 1.33_c_double, plain, st)
    call mie_size_parameter(mie_measured(0.5_c_double, 0.01_c_double), &
        mie_measured(0.55_c_double, 0.02_c_double), mie_measured(1.33_c_double, 0.03_c_double), &
        r, st2)
    call require_true(st == 0 .and. st2 == 0, 'size_parameter status')
    call require_true(transfer(plain, 0_c_int64_t) == transfer(r%value, 0_c_int64_t), &
        'size_parameter nominal bits')
    call require_true(size(r%grad) == 3 .and. r%available .and. r%note == 0, 'size_parameter shape')
  end subroutine

  ! Variance is the covariance sum of the gradient; the default is the identity correlation.
  subroutine check_covariance()
    type(mie_measured) :: a, b, c
    type(mie_result) :: r0, r1, r2
    real(c_double) :: corr(3, 3), var
    integer :: st, i
    a = mie_measured(0.5_c_double, 0.01_c_double)
    b = mie_measured(0.55_c_double, 0.02_c_double)
    c = mie_measured(1.33_c_double, 0.03_c_double)
    call mie_size_parameter(a, b, c, r0, st)
    var = (r0%grad(1) * a%std_dev)**2 + (r0%grad(2) * b%std_dev)**2 + (r0%grad(3) * c%std_dev)**2
    call require_true(abs(r0%std_dev - sqrt(var)) <= 1.0e-12_c_double * r0%std_dev, 'identity variance')
    corr = 0
    do i = 1, 3
      corr(i, i) = 1
    end do
    call mie_size_parameter(a, b, c, r1, st, correlation=corr)
    call require_true(st == 0 .and. r1%std_dev == r0%std_dev, 'explicit identity equals default')
    corr(1, 2) = 0.5_c_double
    corr(2, 1) = 0.5_c_double
    call mie_size_parameter(a, b, c, r2, st, correlation=corr)
    var = var + 2 * 0.5_c_double * r0%grad(1) * r0%grad(2) * a%std_dev * b%std_dev
    call require_true(st == 0 .and. abs(r2%std_dev - sqrt(var)) <= 1.0e-12_c_double * r2%std_dev, &
        'correlated variance')
  end subroutine

  ! Exact inputs contribute zero; all exact gives zero; the gradient is still complete.
  subroutine check_exact()
    type(mie_result) :: r
    integer :: st
    call mie_size_parameter(mie_measured(0.5_c_double, 0), mie_measured(0.55_c_double, 0), &
        mie_measured(1.33_c_double, 0), r, st)
    call require_true(st == 0 .and. r%std_dev == 0 .and. all(r%grad /= 0), 'all exact')
    call mie_size_parameter(mie_measured(0.5_c_double, 0.01_c_double), &
        mie_measured(0.55_c_double, 0), mie_measured(1.33_c_double, 0), r, st)
    call require_true(abs(r%std_dev - abs(r%grad(1)) * 0.01_c_double) <= 1.0e-15_c_double, &
        'one measured input')
  end subroutine

  subroutine check_errors()
    type(mie_result) :: r
    type(rm_mie_error_detail) :: info
    real(c_double) :: bad(2, 2)
    integer :: st
    call mie_cross_section(mie_measured(1.0_c_double, 0), &
        mie_measured(1.0_c_double, -1.0_c_double), r, st, detail=info)
    call require_true(mie_error_kind(st) == mie_bad_std_dev .and. mie_error_field(info) == 'std_dev', &
        'negative std_dev')
    call mie_cross_section(mie_measured(1.0_c_double, ieee_value(1.0_c_double, ieee_quiet_nan)), &
        mie_measured(1.0_c_double, 0), r, st, detail=info)
    call require_true(mie_error_kind(st) == mie_bad_std_dev, 'NaN std_dev')
    call mie_cross_section(mie_measured(1.0_c_double, 0), &
        mie_measured(1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf)), r, st)
    call require_true(mie_error_kind(st) == mie_bad_std_dev, 'infinite std_dev')
    call mie_cross_section(mie_measured(1.0_c_double, 0), mie_measured(-1.0_c_double, 0), r, st, &
        detail=info)
    call require_true(mie_error_kind(st) == mie_invalid_input .and. .not. r%available, &
        'plain invalid input is preserved')
    bad = reshape([1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double], [2, 2])
    call mie_cross_section(mie_measured(1.0_c_double, 0.1_c_double), &
        mie_measured(1.0_c_double, 0.1_c_double), r, st, correlation=bad)
    call require_true(mie_error_kind(st) == mie_bad_correlation, 'bad correlation')
  end subroutine

  ! A two-standard-deviation interval that leaves the range gives a note and status 0.
  subroutine check_notes()
    type(mie_result) :: r
    integer :: st
    call mie_rayleigh_phase(mie_measured(0.99_c_double, 0.01_c_double), r, st)
    call require_true(st == 0 .and. r%available .and. mie_note_kind(r%note) == mie_note_near_limit, &
        'near_limit note')
    call require_true(index(mie_note_text(r%note), 'near_limit') == 1, 'note text')
    call mie_rayleigh_phase(mie_measured(0.0_c_double, 0.01_c_double), r, st)
    call require_true(st == 0 .and. r%note == 0 .and. len(mie_note_text(r%note)) == 0, 'no note')
  end subroutine

  subroutine check_complex()
    type(mie_complex_result) :: r
    type(mie_result) :: q
    integer :: st
    call mie_relative_index(mie_measured_complex(mie_measured(1.5_c_double, 0.01_c_double), &
        mie_measured(0.1_c_double, 0)), mie_measured(1.0_c_double, 0), r, st)
    call require_true(st == 0 .and. size(r%re%grad) == 3 .and. size(r%im%grad) == 3, 'complex output')
    call mie_rayleigh_q_ext(mie_measured(0.1_c_double, 0.001_c_double), &
        mie_measured_complex(mie_measured(1.5_c_double, 0.01_c_double), &
        mie_measured(0.1_c_double, 0.01_c_double)), q, st)
    call require_true(st == 0 .and. q%std_dev > 0, 'rayleigh_q_ext measured')
  end subroutine

end program

program fog_droplet
  use, intrinsic :: iso_fortran_env, only: real64
  use ricemath_mie
  implicit none
  real(real64) :: x, q
  integer :: status
  type(rm_mie_error_detail) :: detail

  ! A water droplet of radius 5 micrometres in green light (0.55 micrometres) in air.
  call mie_size_parameter(5.0_real64, 0.55_real64, 1.0_real64, x, status)
  call mie_q_ext(x, (1.333_real64, 0.0_real64), q, status, detail)
  if (status /= mie_ok) then
    print '(2a)', 'error: ', mie_error_reason(detail)
  else
    print '(a, f8.4)', 'size parameter x = ', x
    print '(a, f8.4)', 'extinction efficiency = ', q
  end if

  ! A negative size is rejected; the program goes on.
  call mie_q_ext(-1.0_real64, (1.333_real64, 0.0_real64), q, status, detail)
  print '(4a)', 'rejected: ', mie_error_kind_name(status), ' in ', mie_error_field(detail)
end program fog_droplet

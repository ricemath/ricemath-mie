"""Water droplet: lengths are in micrometres, matching the C example."""

import sys

import ricemath_mie as mie

radius, wavelength, n_medium = 0.5, 0.55, 1.0
x = mie.size_parameter(radius, wavelength, n_medium)
sys.stdout.write("size_parameter = %.15g\n" % x)
m = mie.relative_index(1.33 + 0j, n_medium)
sys.stdout.write("relative_index = %.15g %.15g\n" % (m.real, m.imag))
sys.stdout.write("work_len = %d\n" % mie.work_len(x))
ext = mie.q_ext(x, m)
sys.stdout.write("q_ext = %.15g\n" % ext)
sys.stdout.write("q_sca = %.15g\n" % mie.q_sca(x, m))
sys.stdout.write("q_abs = %.15g\n" % mie.q_abs(x, m))
sys.stdout.write("asymmetry = %.15g\n" % mie.asymmetry(x, m))
sys.stdout.write("cross_section = %.15g\n" % mie.cross_section(ext, radius))
for mu in (-1, 0, 1):
    sys.stdout.write("phase_function(%d) = %.15g\n" % (mu, mie.phase_function(x, m, mu)))
s1 = mie.amplitude_s1(x, m, 1.0)
sys.stdout.write("amplitude_s1(1) = %.15g %.15g\n" % (s1.real, s1.imag))
sys.stdout.write("q_ext_f32 = %.6g\n" % mie.q_ext_f32(x, m))
try:
    mie.q_ext(2e4, m)
except mie.InvalidInputError as error:
    sys.stdout.write(
        "q_ext(2e4) = %d %d %s %s\n"
        % (error.code, error.status, error.kind_name, error.field)
    )

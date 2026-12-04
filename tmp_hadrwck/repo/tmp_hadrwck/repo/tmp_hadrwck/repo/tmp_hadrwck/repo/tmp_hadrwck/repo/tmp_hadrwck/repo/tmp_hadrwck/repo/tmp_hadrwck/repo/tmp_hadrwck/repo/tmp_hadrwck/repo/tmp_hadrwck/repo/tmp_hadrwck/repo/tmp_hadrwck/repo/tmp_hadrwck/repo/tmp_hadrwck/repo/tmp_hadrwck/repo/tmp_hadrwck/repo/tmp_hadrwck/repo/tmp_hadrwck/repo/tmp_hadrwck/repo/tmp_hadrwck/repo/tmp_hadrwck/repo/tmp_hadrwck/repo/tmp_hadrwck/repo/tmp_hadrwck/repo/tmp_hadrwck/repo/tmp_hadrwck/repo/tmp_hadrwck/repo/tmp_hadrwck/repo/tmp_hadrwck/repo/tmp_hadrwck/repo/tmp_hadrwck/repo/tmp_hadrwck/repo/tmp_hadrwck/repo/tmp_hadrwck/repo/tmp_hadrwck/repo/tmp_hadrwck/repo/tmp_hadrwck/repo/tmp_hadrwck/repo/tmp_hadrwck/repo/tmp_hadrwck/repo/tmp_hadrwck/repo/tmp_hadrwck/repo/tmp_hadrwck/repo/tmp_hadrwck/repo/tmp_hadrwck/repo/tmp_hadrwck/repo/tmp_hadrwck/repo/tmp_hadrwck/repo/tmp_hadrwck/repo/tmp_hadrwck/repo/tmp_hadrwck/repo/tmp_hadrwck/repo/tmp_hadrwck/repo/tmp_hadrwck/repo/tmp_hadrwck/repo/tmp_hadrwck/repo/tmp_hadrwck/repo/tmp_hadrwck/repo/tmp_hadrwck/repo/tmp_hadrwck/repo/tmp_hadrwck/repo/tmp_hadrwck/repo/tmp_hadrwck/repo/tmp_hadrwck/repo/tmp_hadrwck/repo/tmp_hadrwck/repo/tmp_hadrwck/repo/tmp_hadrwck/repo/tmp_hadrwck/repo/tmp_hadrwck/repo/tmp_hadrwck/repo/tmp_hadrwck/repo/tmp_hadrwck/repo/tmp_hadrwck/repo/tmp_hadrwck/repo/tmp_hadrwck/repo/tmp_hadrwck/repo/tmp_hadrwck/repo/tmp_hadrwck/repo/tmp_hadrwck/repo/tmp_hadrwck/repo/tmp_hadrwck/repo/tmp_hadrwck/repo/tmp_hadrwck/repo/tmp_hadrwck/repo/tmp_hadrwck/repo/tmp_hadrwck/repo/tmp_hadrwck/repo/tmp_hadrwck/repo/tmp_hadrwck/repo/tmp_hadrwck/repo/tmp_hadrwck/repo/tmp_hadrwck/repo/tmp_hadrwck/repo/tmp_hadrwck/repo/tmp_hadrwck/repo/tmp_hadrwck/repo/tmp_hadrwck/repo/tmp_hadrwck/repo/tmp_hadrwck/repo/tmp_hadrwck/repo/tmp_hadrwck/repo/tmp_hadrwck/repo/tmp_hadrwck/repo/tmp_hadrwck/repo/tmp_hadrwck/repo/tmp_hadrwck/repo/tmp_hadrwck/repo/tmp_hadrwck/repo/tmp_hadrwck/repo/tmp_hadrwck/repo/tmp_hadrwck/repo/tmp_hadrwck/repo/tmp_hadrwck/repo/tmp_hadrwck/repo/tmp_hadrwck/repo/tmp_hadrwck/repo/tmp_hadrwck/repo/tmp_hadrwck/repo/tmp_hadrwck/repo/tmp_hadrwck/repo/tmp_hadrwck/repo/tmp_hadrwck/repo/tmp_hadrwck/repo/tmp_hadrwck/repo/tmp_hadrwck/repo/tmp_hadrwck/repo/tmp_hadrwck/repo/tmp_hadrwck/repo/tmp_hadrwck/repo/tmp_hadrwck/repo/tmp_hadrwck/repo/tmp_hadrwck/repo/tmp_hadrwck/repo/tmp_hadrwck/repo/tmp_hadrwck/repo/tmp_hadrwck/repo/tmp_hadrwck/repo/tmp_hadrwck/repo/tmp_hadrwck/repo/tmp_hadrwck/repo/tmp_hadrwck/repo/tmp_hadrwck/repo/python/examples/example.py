"""Water droplet: lengths are in micrometres, matching the C example."""

import sys

import ricemath_mie as mie

radius, wavelength, n_medium = 0.5, 0.55, 1.0
x = mie.size_parameter(radius, wavelength, n_medium)
sys.stdout.write(f"size_parameter = {x:.15g}\n")
m = mie.relative_index(1.33 + 0j, n_medium)
sys.stdout.write(f"relative_index = {m.real:.15g} {m.imag:.15g}\n")
sys.stdout.write(f"work_len = {mie.work_len(x):d}\n")
ext = mie.q_ext(x, m)
sys.stdout.write(f"q_ext = {ext:.15g}\n")
sys.stdout.write(f"q_sca = {mie.q_sca(x, m):.15g}\n")
sys.stdout.write(f"q_abs = {mie.q_abs(x, m):.15g}\n")
sys.stdout.write(f"asymmetry = {mie.asymmetry(x, m):.15g}\n")
sys.stdout.write(f"cross_section = {mie.cross_section(ext, radius):.15g}\n")
for mu in (-1, 0, 1):
    sys.stdout.write(f"phase_function({mu:d}) = {mie.phase_function(x, m, mu):.15g}\n")
s1 = mie.amplitude_s1(x, m, 1.0)
sys.stdout.write(f"amplitude_s1(1) = {s1.real:.15g} {s1.imag:.15g}\n")
sys.stdout.write(f"q_ext_f32 = {mie.q_ext_f32(x, m):.6g}\n")
try:
    mie.q_ext(2e4, m)
except mie.InvalidInputError as error:
    sys.stdout.write(
        f"q_ext(2e4) = {error.code:d} {error.status:d} {error.kind_name} {error.field}\n"
    )

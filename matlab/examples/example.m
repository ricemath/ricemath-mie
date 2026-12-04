% Mie scattering of a water droplet; lengths are in micrometres.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.mie.size_parameter(0.5, 0.55, 1);
fprintf('size_parameter = %.12g\n', x);
q = ricemath.mie.q_ext(x, 1.33);
fprintf('q_ext = %.12g\n', q);
s = ricemath.mie.amplitude_s1(x, 1.33, 0);
fprintf('amplitude_s1(0) = %.12g %.12g\n', real(s), imag(s));
p = ricemath.mie.phase_function(x, 1.33, 0);
fprintf('phase_function(0) = %.12g\n', p);
r = ricemath.mie.rayleigh_q_sca(single(0.01), single(1.33));
fprintf('rayleigh_q_sca(single) = %.12g\n', r);
[value, err] = ricemath.mie.q_ext(0, 1.33);
assert(isempty(value));
fprintf('error = %.12g %s %s\n', err.status, err.kind_name, err.field);

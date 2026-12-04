function out = rayleigh_phase_sample(u)
    % RAYLEIGH_PHASE_SAMPLE Rayleigh scattering cosine sampled from u.
    %   out = ricemath.mie.rayleigh_phase_sample(u)
    %
    %   Inputs (real double or single arrays; scalars broadcast, the shape is kept):
    %     u  uniform sample, dimensionless, in [0, 1]
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_mie_call('rayleigh_phase_sample', u);
end

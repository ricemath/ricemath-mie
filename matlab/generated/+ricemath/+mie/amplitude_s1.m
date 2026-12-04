function varargout = amplitude_s1(x, m, mu)
    % AMPLITUDE_S1 Perpendicular complex scattering amplitude at cosine mu.
    %   out = ricemath.mie.amplitude_s1(x, m, mu)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     x  dimensionless size parameter, 2*pi*radius*n_medium/wavelength
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %     mu  cosine of the scattering angle, dimensionless, in [-1, 1]
    %   Output: out  complex, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('amplitude_s1', x, m, mu);
end

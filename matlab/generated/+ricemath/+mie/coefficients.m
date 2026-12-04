function varargout = coefficients(x, m)
    % COEFFICIENTS Mie coefficients a_n, b_n; out gets n_max.
    %   [a, b] = ricemath.mie.coefficients(x, m)
    %
    %   Inputs: scalar x and m; outputs a and b are complex column vectors.
    %     x  dimensionless size parameter, 2*pi*radius*n_medium/wavelength
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %   Output: out  complex columns a and b, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('coefficients', x, m);
end

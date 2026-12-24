function varargout = rayleigh_q_ext_second_order(x, m)
    % RAYLEIGH_Q_EXT_SECOND_ORDER Rayleigh extinction efficiency with the second-order term.
    %   out = ricemath.mie.rayleigh_q_ext_second_order(x, m)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     x  dimensionless size parameter, 2*pi*radius*n_medium/wavelength
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Measured input: in place of a number give a scalar struct with fields value
    %   and std_dev; the result is then a struct with value, std_dev, gradient and
    %   unavailable. Plain numbers are exact; records are independent.
    %   Warning ricemath:mie:near_limit names an input near a limit or seam.
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('rayleigh_q_ext_second_order', x, m);
end

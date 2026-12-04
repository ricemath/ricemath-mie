function varargout = anomalous_diffraction_q_ext(x, m)
    % ANOMALOUS_DIFFRACTION_Q_EXT Extinction efficiency in the anomalous diffraction approximation.
    %   out = ricemath.mie.anomalous_diffraction_q_ext(x, m)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     x  dimensionless size parameter, 2*pi*radius*n_medium/wavelength
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('anomalous_diffraction_q_ext', x, m);
end

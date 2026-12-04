function varargout = mean_q_ext(xs, weights, m)
    % MEAN_Q_EXT Weighted mean extinction efficiency over the sizes xs.
    %   out = ricemath.mie.mean_q_ext(xs, weights, m)
    %
    %   Inputs: real vectors xs and weights, scalar m; output is a scalar.
    %     xs  dimensionless
    %     weights  dimensionless
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('mean_q_ext', xs, weights, m);
end

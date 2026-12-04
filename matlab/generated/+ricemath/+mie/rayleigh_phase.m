function varargout = rayleigh_phase(mu)
    % RAYLEIGH_PHASE Rayleigh phase function at cosine mu.
    %   out = ricemath.mie.rayleigh_phase(mu)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     mu  cosine of the scattering angle, dimensionless, in [-1, 1]
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('rayleigh_phase', mu);
end

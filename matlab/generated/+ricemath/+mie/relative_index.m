function varargout = relative_index(m, n_medium)
    % RELATIVE_INDEX Relative refractive index of a particle in a medium.
    %   out = ricemath.mie.relative_index(m, n_medium)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     m  complex refractive index of the particle relative to the medium, dimensionless (complex)
    %     n_medium  refractive index of the medium, dimensionless
    %   Output: out  complex, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('relative_index', m, n_medium);
end

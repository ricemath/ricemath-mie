function varargout = cross_section(q, radius)
    % CROSS_SECTION Cross section from an efficiency and a radius.
    %   out = ricemath.mie.cross_section(q, radius)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     q  efficiency, dimensionless
    %     radius  particle radius, in the unit of wavelength
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('cross_section', q, radius);
end

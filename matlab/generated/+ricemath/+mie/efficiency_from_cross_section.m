function varargout = efficiency_from_cross_section(c, radius)
    % EFFICIENCY_FROM_CROSS_SECTION Efficiency from a cross section and a radius.
    %   out = ricemath.mie.efficiency_from_cross_section(c, radius)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     c  cross section, in the square of the unit of radius
    %     radius  particle radius, in the unit of wavelength
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('efficiency_from_cross_section', c, radius);
end

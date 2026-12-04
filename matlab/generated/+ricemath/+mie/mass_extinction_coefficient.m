function varargout = mass_extinction_coefficient(q_ext, radius, density)
    % MASS_EXTINCTION_COEFFICIENT Mass extinction coefficient from efficiency, radius and density.
    %   out = ricemath.mie.mass_extinction_coefficient(q_ext, radius, density)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     q_ext  extinction efficiency, dimensionless
    %     radius  particle radius, in the unit of wavelength
    %     density  particle density, in the unit that the result needs
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('mass_extinction_coefficient', q_ext, radius, density);
end

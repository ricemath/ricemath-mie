function varargout = wavelength_from_size_parameter(x, radius, n_medium)
    % WAVELENGTH_FROM_SIZE_PARAMETER Wavelength from size parameter, radius and medium index.
    %   out = ricemath.mie.wavelength_from_size_parameter(x, radius, n_medium)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     x  dimensionless size parameter, 2*pi*radius*n_medium/wavelength
    %     radius  particle radius, in the unit of wavelength
    %     n_medium  refractive index of the medium, dimensionless
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('wavelength_from_size_parameter', x, radius, n_medium);
end

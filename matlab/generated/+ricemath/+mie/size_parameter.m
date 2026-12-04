function varargout = size_parameter(radius, wavelength, n_medium)
    % SIZE_PARAMETER Size parameter from radius, wavelength and medium index.
    %   out = ricemath.mie.size_parameter(radius, wavelength, n_medium)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     radius  particle radius, in the unit of wavelength
    %     wavelength  wavelength in vacuum, in the unit of radius
    %     n_medium  refractive index of the medium, dimensionless
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason.
    %   Copyright (c) 2026 Kevin J. Rice
    %   An extra output returns err (empty on success) instead of throwing a C status.
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('size_parameter', radius, wavelength, n_medium);
end

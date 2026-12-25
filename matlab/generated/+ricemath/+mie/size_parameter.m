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
    %   Measured input: in place of a number give a scalar struct with fields value
    %   and std_dev; the result is then a struct with value, std_dev, gradient and
    %   unavailable. Plain numbers are exact; records are independent.
    %   Warning ricemath:mie:near_limit names an input near a limit or seam.
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('size_parameter', radius, wavelength, n_medium);
end

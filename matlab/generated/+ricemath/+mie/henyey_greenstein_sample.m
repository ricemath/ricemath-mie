function varargout = henyey_greenstein_sample(g, u)
    % HENYEY_GREENSTEIN_SAMPLE Henyey-Greenstein scattering cosine sampled from u for asymmetry g.
    %   out = ricemath.mie.henyey_greenstein_sample(g, u)
    %
    %   Inputs: double or single arrays; scalars broadcast, the shape is kept.
    %     g  asymmetry parameter, dimensionless, in (-1, 1)
    %     u  uniform sample, dimensionless, in [0, 1]
    %   Output: out  real, double, or single when an input is single.
    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names
    %   the argument and the reason. An extra output returns err, empty on success.
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_mie_call('henyey_greenstein_sample', g, u);
end

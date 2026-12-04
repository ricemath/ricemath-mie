function varargout = ricemath_mie_call(name, varargin)
    % RICEMATH_MIE_CALL Call one function of the MEX gateway by name.
    %   out = ricemath_mie_call(name, arg1, arg2, ...)
    %
    %   The wrappers of namespace ricemath.mie call this function. Real arrays in, scalars
    %   broadcast, the input shape is kept; a C status throws ricemath:mie:<kind name>.
    %   Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_mie_mex('call', name, varargin{:});
end

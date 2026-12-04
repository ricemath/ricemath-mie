function varargout = ricemath_mie_call(name, varargin)
    % RICEMATH_MIE_CALL Call a public binding, returning or throwing a C error.
    %   An extra output returns an error struct; success gives an empty error.
    %   Paired coefficient columns retain their first two output positions.
    %   Copyright (c) 2026 Kevin J. Rice
    paired = strcmp(name, 'coefficients') || strcmp(name, 'internal_coefficients');
    outputs = 1 + paired;
    if nargout > outputs + 1
        error('ricemath:mie:invalid_input', 'too many output arguments');
    end
    [a, b, err] = ricemath_mie_mex('call', name, varargin{:});
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        elseif strcmp(err.kind_name, 'no_value')
            err.message = ['no value: ', err.reason];
        else
            err.message = err.reason;
        end
        if nargout <= outputs
            error(['ricemath:mie:', err.kind_name], '%s', err.message);
        end
    end
    varargout = {a};
    if paired
        varargout{2} = b;
    end
    varargout{outputs + 1} = err;
end

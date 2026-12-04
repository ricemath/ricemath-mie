function out = version()
    % VERSION Version of the library, as a character vector.
    %   out = ricemath.mie.version()
    %
    %   Output: out  character vector, the version of Cargo.toml.
    %   Errors: none.
    %   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_mie_mex('version');
end

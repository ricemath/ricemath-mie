function test_errors()
    % TEST_ERRORS Error output contracts; run with test('test_errors').
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_errors'')');
end

%!test
%! % Given invalid x, the two-output public wrapper returns the core error detail.
%! [result, err] = ricemath.mie.q_ext(0, 1.5);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'x');
%! assert(err.reason, 'must be finite and between 2^-20 and 1e4');
%! assert(err.message, ['invalid input x: ', err.reason]);

%!test
%! % Given valid x, the two-output public wrapper returns an empty error.
%! [result, err] = ricemath.mie.terms(1);
%! assert(result > 0);
%! assert(isempty(err));

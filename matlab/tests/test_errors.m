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

%!test
%! % Given no finite result, both forms retain the Rust no_value message and detail.
%! for cast = {@double, @single}
%!   fn = @ricemath.mie.cross_section;
%!   args = {cast{1}(realmax('double')), cast{1}(realmax('double'))};
%!   if isequal(cast{1}, @single)
%!     args = {realmax('single'), realmax('single')};
%!   end
%!   [out, err] = fn(args{:});
%!   assert(isempty(out));
%!   assert(err.status, 2);
%!   assert(err.kind_name, 'no_value');
%!   assert(err.field, '');
%!   assert(err.set, 0);
%!   assert(err.message, ['no value: ', err.reason]);
%!   caught = false;
%!   try
%!     fn(args{:});
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, ['ricemath:mie:', err.kind_name]);
%!     assert(thrown.message, err.message);
%!   end
%!   assert(caught);
%! end

%!test
%! % Given a C input error, throwing and returning forms agree in both precisions.
%! for cast = {@double, @single}
%!   [out, err] = ricemath.mie.amplitude_s1(cast{1}(1), 1.5, 2);
%!   assert(isempty(out));
%!   assert(err.status, 769);
%!   assert(err.field, 'mu');
%!   assert(err.set, 0);
%!   assert(~isfield(err, 'found_value'));
%!   caught = false;
%!   try
%!     ricemath.mie.amplitude_s1(cast{1}(1), 1.5, 2);
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, 'ricemath:mie:invalid_input');
%!     assert(thrown.message, err.message);
%!   end
%!   assert(caught);
%! end

%!test
%! % Given paired outputs, the third output returns errors and leaves both columns empty.
%! [a, b, err] = ricemath.mie.coefficients(0, 1.5);
%! assert(isempty(a) && isempty(b));
%! assert(err.status, 257);
%! [a, b, err] = ricemath.mie.internal_coefficients(1, 1.5);
%! assert(~isempty(a) && ~isempty(b) && isempty(err));

%!test
%! % Given an array with a later invalid element, no partial result is returned.
%! [out, err] = ricemath.mie.q_ext([1 0], 1.5);
%! assert(isempty(out));
%! assert(err.field, 'x');

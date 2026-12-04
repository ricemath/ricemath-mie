function test_shapes()
    % TEST_SHAPES Slice and buffer bindings; run with test('test_shapes').
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_shapes'')');
end

%!test
%! % Paired caller buffers are returned as columns, in both precisions.
%! for cast = {@double, @single}
%!   x = cast{1}(1);
%!   [a, b] = ricemath.mie.coefficients(x, 1.5 + 0.1i);
%!   assert(size(a), [double(ricemath.mie.terms(x)), 1]);
%!   assert(size(b), size(a));
%!   assert(class(a), class(x));
%!   [c, d] = ricemath.mie.internal_coefficients(x, 1.5 + 0.1i);
%!   assert(size(c), size(a));
%!   assert(size(d), size(a));
%! end

%!test
%! % Unequal slice lengths must reach the core error identifier.
%! for name = {'mean_q_ext', 'mean_q_sca', 'mean_q_abs'}
%!   fn = str2func(['ricemath.mie.', name{1}]);
%!   id = '';
%!   try
%!     fn([1 2], 1, 1.5);
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:mie:invalid_input');
%! end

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

%!test
%! % Sizing scratch space must preserve the core's slice validation and argument names.
%! for cast = {@double, @single}
%!   for name = {'mean_q_ext', 'mean_q_sca', 'mean_q_abs'}
%!     fn = str2func(['ricemath.mie.', name{1}]);
%!     for xs = {[], [20000 1], [0 0]}
%!       id = '';
%!       message = '';
%!       try
%!         fn(cast{1}(xs{1}), cast{1}(1), cast{1}(1.5));
%!       catch err
%!         id = err.identifier;
%!         message = err.message;
%!       end
%!       assert(id, 'ricemath:mie:invalid_input');
%!       field = 'weights';
%!       if isempty(xs{1})
%!         field = 'xs';
%!       end
%!       assert(~isempty(strfind(message, ['invalid input ', field, ':'])));
%!     end
%!   end
%! end

%!test
%! % Expected bits captured from one direct Rust run of all 24 functions, f64 and f32.
%! % Coefficients compare every real and imaginary component of both returned columns.
%! cases = {
%!   'coefficients', 'double', {1, complex(1.5, 0.1)}, ...
%!     ['3fb1777103fa4530 3f5e5a155b74c964 3f06bb0c29f1f053 3ea5c74c18e1eb51 ' ...
%!      '3e3b51ad1b0779b0 3dc7ff58b78a61d4 3d4f1a4400e099d6 3cceef868b0e9f4c ' ...
%!      '3c4858c6974c6f5a 3bbf120de6d11727 3b3065393bfa6699 3a9d17a9b086ecb9 ' ...
%!      'bfc5d927290cfef3 bf850e1c91a9d685 bf31dcddfed7d500 bed195298cdffa5b ' ...
%!      'be665a291d8d7fe8 bdf3cc6c5483d497 bd79ceabf3f98816 bcf9c69c59c81eda ' ...
%!      'bc7459b0750b685e bbea090bb86d3e9e bb5b8845eaf6d203 bac877bba34590d0 ' ...
%!      '3f81b4894f2878f7 3f2970a791f562ca 3ec8d1c44f15d1c2 3e5fbd5188495297 ' ...
%!      '3dec52ae65120d87 3d729678e3ccac47 3cf2ada6f90715b1 3c6da6264c69349e ' ...
%!      '3be30d59d579e810 3b543a2739e497c9 3ac209a1caff4f28 3a2b66e2bbc4da8f ' ...
%!      'bf9be56ea9279f3d bf487c3443c93472 bee8b750500e7c97 be800429a8f3e5a8 ' ...
%!      'be0cc9db4220dcdd bd92f9779f7ef934 bd131ecaab1fe037 bc8e68bb1f5dda78 ' ...
%!      'bc03915460ff3923 bb74cbc36bf411d7 bae28f3a8a6a2be2 ba4c364bd2da733d'];
%!   'q_ext', 'double', {1, complex(1.5, 0.1)}, '3fdedf2855a44825';
%!   'q_sca', 'double', {1, complex(1.5, 0.1)}, '3fcab7fe3003ab57';
%!   'q_abs', 'double', {1, complex(1.5, 0.1)}, '3fd183293da2727a';
%!   'asymmetry', 'double', {1, complex(1.5, 0.1)}, '3fca50fe06b97c8b';
%!   'q_pr', 'double', {1, complex(1.5, 0.1)}, '3fdc20048213080a';
%!   'q_back', 'double', {1, complex(1.5, 0.1)}, '3fc6a6b2abdb39a1';
%!   'amplitude_s1', 'double', {1, complex(1.5, 0.1), 0.3}, '3fbb7134c6473e49 bfd18e4270affd9a';
%!   'amplitude_s2', 'double', {1, complex(1.5, 0.1), 0.3}, '3fa46ecd66f085e1 bfb8b2043e1b0bb3';
%!   'mueller_s11', 'double', {1, complex(1.5, 0.1), 0.3}, '3fa8fe8dd62a3ee8';
%!   'mueller_s12', 'double', {1, complex(1.5, 0.1), 0.3}, 'bfa36a14a473ce7a';
%!   'mueller_s33', 'double', {1, complex(1.5, 0.1), 0.3}, '3f9f7a288599005b';
%!   'mueller_s34', 'double', {1, complex(1.5, 0.1), 0.3}, '3f43dd5879b4f800';
%!   'phase_function', 'double', {1, complex(1.5, 0.1), 0.3}, '3fb30e9c9b7f0bbb';
%!   'linear_polarization', 'double', {1, complex(1.5, 0.1), 0.3}, '3fe8db240dc705e8';
%!   'internal_coefficients', 'double', {1, complex(1.5, 0.1)}, ...
%!     ['3feb1a5024bfa7bc 3fe01926adab99be 3fd451fae93825b3 3fca0ddcd997e766 ' ...
%!      '3fc0c265d60faa84 3fb58b361b0f9e08 3fab9e0382b94bfc 3fa1a188287652bd ' ...
%!      '3f9666bcb9d5c65f 3f8c4cb6d43a242e 3f81c21298133e07 3f761e51b2bc5dd2 ' ...
%!      '3f960e917b7ed283 bfa9ae08c98877e7 bfad2012d4efd4c7 bfaa847ddb83483e ' ...
%!      'bfa623677c323790 bfa198c99c72cc4d bf9b15470663bb75 bf945c778d6030fd ' ...
%!      'bf8e12ed8809ea14 bf85e54f3cd8d941 bf7f829abb3d0aab bf7672bc6ef56ec1 ' ...
%!      '3fec4cc584cfd25a 3fe06a223422cc13 3fd3d98a67894f5e 3fc900db85688519 ' ...
%!      '3fbfd4dc06a9fc24 3fb44e49a72241fc 3fa9dfbb2926d6e3 3fa06ec8c023c394 ' ...
%!      '3f94c7e7dc853190 3f8a22a5c8b45a14 3f8053d650289e7c 3f743e881f90f258 ' ...
%!      '3fc3e3a52301804f bfab546bb00969ce bfaf7f169bf84257 bfaba46b74832bc0 ' ...
%!      'bfa68c41d63e321e bfa1a3d7da6fa107 bf9ad588aee3d9dd bf93fe05c5d067b9 ' ...
%!      'bf8d50a69cc18eb3 bf853714166a15eb bf7e601e67549117 bf758b70e81c6f77'];
%!   'forward_amplitude', 'double', {1, complex(1.5, 0.1)}, '3fbedf2855a44826 bfd4d4b5dd7d7a4e';
%!   'back_amplitude', 'double', {1, complex(1.5, 0.1)}, '3fb5daada710c750 bfc89b08a87c5839';
%!   'q_ext_optical_theorem', 'double', {1, complex(1.5, 0.1)}, '3fdedf2855a44826';
%!   'lidar_ratio', 'double', {1, complex(1.5, 0.1)}, '4041207fc3b927ca';
%!   'single_scattering_albedo', 'double', {1, complex(1.5, 0.1)}, '3fdbb1faa720ca2f';
%!   'mean_q_ext', 'double', {[1 2], [1 2], complex(1.5, 0.1)}, '3ffc783d4a153b44';
%!   'mean_q_sca', 'double', {[1 2], [1 2], complex(1.5, 0.1)}, '3ff2a9cb6a0032c9';
%!   'mean_q_abs', 'double', {[1 2], [1 2], complex(1.5, 0.1)}, '3fe39ce3c02a10f5';
%!   'coefficients', 'single', {1, complex(1.5, 0.1)}, ...
%!     ['3fb17770e0000000 3f5e5a1580000000 3f06bb0c00000000 3ea5c74c00000000 ' ...
%!      '3e3b51ace0000000 3dc7ff5860000000 3d4f1a4440000000 3cceef86c0000000 ' ...
%!      '3c4858c680000000 3bbf120e00000000 3b30653960000000 3a9d17a9c0000000 ' ...
%!      'bfc5d926e0000000 bf850e1c60000000 bf31dcddc0000000 bed1952960000000 ' ...
%!      'be665a28c0000000 bdf3cc6be0000000 bd79ceaba0000000 bcf9c69c40000000 ' ...
%!      'bc7459b060000000 bbea090ba0000000 bb5b884620000000 bac877bb20000000 ' ...
%!      '3f81b48940000000 3f2970a7c0000000 3ec8d1c5c0000000 3e5fbd50c0000000 ' ...
%!      '3dec52af20000000 3d729678e0000000 3cf2ada9e0000000 3c6da626a0000000 ' ...
%!      '3be30d5880000000 3b543a28a0000000 3ac209a060000000 3a2b66ef20000000 ' ...
%!      'bf9be56e60000000 bf487c3360000000 bee8b75220000000 be800420e0000000 ' ...
%!      'be0cc9cb80000000 bd92f97580000000 bd131ec460000000 bc8e68afa0000000 ' ...
%!      'bc03913fc0000000 bb74cbb960000000 bae28f4f00000000 ba4c365100000000'];
%!   'q_ext', 'single', {1, complex(1.5, 0.1)}, '3fdedf2820000000';
%!   'q_sca', 'single', {1, complex(1.5, 0.1)}, '3fcab7fd80000000';
%!   'q_abs', 'single', {1, complex(1.5, 0.1)}, '3fd1832960000000';
%!   'asymmetry', 'single', {1, complex(1.5, 0.1)}, '3fca50fe00000000';
%!   'q_pr', 'single', {1, complex(1.5, 0.1)}, '3fdc200460000000';
%!   'q_back', 'single', {1, complex(1.5, 0.1)}, '3fc6a6b280000000';
%!   'amplitude_s1', 'single', {1, complex(1.5, 0.1), 0.3}, '3fbb7134a0000000 bfd18e4240000000';
%!   'amplitude_s2', 'single', {1, complex(1.5, 0.1), 0.3}, '3fa46ecd60000000 bfb8b20400000000';
%!   'mueller_s11', 'single', {1, complex(1.5, 0.1), 0.3}, '3fa8fe8d40000000';
%!   'mueller_s12', 'single', {1, complex(1.5, 0.1), 0.3}, 'bfa36a1440000000';
%!   'mueller_s33', 'single', {1, complex(1.5, 0.1), 0.3}, '3f9f7a27e0000000';
%!   'mueller_s34', 'single', {1, complex(1.5, 0.1), 0.3}, '3f43dd5800000000';
%!   'phase_function', 'single', {1, complex(1.5, 0.1), 0.3}, '3fb30e9ca0000000';
%!   'linear_polarization', 'single', {1, complex(1.5, 0.1), 0.3}, '3fe8db2420000000';
%!   'internal_coefficients', 'single', {1, complex(1.5, 0.1)}, ...
%!     ['3feb1a5080000000 3fe01926a0000000 3fd451fb00000000 3fca0ddd00000000 ' ...
%!      '3fc0c265e0000000 3fb58b3640000000 3fab9e03c0000000 3fa1a18820000000 ' ...
%!      '3f9666bca0000000 3f8c4cb700000000 3f81c212a0000000 3f761e5180000000 ' ...
%!      '3f960e9060000000 bfa9ae08c0000000 bfad2012a0000000 bfaa847e20000000 ' ...
%!      'bfa6236780000000 bfa198c9c0000000 bf9b154740000000 bf945c77e0000000 ' ...
%!      'bf8e12ede0000000 bf85e54fe0000000 bf7f829b20000000 bf7672bca0000000 ' ...
%!      '3fec4cc5e0000000 3fe06a2240000000 3fd3d98a80000000 3fc900dba0000000 ' ...
%!      '3fbfd4dc20000000 3fb44e49a0000000 3fa9dfbb20000000 3fa06ec8c0000000 ' ...
%!      '3f94c7e7e0000000 3f8a22a600000000 3f8053d680000000 3f743e8800000000 ' ...
%!      '3fc3e3a540000000 bfab546c20000000 bfaf7f16e0000000 bfaba46ba0000000 ' ...
%!      'bfa68c4200000000 bfa1a3d7c0000000 bf9ad588a0000000 bf93fe05c0000000 ' ...
%!      'bf8d50a6a0000000 bf85371480000000 bf7e601ee0000000 bf758b7120000000'];
%!   'forward_amplitude', 'single', {1, complex(1.5, 0.1)}, '3fbedf2820000000 bfd4d4b5a0000000';
%!   'back_amplitude', 'single', {1, complex(1.5, 0.1)}, '3fb5daad80000000 bfc89b0880000000';
%!   'q_ext_optical_theorem', 'single', {1, complex(1.5, 0.1)}, '3fdedf2820000000';
%!   'lidar_ratio', 'single', {1, complex(1.5, 0.1)}, '4041207fe0000000';
%!   'single_scattering_albedo', 'single', {1, complex(1.5, 0.1)}, '3fdbb1fa20000000';
%!   'mean_q_ext', 'single', {[1 2], [1 2], complex(1.5, 0.1)}, '3ffc783ce0000000';
%!   'mean_q_sca', 'single', {[1 2], [1 2], complex(1.5, 0.1)}, '3ff2a9cb40000000';
%!   'mean_q_abs', 'single', {[1 2], [1 2], complex(1.5, 0.1)}, '3fe39ce340000000';
%! };
%! for k = 1:size(cases, 1)
%!   fn = str2func(['ricemath.mie.', cases{k, 1}]);
%!   args = cellfun(str2func(cases{k, 2}), cases{k, 3}, 'UniformOutput', false);
%!   if any(strcmp(cases{k, 1}, {'coefficients', 'internal_coefficients'}))
%!     [a, b] = fn(args{:});
%!     got = [real(a(:)); imag(a(:)); real(b(:)); imag(b(:))];
%!   else
%!     out = fn(args{:});
%!     got = real(out(:));
%!     if ~isreal(out)
%!       got = [got; imag(out(:))];
%!     end
%!   end
%!   want = strsplit(cases{k, 4}, ' ');
%!   assert(num2hex(double(got)), char(want));
%!   assert(class(got), cases{k, 2});
%! end

%!test
%! % Work-backed calls preserve matrix shapes and broadcast scalar arguments.
%! xs = [1 2; 3 4];
%! out = ricemath.mie.q_ext(xs, 1.5 + 0.1i);
%! assert(size(out), size(xs));
%! assert(out(2, 2), ricemath.mie.q_ext(4, 1.5 + 0.1i));
%! assert(size(ricemath.mie.q_ext(zeros(0, 3), 1.5)), [0 3]);
%! a = ricemath.mie.mean_q_sca([1 2], [1; 2], single(1.5));
%! b = ricemath.mie.mean_q_sca(single([1; 2]), single([1 2]), 1.5);
%! assert(class(a), 'single');
%! assert(num2hex(a), num2hex(b));

%!test
%! % Empty slices, matrices, complex slices, and coefficient arrays are rejected.
%! invalid = {@() ricemath.mie.mean_q_ext([], [], 1.5), ...
%!            @() ricemath.mie.mean_q_ext(ones(2), ones(2), 1.5), ...
%!            @() ricemath.mie.mean_q_ext([1 2i], [1 2], 1.5), ...
%!            @() ricemath.mie.coefficients([1 2], 1.5), ...
%!            @() ricemath.mie.internal_coefficients(1, [1.5 1.6]), ...
%!            @() ricemath.mie.q_ext([1 2], [1.5 1.6 1.7])};
%! for k = 1:numel(invalid)
%!   id = '';
%!   try
%!     invalid{k}();
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:mie:invalid_input');
%! end

%!test
%! % Every work-buffer wrapper rejects incompatible broadcast lengths.
%! angular = {'amplitude_s1', 'amplitude_s2', 'mueller_s11', 'mueller_s12', ...
%!            'mueller_s33', 'mueller_s34', 'phase_function', 'linear_polarization'};
%! names = [angular, {'forward_amplitude', 'back_amplitude', 'q_ext_optical_theorem', ...
%!                   'asymmetry', 'q_pr', 'q_back', 'lidar_ratio', 'q_ext', 'q_sca', ...
%!                   'q_abs', 'single_scattering_albedo'}];
%! for name = names
%!   fn = str2func(['ricemath.mie.', name{1}]);
%!   args = {[1 2], [1.5 1.6 1.7]};
%!   if any(strcmp(name{1}, angular))
%!     args{3} = 0.3;
%!   end
%!   id = '';
%!   try
%!     fn(args{:});
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:mie:invalid_input');
%! end

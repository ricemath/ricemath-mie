function test_uncertain()
    % TEST_UNCERTAIN Measured scalar structs; run with test('test_uncertain').
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_uncertain'')');
end

%!function args = measured_args(name, v, sd, measured)
%!  % Builds the call arguments; a complex index takes the last two slots.
%!  heads = {'rayleigh_q', 'anomalous', 'relative_index'};
%!  cplx = numel(v) == 3 && any(cellfun(@(h) strncmp(name, h, numel(h)), heads));
%!  if cplx
%!    if strncmp(name, 'relative_index', 14)
%!      parts = {complex(v(1), v(2)), v(3)};
%!      devs = {complex(sd(1), sd(2)), sd(3)};
%!    else
%!      parts = {v(1), complex(v(2), v(3))};
%!      devs = {sd(1), complex(sd(2), sd(3))};
%!    end
%!  else
%!    parts = num2cell(v);
%!    devs = num2cell(sd);
%!  end
%!  args = parts;
%!  for k = 1:numel(parts)
%!    if measured(k)
%!      args{k} = struct('value', parts{k}, 'std_dev', devs{k});
%!    end
%!  end
%!endfunction

%!test
%! % Given the reference table, measured structs give its gradient and the plain value bits.
%! fid = fopen(fullfile(fileparts(which('test_uncertain')), '..', '..', 'tests', 'data', ...
%!                      'uncertain_reference.tsv'));
%! rows = {};
%! while true
%!   line = fgetl(fid);
%!   if ~ischar(line), break; end
%!   if isempty(line) || line(1) == '#', continue; end
%!   rows(end + 1, :) = strsplit(line, "\t");
%! end
%! fclose(fid);
%! names = unique(rows(:, 1));
%! checked = 0;
%! for n = 1:numel(names)
%!   mine = rows(strcmp(rows(:, 1), names{n}), :);
%!   inputs = unique(mine(:, 2));
%!   for i = 1:numel(inputs)
%!     v = cellfun(@str2double, strsplit(inputs{i}, ';'));
%!     sd = 1e-3 * (1 + abs(v));
%!     all = true(1, numel(v));
%!     base = regexprep(names{n}, '_(re|im)$', '');
%!     part = regexp(names{n}, '_(re|im)$', 'tokens', 'once');
%!     f = str2func(['ricemath.mie.', base]);
%!     args = measured_args(base, v, sd, all);
%!     r = f(args{:});
%!     plain = measured_args(base, v, sd, ~all);
%!     p = f(plain{:});
%!     if ~isempty(part)
%!       r = r.(part{1});
%!       p = real(p) * strcmp(part{1}, 're') + imag(p) * strcmp(part{1}, 'im');
%!     end
%!     assert(typecast(r.value, 'uint64') == typecast(p, 'uint64'));
%!     sel = strcmp(mine(:, 2), inputs{i});
%!     idx = cellfun(@str2double, mine(sel, 3)) + 1;
%!     ref = cellfun(@str2double, mine(sel, 4));
%!     for j = 1:numel(idx)
%!       assert(abs(r.gradient(idx(j)) - ref(j)) <= 1e-9 * max(1, abs(ref(j))));
%!       checked = checked + 1;
%!     end
%!     assert(abs(r.std_dev - norm(r.gradient .* sd)) <= 1e-12 * max(1, r.std_dev));
%!   end
%! end
%! assert(checked > 20);
%!test
%! % Given an exact input among records, it contributes zero; all-exact structs give zero.
%! r = ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), 0.55, 1.33);
%! assert(r.std_dev, abs(r.gradient(1)) * 0.01, 1e-15);
%! z = ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0), 0.55, 1.33);
%! assert(z.std_dev, 0);
%! assert(z.value, ricemath.mie.size_parameter(0.5, 0.55, 1.33));
%!test
%! % Given a plain call, the result is a plain number of the same class.
%! assert(class(ricemath.mie.size_parameter(0.5, 0.55, 1.33)), 'double');
%! assert(class(ricemath.mie.size_parameter(single(0.5), 0.55, 1.33)), 'single');
%!test
%! % Given invalid inputs, the gateway names the reason.
%! bad = {struct('value', 0.5, 'std_dev', -1), struct('value', 0.5, 'std_dev', Inf), ...
%!        struct('value', 0.5, 'std_dev', NaN)};
%! for k = 1:numel(bad)
%!   try
%!     ricemath.mie.size_parameter(bad{k}, 0.55, 1.33);
%!     error('not reached');
%!   catch e
%!     assert(e.identifier, 'ricemath:mie:bad_std_dev');
%!     assert(~isempty(strfind(e.message, 'std_dev')));
%!   end
%! end
%! try
%!   ricemath.mie.size_parameter(repmat(struct('value', 0.5, 'std_dev', 1), 1, 2), 0.55, 1.33);
%!   error('not reached');
%! catch e
%!   assert(e.identifier, 'ricemath:mie:invalid_input');
%! end
%! try
%!   ricemath.mie.size_parameter(struct('value', -0.5, 'std_dev', 0.1), 0.55, 1.33);
%!   error('not reached');
%! catch e
%!   assert(e.identifier, 'ricemath:mie:invalid_input');
%! end
%!test
%! % Given an interval that leaves the range, the call returns the result and warns.
%! lastwarn('');
%! r = ricemath.mie.rayleigh_phase(struct('value', 0.999, 'std_dev', 0.01));
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:mie:near_limit');
%! assert(~isempty(strfind(msg, 'mu')));
%! assert(isfinite(r.value) && isfinite(r.std_dev));
%!test
%! % Given a complex result, each part has value, std_dev and gradient.
%! r = ricemath.mie.relative_index(struct('value', 1.5 + 0.1i, 'std_dev', 0.01), 1.0);
%! assert(isfield(r.re, 'gradient') && isfield(r.im, 'std_dev'));

function test_replay()
    % TEST_REPLAY Replay native results through public wrappers, comparing every bit.
    %   Copyright (c) 2026 Kevin J. Rice
    file = getenv('RICEMATH_MIE_RESULTS');
    assert(~isempty(file), 'RICEMATH_MIE_RESULTS must name the native fixture results');
    fid = fopen(file, 'r');
    assert(fid >= 0, 'cannot open RICEMATH_MIE_RESULTS');
    close_file = onCleanup(@() fclose(fid));
    data = textscan(fid, '%s', 'Delimiter', char(10), 'Whitespace', '');
    lines = data{1};
    count = 0;
    counts = [0 0];
    ending = [];
    seen = {};
    differences = {};
    for line = 1:numel(lines)
        text = lines{line};
        if strncmp(text, 'END ', 4)
            assert(isempty(ending), 'duplicate END');
            assert(~isempty(regexp(text, '^END [0-9]+$', 'once')), 'invalid END');
            ending = str2double(text(5:end));
            continue
        end
        assert(isempty(ending), 'row after END');
        fields = strsplit(text, char(9));
        if numel(fields) ~= 9 || ~strcmp(fields{1}, 'R')
            error('invalid R row');
        end
        precision = find(strcmp(fields{2}, {'f64', 'f32'}));
        assert(~isempty(precision), 'unknown precision');
        count = count + 1;
        counts(precision) = counts(precision) + 1;
        seen{end + 1} = fields{3};
        try
            replay_row(fields);
        catch err
            differences{end + 1} = sprintf('line %d %s %s: %s', ...
                                           line, fields{3}, fields{4}, err.message);
        end
    end
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            count, counts(1), counts(2), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(~isempty(ending), 'missing END');
    assert(count == ending, 'END count');
    assert(isequal(counts, [8230 7845]), 'native producer coverage');
    coverage(unique(seen));
    assert(isempty(differences), 'native fixture replay differs');
end

function replay_row(f)
    encoded = reshape([f{5}, ','], 17, []).';
    values = hex2num(encoded(:, 1:16));
    if strcmp(f{2}, 'f32')
        values = single(values);
    end
    name = f{3};
    args = num2cell(values.');
    if strcmp(name, 'relative_index')
        args = {complex(values(1), values(2)), values(3)};
    elseif numel(values) >= 3 && ~strcmp(name, 'size_parameter')
        args = [{values(1), complex(values(2), values(3))}, args(4:end)];
    end
    fn = str2func(['ricemath.mie.', name]);
    if strcmp(name, 'coefficients')
        [a, b, err] = fn(args{:});
        out = [];
        if isempty(err)
            selection = strsplit(f{6}, ':');
            assert(numel(selection), 2);
            n = str2double(selection{1});
            assert(n >= 1 && n <= numel(a) && n == fix(n));
            assert(ismember(selection{2}, {'a', 'b'}));
            columns = {a, b};
            column = columns{1 + strcmp(selection{2}, 'b')};
            out = [numel(a), double(real(column(n))), double(imag(column(n)))];
        end
    else
        if ~strcmp(f{6}, '-')
            error('unexpected selection');
        end
        [out, err] = fn(args{:});
        if numel(f{8}) == 33
            out = [double(real(out)), double(imag(out))];
        end
    end
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
    end
    if status ~= str2double(f{7}) || ~strcmp(field, f{9})
        error('status or detail field differs');
    end
    if status == 0
        if ~isempty(err) || strcmp(f{8}, '-')
            error('missing result bits or unexpected error');
        end
        got = num2hex(double(out(:)));
        if ~strcmp(reshape(got.', 1, []), strrep(f{8}, ',', ''))
            error('result bits differ');
        end
    else
        if ~isempty(out) || ~strcmp(f{8}, '-')
            error('unexpected error result');
        end
    end
end

function coverage(seen)
    bound = ricemath_mie_mex('functions');
    without_rows = {'anomalous_diffraction_q_abs', 'anomalous_diffraction_q_ext', ...
                    'back_amplitude', 'efficiency_from_cross_section', 'forward_amplitude', ...
                    'henyey_greenstein_phase', 'henyey_greenstein_sample', ...
                    'internal_coefficients', 'lidar_ratio', 'mass_extinction_coefficient', ...
                    'mean_q_abs', 'mean_q_ext', 'mean_q_sca', 'q_ext_optical_theorem', ...
                    'radius_from_size_parameter', 'rayleigh_phase', 'rayleigh_phase_sample', ...
                    'rayleigh_q_back', 'rayleigh_q_ext_second_order', ...
                    'single_scattering_albedo', 'wavelength_from_size_parameter'};
    assert(isequal(sort(setdiff(bound, seen)), sort(without_rows)), ...
           'bindings without native rows changed');
    assert(isempty(setdiff(seen, bound)), 'native functions without bindings changed');
end

%!test
%! % Given native R rows, every wrapper matches status, result bits and detail field.
%! test_replay();

%!test
%! % Given no results variable, replay fails with the variable name before reading.
%! saved = getenv('RICEMATH_MIE_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_MIE_RESULTS', saved));
%! setenv('RICEMATH_MIE_RESULTS', '');
%! caught = false;
%! try
%!   test_replay();
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'RICEMATH_MIE_RESULTS')));
%! end
%! assert(caught);

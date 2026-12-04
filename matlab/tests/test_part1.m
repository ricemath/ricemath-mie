function test_part1()
    % TEST_PART1 Tests of the MEX gateway and the generated wrappers; run them with test().
    %   The expected bits are the native Rust results that the gate writes to the file named by
    %   RICEMATH_MIE_RESULTS (target/matlab/fixture_results.tsv); no value is typed here.
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test(''test_part1'')');
end

%!function row = fixture_row(precision, name)
%!  file = getenv('RICEMATH_MIE_RESULTS');
%!  lines = strsplit(fileread(file), "\n");
%!  prefix = ['R', char(9), precision, char(9), name, char(9)];
%!  row = [];
%!  for k = 1:numel(lines)
%!    if strncmp(lines{k}, prefix, numel(prefix))
%!      f = strsplit(lines{k}, char(9));
%!      if strcmp(f{7}, '0')
%!        row.args = hex_values(f{5});
%!        row.want = hex_values(f{8});
%!        return
%!      end
%!    end
%!  end
%!  error('no fixture row for %s %s', precision, name);
%!endfunction

%!function v = hex_values(text)
%!  parts = strsplit(text, ',');
%!  v = zeros(1, numel(parts));
%!  for k = 1:numel(parts)
%!    v(k) = hex2num(parts{k});
%!  end
%!endfunction

%!function same = same_bits(a, b)
%!  same = isequal(typecast(double(a(:)), 'uint8'), typecast(double(b(:)), 'uint8'));
%!endfunction

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_part1'))));
%!endfunction

%!test
%! % size_parameter (module physical) gives the Rust bits
%! row = fixture_row('f64', 'size_parameter');
%! out = ricemath.mie.size_parameter(row.args(1), row.args(2), row.args(3));
%! assert(same_bits(out, row.want));

%!test
%! % rayleigh_q_ext (module rayleigh), complex m given as a real number with zero imaginary part
%! row = fixture_row('f64', 'rayleigh_q_ext');
%! out = ricemath.mie.rayleigh_q_ext(row.args(1), complex(row.args(2), row.args(3)));
%! assert(same_bits(out, row.want));

%!test
%! % terms (module coefficients): double and single
%! row = fixture_row('f64', 'terms');
%! assert(same_bits(ricemath.mie.terms(row.args(1)), row.want));
%! row = fixture_row('f32', 'terms');
%! out = ricemath.mie.terms(single(row.args(1)));
%! assert(class(out), 'single');
%! assert(same_bits(out, row.want));

%!test
%! % single input calls the _f32 export and gives single
%! row = fixture_row('f32', 'size_parameter');
%! out = ricemath.mie.size_parameter(single(row.args(1)), single(row.args(2)), ...
%!                                   single(row.args(3)));
%! assert(class(out), 'single');
%! assert(same_bits(out, row.want));

%!test
%! % complex result: relative_index keeps the real and imaginary parts
%! row = fixture_row('f64', 'relative_index');
%! out = ricemath.mie.relative_index(complex(row.args(1), row.args(2)), row.args(3));
%! assert(same_bits([real(out), imag(out)], row.want));

%!test
%! % broadcast keeps the input shape; a scalar expands against an array
%! mu = [0.1 0.2 0.3; 0.4 0.5 0.6];
%! out = ricemath.mie.rayleigh_phase(mu);
%! assert(size(out), size(mu));
%! assert(same_bits(out(2, 3), ricemath.mie.rayleigh_phase(0.6)));
%! out = ricemath.mie.henyey_greenstein_phase(0.5, mu);
%! assert(size(out), size(mu));
%! assert(same_bits(out(1, 2), ricemath.mie.henyey_greenstein_phase(0.5, 0.2)));
%! assert(size(ricemath.mie.rayleigh_phase(zeros(0, 3))), [0 3]);

%!test
%! % one invalid input throws its identifier
%! id = '';
%! try
%!   ricemath.mie.size_parameter(-1, 0.5, 1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:mie:invalid_input');
%! id = '';
%! try
%!   ricemath.mie.henyey_greenstein_phase([1 2], [1 2 3]);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:mie:invalid_input');

%!test
%! % version equals the version of Cargo.toml
%! text = fileread(fullfile(repo_root(), 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.mie.version(), tok{1});

%!test
%! % every name of gen_mex.py --list has a wrapper and is a gateway function
%! gen = fullfile(repo_root(), 'tools', 'matlab', 'gen_mex.py');
%! [status, listing] = system(sprintf('python3 -I "%s" --list', gen));
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! folder = fullfile(repo_root(), 'matlab', 'generated', '+ricemath', '+mie');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{k}, '.m']), 'file'), 2);
%! end
%! bound = ricemath_mie_mex('functions');
%! assert(sort(bound(:)), sort(names(:)));

%!test
%! % Given command-only exports, extra inputs and extra outputs have observable errors.
%! for cmd = {'version', 'functions'}
%!   id = '';
%!   try
%!     ricemath_mie_mex(cmd{1}, 1);
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:mie:invalid_input');
%!   id = '';
%!   try
%!     [a, b] = ricemath_mie_mex(cmd{1});
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:mie:invalid_input');
%! end

%!test
%! % Given an invalid radius, the C detail names the field and gives the reason.
%! message = '';
%! try
%!   ricemath.mie.size_parameter(-1, 0.5, 1);
%! catch err
%!   message = err.message;
%! end
%! assert(~isempty(strfind(message, 'invalid input radius:')));
%! assert(~isempty(strfind(message, 'must be finite and greater than 0')));

%!test
%! % Given an N-dimensional single array, broadcast preserves its shape and precision.
%! mu = reshape(single(linspace(-1, 1, 12)), [2 3 2]);
%! out = ricemath.mie.henyey_greenstein_phase(0.5, mu);
%! assert(size(out), size(mu));
%! assert(class(out), 'single');
%! for k = 1:numel(mu)
%!   assert(num2hex(out(k)), num2hex(ricemath.mie.henyey_greenstein_phase(0.5, mu(k))));
%! end

%!test
%! % Given the header and generated wrappers, --check confirms exact agreement.
%! gen = fullfile(repo_root(), 'tools', 'matlab', 'gen_mex.py');
%! [status, output] = system(sprintf('python3 -I "%s" --check', gen));
%! assert(status, 0);
%! assert(output, '');

%!test
%! % Given changed or stale generated files, the generator rejects each with a diff.
%! gen = fullfile(repo_root(), 'tools', 'matlab', 'gen_mex.py');
%! code = {
%!   'import contextlib, importlib.util, io, sys, tempfile'
%!   'from pathlib import Path'
%!   'spec = importlib.util.spec_from_file_location("gen_mex", sys.argv[1])'
%!   'm = importlib.util.module_from_spec(spec)'
%!   'spec.loader.exec_module(m)'
%!   'with tempfile.TemporaryDirectory() as tmp:'
%!   '    m.ROOT = Path(tmp)'
%!   '    m.OUT = m.ROOT / "matlab/generated"'
%!   '    files, _, _ = m.build()'
%!   '    for p, text in files.items():'
%!   '        p.parent.mkdir(parents=True, exist_ok=True)'
%!   '        p.write_text(text, encoding="utf-8")'
%!   '    assert m.check(files) == 0'
%!   '    p = next(p for p in files if p.suffix == ".m")'
%!   '    p.write_text(files[p] + "% simulated hand edit\n", encoding="utf-8")'
%!   '    out = io.StringIO()'
%!   '    with contextlib.redirect_stdout(out):'
%!   '        assert m.check(files) == 1'
%!   '    assert "--- a/" in out.getvalue()'
%!   '    assert "-% simulated hand edit" in out.getvalue()'
%!   '    p.write_text(files[p], encoding="utf-8")'
%!   '    (m.OUT / "stale.m").write_text("% stale wrapper\n", encoding="utf-8")'
%!   '    out = io.StringIO()'
%!   '    with contextlib.redirect_stdout(out):'
%!   '        assert m.check(files) == 1'
%!   '    assert "+++ /dev/null" in out.getvalue()'
%!   '    assert "-% stale wrapper" in out.getvalue()'
%! };
%! cmd = sprintf('python3 -I - "%s" <<''PY''\n%s\nPY', gen, strjoin(code, "\n"));
%! [status, output] = system(cmd);
%! assert(status, 0, output);

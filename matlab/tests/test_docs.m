function test_docs()
    % TEST_DOCS Checked document example and public API coverage; run with test().
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_docs'')');
end

%!function compare_lines(want, got)
%!  a = strsplit(strtrim(want), "\n");
%!  b = strsplit(strtrim(got), "\n");
%!  for k = 1:max(numel(a), numel(b))
%!    assert(k <= numel(a) && k <= numel(b), 'example output line %d: missing line', k);
%!    assert(strcmp(a{k}, b{k}), 'example output line %d: expected "%s", got "%s"', ...
%!           k, a{k}, b{k});
%!  end
%!endfunction

%!test
%! % Given the example, running it must reproduce the document's marked output and code.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fullfile(root, 'matlab', 'examples', 'example.m');
%! code = regexp(doc, '```matlab\n([^`]+)```', 'tokens');
%! assert(any(cellfun(@(c) strcmp(c{1}, fileread(script)), code)));
%! block = regexp(doc, ['<!-- expected output of matlab/examples/example.m -->\s*', ...
%!                       '```text\n([^`]+)```'], 'tokens', 'once');
%! assert(~isempty(block), 'document expected output block is missing');
%! output = evalc('eval(fileread(script))');
%! compare_lines(block{1}, output);
%! % A changed output must be rejected with its line number.
%! caught = false;
%! try
%!   compare_lines(block{1}, ['changed', output]);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'line 1')));
%! end
%! assert(caught);

%!test
%! % Given the generator list, every public function must appear in the API table.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [status, listing] = system(sprintf('python3 -I "%s" --list', ...
%!                           fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
%! assert(status, 0);
%! for name = strsplit(strtrim(listing), "\n")
%!   assert(~isempty(strfind(doc, ['`ricemath.mie.', name{1}, '('])), ...
%!          'missing API function %s', name{1});
%! end

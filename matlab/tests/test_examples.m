function test_examples()
    % TEST_EXAMPLES Run each example block of docs/matlab.md; run with test().
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_examples'')');
end

%!test
%! % Given each example block of the page, running it must print the text block after it.
%! root = fileparts(fileparts(fileparts(which('test_examples'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! pairs = regexp(doc, ['```matlab\n([^`]*)```\n\nPrinted result:\n\n', ...
%!                      '```text\n([^`]*)```'], 'tokens');
%! assert(numel(pairs) >= 46, 'every function needs an example');
%! for k = 1:numel(pairs)
%!   got = evalc(pairs{k}{1});
%!   assert(strcmp(strtrim(got), strtrim(pairs{k}{2})), ...
%!          'example %d: expected "%s", got "%s"', k, pairs{k}{2}, got);
%! end

function test_pkg()
    % TEST_PKG Temporary binary package installation; run with test().
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_pkg'')');
end

%!test
%! % Given a built MEX, a fresh Octave installs and loads only from a temporary prefix.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! archive = build_pkg(fullfile(folder, 'build'), which('ricemath_mie_mex'));
%! assert(exist(archive, 'file'), 2);
%! code = sprintf([...
%!   'pkg(''prefix'', ''%s/prefix'', ''%s/arch''); ' ...
%!   'pkg(''local_list'', ''%s/local.mat''); ' ...
%!   'pkg(''global_list'', ''%s/global.mat''); ' ...
%!   'pkg(''install'', ''-local'', ''%s''); ' ...
%!   'cleanup = onCleanup(@() pkg(''uninstall'', ''-local'', ''ricemath-mie'')); ' ...
%!   'pkg(''load'', ''ricemath-mie''); ' ...
%!   'assert(strncmp(which(''ricemath_mie_mex''), ''%s'', %d)); ' ...
%!   'assert(strncmp(which(''ricemath.mie.terms''), ''%s'', %d)); ' ...
%!   'assert(ricemath.mie.terms(1), 12); ' ...
%!   'assert(strcmp(ricemath.mie.version(), ''%s'')); ' ...
%!   'pkg(''unload'', ''ricemath-mie''); clear cleanup;'], ...
%!   folder, folder, folder, folder, archive, folder, numel(folder), ...
%!   folder, numel(folder), ricemath.mie.version());
%! % A separate process has no checkout paths or preloaded gateway and cannot alter our pkg state.
%! command = sprintf('XDG_CONFIG_HOME="%s/config" octave --no-gui --norc --quiet --eval "%s"', ...
%!                   folder, code);
%! [status, output] = system(command);
%! assert(status, 0, output);
%! assert(~exist(fullfile(root, 'matlab', 'pkg', 'INDEX'), 'file'));
%! clear restore_path;
%! assert(path(), old_path);
%! clear cleanup;
%! assert(~exist(folder, 'dir'));

%!test
%! % Given an output directory in the checkout, reject it before writing any package files.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! caught = false;
%! try
%!   build_pkg(fullfile(root, 'matlab', 'pkg'), which('ricemath_mie_mex'));
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:pkg:path');
%! end
%! assert(caught);

function test_pkg()
    % TEST_PKG Temporary binary package installation; run with test().
    %   Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run with test(''test_pkg'')');
end

%!function restore_package(old_path, prefix, arch, local, global_list, folder)
%!  installed = pkg('list');
%!  if any(cellfun(@(p) strcmp(p.name, 'ricemath-mie'), installed))
%!    pkg('unload', 'ricemath-mie');
%!    pkg('uninstall', '-local', 'ricemath-mie');
%!  end
%!  pkg('prefix', prefix, arch);
%!  pkg('local_list', local);
%!  pkg('global_list', global_list);
%!  path(old_path);
%!  clear ricemath_mie_mex;
%!  if exist(folder, 'dir')
%!    rmdir(folder, 's');
%!  end
%!endfunction

%!test
%! % Given a built MEX, install and load only from a temporary prefix, then restore state.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! old_path = path();
%! [prefix, arch] = pkg('prefix');
%! local = pkg('local_list');
%! global_list = pkg('global_list');
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() restore_package(old_path, prefix, arch, local, ...
%!                                        global_list, folder));
%! pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'local.mat'));
%! pkg('global_list', fullfile(folder, 'global.mat'));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! mex_file = which('ricemath_mie_mex');
%! archive = build_pkg(fullfile(folder, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!        fileparts(mex_file));
%! clear ricemath_mie_mex;
%! pkg('load', 'ricemath-mie');
%! assert(strncmp(which('ricemath_mie_mex'), folder, numel(folder)));
%! assert(strncmp(which('ricemath.mie.terms'), folder, numel(folder)));
%! assert(ricemath.mie.terms(1), 12);
%! description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! assert(~isempty(strfind(description, ['Version: ', ricemath.mie.version()])));
%! assert(~exist(fullfile(root, 'matlab', 'pkg', 'INDEX'), 'file'));
%! clear cleanup;
%! assert(~exist(folder, 'dir'));
%! assert(path(), old_path);

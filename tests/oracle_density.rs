//! Standard-library checks of the oracle's density grids and output safeguards.

use std::process::Command;

#[test]
fn density_grids_and_output_safeguards() {
    // Extract helpers without importing the optional oracle dependencies.
    let script = r"
import ast
import math
import itertools
import pathlib
import struct
import argparse

source = pathlib.Path('tools/oracle/gen_fixtures.py').read_text()
names = {'dense_grid', 'density_orders', 'parse_args'}
tree = ast.parse(source)
helpers = ast.Module(body=[n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names], type_ignores=[])
assert len(helpers.body) == len(names), 'density helpers must exist'
ns = dict(math=math, itertools=itertools, pathlib=pathlib, argparse=argparse,
          FIX=pathlib.Path('tests/fixtures').resolve(),
          f32=lambda x: struct.unpack('f', struct.pack('f', x))[0])
exec(compile(helpers, '<density helpers>', 'exec'), ns)
grid = ns['dense_grid']
for points in ([1., 2., 5.], [1., .5, 0., -1.], [(1.5, 0.), (.2, 3.), (10., 10.)]):
    assert grid(points, 1) == points
    for density in (2, 10):
        dense = grid(points, density)
        assert len(dense) == len(points) * density
        assert len(set(dense)) == len(dense)
        assert set(points) <= set(dense)
        for point in dense:
            p = point if isinstance(point, tuple) else (point,)
            assert any(all(min(a, b) <= v <= max(a, b) for v, a, b in zip(p,
                left if isinstance(left, tuple) else (left,),
                right if isinstance(right, tuple) else (right,)))
                for left, right in zip(points, points[1:]))
# Exercise the actual size, index and angle grids as well as the synthetic cases.
for node in tree.body:
    if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id in
        {'X_GRID', 'X_BIG', 'M_GRID', 'BIG_CASES', 'MU_GRID'} for t in node.targets):
        exec(compile(ast.Module(body=[node], type_ignores=[]), '<grids>', 'exec'), ns)
for name in ('X_GRID', 'X_BIG', 'M_GRID', 'MU_GRID'):
    base = ns[name]
    assert grid(base, 1) == base
    dense = grid(base, 10)
    assert len(dense) == 10 * len(base), name
    assert len(dense) == len(set(dense)), name
    assert set(base) <= set(dense), name
assert grid([1.], 10) == [1.]  # A singleton has no interval to subdivide.
assert grid([1., ns['f32'](1. + 2. ** -23)], 10) == [1., ns['f32'](1. + 2. ** -23)]
orders = ns['density_orders']
for maximum in (3, 12, 100, 10175):
    base = sorted({1, min(3, maximum), maximum})
    assert orders(base, maximum, 1) == base
    dense = orders(base, maximum, 10)
    assert set(base) <= set(dense)
    assert len(dense) == min(maximum, len(base) * 10)
    assert all(1 <= n <= maximum for n in dense)
parse = ns['parse_args']
assert parse(['--date', '2026-11-30']).density == 1
assert parse(['--date', '2026-11-30', '--density', '10', '--out', 'target/dense']).density == 10
for flags in (['--density', '0'], ['--density', '-1'], ['--density', '1.5'],
              ['--density', '10'], ['--density', '10', '--out', 'tests/fixtures'],
              ['--density', '10', '--out', 'tests/fixtures/nested'],
              ['--density', '10', '--out', 'tests/fixtures/../fixtures']):
    try:
        parse(['--date', '2026-11-30'] + flags)
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError(flags)
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .unwrap_or_else(|error| panic!("python3 failed: {error}"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

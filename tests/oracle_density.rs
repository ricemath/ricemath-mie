//! Standard-library checks of the oracle's density grids and output safeguards.

use std::process::Command;

// Extract helpers without importing the optional oracle dependencies.
const DENSITY_CHECKS: &str = r"
import ast
import math
import itertools
import pathlib
import struct
import argparse
from collections.abc import Callable
from types import SimpleNamespace

source = pathlib.Path('tools/oracle/gen_fixtures.py').read_text()
names = {'_interpolate', 'dense_grid', 'parse_args', 'header', 'coef_orders', 'all_values'}
tree = ast.parse(source)
helpers = ast.Module(body=[n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names], type_ignores=[])
assert len(helpers.body) == len(names), 'density helpers must exist'
ns = dict(math=math, itertools=itertools, pathlib=pathlib, argparse=argparse, Callable=Callable,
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
        {'X_GRID', 'X_BIG', 'M_GRID', 'BIG_CASES', 'MU_GRID', 'SUMS', 'ANGLE'} for t in node.targets):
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
orders = ns['coef_orders']
for maximum in (3, 12, 100, 10175):
    base = orders(1., maximum, 1)
    dense = orders(1., maximum, 10)
    assert set(base) <= set(dense)
    assert len(dense) == min(maximum, len(base) * 10)
    assert all(1 <= n <= maximum for n in dense)
# Verify sampled rows, not just grid lengths, using inexpensive coefficient/angle doubles.
ns['F'] = SimpleNamespace(n_max=lambda x: int(x + 8 * math.cbrt(x) + 3),
    sums=lambda *args: ({n: 1. for n in ns['SUMS']}, {n: 1. for n in ns['SUMS']}, 1., 1.),
    angle_values=lambda *args: ({n: 1. for n in ns['ANGLE']}, {n: 1. for n in ns['ANGLE']}), DPS=50)
for x in ns['X_GRID'] + ns['X_BIG']:
    coefficients = [1.] * (ns['F'].n_max(x) + 1)
    coefs = (coefficients, coefficients, coefficients)
    base, _ = ns['all_values'](x, coefs, None)
    dense, _ = ns['all_values'](x, coefs, None, density=10)
    assert set(base) <= set(dense)
    assert sum(k[0] == 'coefficients' for k in dense) == min(len(coefficients) - 1,
        10 * sum(k[0] == 'coefficients' for k in base) // 2) * 2
    for name in ns['ANGLE']:
        assert sum(k[0] == name for k in dense) == 10 * sum(k[0] == name for k in base)
# Rayleigh and physical grids also have K times as many original samples as subsets.
for node in tree.body:
    if isinstance(node, ast.FunctionDef) and node.name in {'rayleigh_rows', '_physical_tables'}:
        target = 'xs' if node.name == 'rayleigh_rows' else 'grid'
        assignment = next(n for n in node.body if isinstance(n, ast.Assign) and
            any(isinstance(t, ast.Name) and t.id == target for t in n.targets))
        exec(compile(ast.Module(body=[assignment], type_ignores=[]), '<family grids>', 'exec'), ns)
        grids = [ns['xs']] if target == 'xs' else ns['grid'].values()
        for base in grids:
            assert grid(base, 1) == base
            assert set(base) <= set(grid(base, 10))
            assert len(grid(base, 10)) == 10 * len(base)
ns.update(VERSION='test', X_DROP=1e-6, platform=SimpleNamespace(python_version=lambda: 'test'))
ns.update({name: SimpleNamespace(__version__='test') for name in ('mp', 'np', 'scipy')})
header_args = SimpleNamespace(date='test', density=1)
base_header = ns['header']((0, 0., 0, 0), {}, header_args, is32=False)
header_args.density = 10
dense_header = ns['header']((0, 0., 0, 0), {}, header_args, is32=False)
assert dense_header == ['# density: 10'] + base_header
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

#[test]
fn density_grids_and_output_safeguards() {
    // The generator is a repository tool: skip, with the reason, when python3 is missing.
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
    {
        use std::io::Write;
        writeln!(std::io::stderr(), "SKIPPED: python3 is not available").unwrap();
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", DENSITY_CHECKS])
        .output()
        .unwrap_or_else(|error| panic!("python3 failed: {error}"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

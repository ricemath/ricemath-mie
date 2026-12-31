# Assistant function catalog

`functions.json` describes the 23 plain public functions exported by `pyrmathmie`.
Each `_f32` twin is listed in `forms`. The Python package does not export the Rust
`_u`, `_propagate`, `_batch`, or `_exact` functions as separate calls.
`whole_task` marks a direct answer to a physical question; coefficient, memory,
amplitude and Mueller element calls supply parts for a larger calculation.

Input units and meanings follow the tables in `python/README.md` and
`docs/pages/functions.md`; the equations and ranges are in `spec/`.
The unit `1` means dimensionless. Lengths use the caller's consistent length unit,
and cross sections use that unit squared. Counts are explicitly labeled.
Complex numbers are JSON objects with `real` and `imag` fields. The coefficient
result is a pair of arrays, electric first and magnetic second, starting at order 1.
Examples use the Python page's arguments and include the complete returned value.

`source` is `definition` for definitions, otherwise a key in the bibliography
register. A work key points into `docs/bibliography/works.toml`; it does not imply
that the work was read. For the three Rayleigh efficiencies, no work is named:
the key points into `docs/bibliography/functions.toml`, whose empty `refs` preserve
the citation gap described in `docs/methods/rayleigh.md`. No source is invented.
There is no function-specific notice sentence in the root README for these calls.

`questions.tsv` contains ordinary questions from every group. The checker uses
the supplied weighted word search and requires the intended function among the
first three results. It also checks coverage, signatures, schema, example values
and byte equality of the package copy. Its self-test removes an entry, corrupts
an example and supplies an unfindable question to prove that each is rejected.

From the repository root, with the compiled C library available:

```sh
PYTHONPATH=python RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" python3 tools/check_assistant.py pyrmathmie --write
PYTHONPATH=python RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" python3 tools/check_assistant.py pyrmathmie --self-test
PYTHONPATH=python RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" python3 tools/check_assistant.py pyrmathmie
```

After changing an example, review its result against the function page before
accepting the generated files. `--write` updates both the documentation and the
package copy. `tests/assistant.mjs` runs focused acceptance checks. The gate also
reads the installed wheel's resource through `importlib.resources.files` outside
the checkout, with the source import path unset.

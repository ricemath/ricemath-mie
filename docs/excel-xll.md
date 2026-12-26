# Excel XLL

## Status

This native add-in supports **64-bit Excel for Windows only**. It is not signed
and not published. It calls the Rust core through the f64 C static library;
there is no single precision Excel mode. No web server is needed.

## Which route

Use the [Office.js add-in](excel.md) where supported on Excel web, Mac and Windows.
Use the XLL for Windows desktop and local computation without a web server.
The native route avoids the JavaScript/wasm boundary and is intended to be faster
on large sheets; comparative speed has not been measured in this repository.
Both routes register the same names, `MIE.<ID>`. Load only one route at a time.

## Functions

Enter `=MIE.Q_EXT(2,{1.5,0.1})`, for example (use your Excel locale's separators).
The table lists all 44 registered UDFs in formula argument order. Numeric inputs
must be finite. Quantities are dimensionless unless units are stated.

Common argument rules used in the table:

- `x`: size parameter in `[2^-20, 1e4]` for Mie series and counts.
  `x > 0` explicitly denotes a positive size parameter without that interval limit.
- `m`: one row with two cells `[re, im]`, both nonnegative, with modulus in `(0, 1000]`.
  It is the particle index relative to the medium. Positive imaginary part means absorption.
  `m_particle` has the same domain but is the particle's absolute index.
- `mu`: scattering cosine in `[-1, 1]`, not an angle in degrees or radians.
- `u`: uniform variate in `[0, 1]`; `g`: dimensionless mean scattering cosine strictly between -1 and 1.
- `radius` and vacuum `wavelength`: positive lengths in the same chosen unit.
  `n_medium`: positive real refractive index. Helpers do not impose the Mie interval on results.
- `q`, `q_ext`: nonnegative efficiencies; `c`: nonnegative area in squared length units.
  `density`: positive mass per cubic length unit.
- `xs`: nonempty range of size nodes in the Mie interval; `weights`: same number
  of nonnegative number weights, with at least one positive weight for a defined mean.
  Ranges are flattened in row order.

For scalar functions, `m` may also be a two-cell column.
Coefficient functions require the one-row form. Numeric ranges contain at most
10,200 cells; `xs` and `weights` must have equal lengths.

Complex outputs spill into one row `[re, im]`. Coefficients spill into rows in
increasing order starting at `n = 1`, with four columns `[a.re, a.im, b.re, b.im]`.
Internal coefficients use `[c.re, c.im, d.re, d.im]`. Leave space for spilled results.
The C function column names the f64 entry point in the static library.
The XLL supplies work buffers and output pointers; these are not Excel arguments.

| Excel name | Arguments (units and ranges as above) | Result | C function |
|---|---|---|---|
| `MIE.TERMS` | `x` | Integer term count | `rm_mie_terms` |
| `MIE.WORK_LEN` | `x` | Integer complex workspace count | `rm_mie_work_len` |
| `MIE.COEFFICIENTS` | `x, m` | Coefficient rows | `rm_mie_coefficients` |
| `MIE.INTERNAL_COEFFICIENTS` | `x, m` | Internal coefficient rows | `rm_mie_internal_coefficients` |
| `MIE.FORWARD_AMPLITUDE` | `x, m` | Complex amplitude | `rm_mie_forward_amplitude` |
| `MIE.BACK_AMPLITUDE` | `x, m` | Complex amplitude | `rm_mie_back_amplitude` |
| `MIE.Q_EXT_OPTICAL_THEOREM` | `x, m` | Efficiency | `rm_mie_q_ext_optical_theorem` |
| `MIE.AMPLITUDE_S1` | `x, m, mu` | Complex perpendicular amplitude | `rm_mie_amplitude_s1` |
| `MIE.AMPLITUDE_S2` | `x, m, mu` | Complex parallel amplitude | `rm_mie_amplitude_s2` |
| `MIE.ASYMMETRY` | `x, m` | Mean cosine | `rm_mie_asymmetry` |
| `MIE.Q_PR` | `x, m` | Radiation pressure efficiency | `rm_mie_q_pr` |
| `MIE.Q_BACK` | `x, m` | Backscattering efficiency | `rm_mie_q_back` |
| `MIE.LIDAR_RATIO` | `x, m` | Steradians | `rm_mie_lidar_ratio` |
| `MIE.Q_EXT` | `x, m` | Extinction efficiency | `rm_mie_q_ext` |
| `MIE.Q_SCA` | `x, m` | Scattering efficiency | `rm_mie_q_sca` |
| `MIE.Q_ABS` | `x, m` | Absorption efficiency | `rm_mie_q_abs` |
| `MIE.SINGLE_SCATTERING_ALBEDO` | `x, m` | Albedo in `[0, 1]` | `rm_mie_single_scattering_albedo` |
| `MIE.MEAN_Q_EXT` | `xs, weights, m` | Area weighted efficiency | `rm_mie_mean_q_ext` |
| `MIE.MEAN_Q_SCA` | `xs, weights, m` | Area weighted efficiency | `rm_mie_mean_q_sca` |
| `MIE.MEAN_Q_ABS` | `xs, weights, m` | Area weighted efficiency | `rm_mie_mean_q_abs` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT` | `x > 0, m` | Efficiency | `rm_mie_anomalous_diffraction_q_ext` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS` | `x > 0, m` | Efficiency | `rm_mie_anomalous_diffraction_q_abs` |
| `MIE.MUELLER_S11` | `x, m, mu` | Mueller intensity element | `rm_mie_mueller_s11` |
| `MIE.MUELLER_S12` | `x, m, mu` | Mueller intensity element | `rm_mie_mueller_s12` |
| `MIE.MUELLER_S33` | `x, m, mu` | Mueller intensity element | `rm_mie_mueller_s33` |
| `MIE.MUELLER_S34` | `x, m, mu` | Mueller intensity element | `rm_mie_mueller_s34` |
| `MIE.PHASE_FUNCTION` | `x, m, mu` | Phase density per steradian | `rm_mie_phase_function` |
| `MIE.LINEAR_POLARIZATION` | `x, m, mu` | Degree of linear polarization | `rm_mie_linear_polarization` |
| `MIE.HENYEY_GREENSTEIN_PHASE` | `g` in `(-1, 1)`, `mu` | Density per steradian | `rm_mie_henyey_greenstein_phase` |
| `MIE.HENYEY_GREENSTEIN_SAMPLE` | `g` in `(-1, 1)`, `u` | Cosine | `rm_mie_henyey_greenstein_sample` |
| `MIE.RAYLEIGH_PHASE` | `mu` | Density per steradian | `rm_mie_rayleigh_phase` |
| `MIE.RAYLEIGH_PHASE_SAMPLE` | `u` | Cosine | `rm_mie_rayleigh_phase_sample` |
| `MIE.SIZE_PARAMETER` | `radius, wavelength, n_medium` | Size parameter | `rm_mie_size_parameter` |
| `MIE.RELATIVE_INDEX` | `m_particle, n_medium` | Complex relative index | `rm_mie_relative_index` |
| `MIE.CROSS_SECTION` | `q, radius` | Squared length | `rm_mie_cross_section` |
| `MIE.RADIUS_FROM_SIZE_PARAMETER` | `x > 0, wavelength, n_medium` | Length | `rm_mie_radius_from_size_parameter` |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER` | `x > 0, radius, n_medium` | Length | `rm_mie_wavelength_from_size_parameter` |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION` | `c, radius` | Efficiency | `rm_mie_efficiency_from_cross_section` |
| `MIE.MASS_EXTINCTION_COEFFICIENT` | `q_ext, radius, density` | Squared length per mass | `rm_mie_mass_extinction_coefficient` |
| `MIE.RAYLEIGH_Q_SCA` | `x > 0, m` | Scattering efficiency | `rm_mie_rayleigh_q_sca` |
| `MIE.RAYLEIGH_Q_ABS` | `x > 0, m` | Absorption efficiency | `rm_mie_rayleigh_q_abs` |
| `MIE.RAYLEIGH_Q_EXT` | `x > 0, m` | Extinction efficiency | `rm_mie_rayleigh_q_ext` |
| `MIE.RAYLEIGH_Q_BACK` | `x > 0, m` | Backscattering efficiency | `rm_mie_rayleigh_q_back` |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER` | `x > 0, m` | Second order extinction efficiency | `rm_mie_rayleigh_q_ext_second_order` |

### Forms with an uncertainty

The functions that end in `_U` give a value with its uncertainty. Each real input is
followed by its standard deviation (a number, 0 or more). The result is a row of three
cells: value, std_dev and note. `MIE.RELATIVE_INDEX_U` gives two rows, one for the real
part and one for the imaginary part. The note is 0 when there is nothing to report;
otherwise it is the C note number (1 near a limit, 2 unavailable, plus 256 times the
input position). The inputs are independent. A bad standard deviation (negative,
infinite or NaN) returns `#VALUE!`; the other errors are the same as for the plain
functions. No function of the C header with an uncertainty is left out of this list.

| Function | Arguments | Result | C function |
|---|---|---|---|
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Efficiency with uncertainty | `rm_mie_anomalous_diffraction_q_ext_u` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Efficiency with uncertainty | `rm_mie_anomalous_diffraction_q_abs_u` |
| `MIE.HENYEY_GREENSTEIN_PHASE_U` | `g, g_sd, mu, mu_sd` | Density per steradian with uncertainty | `rm_mie_henyey_greenstein_phase_u` |
| `MIE.HENYEY_GREENSTEIN_SAMPLE_U` | `g, g_sd, u, u_sd` | Cosine with uncertainty | `rm_mie_henyey_greenstein_sample_u` |
| `MIE.RAYLEIGH_PHASE_U` | `mu, mu_sd` | Density per steradian with uncertainty | `rm_mie_rayleigh_phase_u` |
| `MIE.RAYLEIGH_PHASE_SAMPLE_U` | `u, u_sd` | Cosine with uncertainty | `rm_mie_rayleigh_phase_sample_u` |
| `MIE.SIZE_PARAMETER_U` | `radius, radius_sd, wavelength, wavelength_sd, n_medium, n_medium_sd` | Size parameter with uncertainty | `rm_mie_size_parameter_u` |
| `MIE.RELATIVE_INDEX_U` | `m_re, m_re_sd, m_im, m_im_sd, n_medium, n_medium_sd` | Two rows (real, imaginary) with uncertainty | `rm_mie_relative_index_u` |
| `MIE.CROSS_SECTION_U` | `q, q_sd, radius, radius_sd` | Squared length with uncertainty | `rm_mie_cross_section_u` |
| `MIE.RADIUS_FROM_SIZE_PARAMETER_U` | `x, x_sd, wavelength, wavelength_sd, n_medium, n_medium_sd` | Length with uncertainty | `rm_mie_radius_from_size_parameter_u` |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER_U` | `x, x_sd, radius, radius_sd, n_medium, n_medium_sd` | Length with uncertainty | `rm_mie_wavelength_from_size_parameter_u` |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION_U` | `c, c_sd, radius, radius_sd` | Efficiency with uncertainty | `rm_mie_efficiency_from_cross_section_u` |
| `MIE.MASS_EXTINCTION_COEFFICIENT_U` | `q_ext, q_ext_sd, radius, radius_sd, density, density_sd` | Squared length per mass with uncertainty | `rm_mie_mass_extinction_coefficient_u` |
| `MIE.RAYLEIGH_Q_SCA_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Scattering efficiency with uncertainty | `rm_mie_rayleigh_q_sca_u` |
| `MIE.RAYLEIGH_Q_ABS_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Absorption efficiency with uncertainty | `rm_mie_rayleigh_q_abs_u` |
| `MIE.RAYLEIGH_Q_EXT_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Extinction efficiency with uncertainty | `rm_mie_rayleigh_q_ext_u` |
| `MIE.RAYLEIGH_Q_BACK_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Backscattering efficiency with uncertainty | `rm_mie_rayleigh_q_back_u` |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER_U` | `x, x_sd, m_re, m_re_sd, m_im, m_im_sd` | Second order extinction efficiency with uncertainty | `rm_mie_rayleigh_q_ext_second_order_u` |

Rayleigh approximations require both `x` and `|m| x` much smaller than 1 for
physical use, even though larger positive inputs are accepted. The anomalous
diffraction adapters describe the large soft sphere approximation.
The phase function integrates to 1 over the sphere. It can be undefined at zero scattering.


### Enum numbers

No UDF takes a numeric enum selector. Each quantity has its own function name.
For C error kinds, the numbers are: `RM_MIE_OK = 0`, `RM_MIE_INVALID_INPUT = 1`,
`RM_MIE_NO_VALUE = 2`, `RM_MIE_NULL_POINTER = 3`, `RM_MIE_PANIC = 4` and
`RM_MIE_UNKNOWN_ERROR = 5`. See [the C API](c-api.md) for encoded argument positions.
The XLL maps the kind to an Excel error rather than exposing that encoded number.
Its declarations use `xlerrValue = 15` and `xlerrNum = 36`.

## Errors

| C error kind | Excel result |
|---|---|
| Invalid input, including malformed numeric ranges or complex inputs | `#NUM!` |
| No value, including undefined or nonfinite results | `#NUM!` |
| Null pointer, panic or unknown error | `#VALUE!` |

For example, `=MIE.Q_EXT(-1,{1.5,0.1})` returns `#NUM!`.
Excel itself may reject an argument before it reaches the XLL. The XLL does not
return the C detail struct as a cell message. Leave clear cells for array results;
older Excel versions may require array entry rather than dynamic spilling.

## Uncertainty

Existing formulas do not change. This section is for a reader who has measured values with a standard deviation.

A cell holds one number, so the plain name cannot also take a standard deviation. Each function that the library supports with an uncertainty has a second name with `_U` at the end. It takes the inputs in the order of the plain function, then one standard deviation for each input in the same order. A row `m` has a row of standard deviations `[u_re, u_im]`. An empty standard deviation cell counts as 0. The standard deviation has the unit of its input.

The result is a row of three cells: the value, the standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it holds the `near_limit` warning as text. When an output is unavailable, its first two cells are `#N/A` and the note gives the reason. `MIE.RELATIVE_INDEX_U` gives two rows, one for the real and one for the imaginary part.

| Plain formula | Uncertain formula |
|---|---|
| `=MIE.SIZE_PARAMETER(0.5,0.55,1)` | `=MIE.SIZE_PARAMETER_U(0.5,0.55,1,0.01,0.01,0)` |

The plain formula gives `5.71198664289`. The uncertain formula gives a row with `5.71198664289`, `0.154390520213` and an empty note. A negative, infinite or NaN standard deviation gives an error, as an input that is not allowed does. The XLL cannot carry the reason text in an error cell.

| Function | Inputs | Result | C function |
|---|---|---|---|
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_anomalous_diffraction_q_ext_propagate` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_anomalous_diffraction_q_abs_propagate` |
| `MIE.RAYLEIGH_Q_SCA_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_q_sca_propagate` |
| `MIE.RAYLEIGH_Q_ABS_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_q_abs_propagate` |
| `MIE.RAYLEIGH_Q_EXT_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_q_ext_propagate` |
| `MIE.RAYLEIGH_Q_BACK_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_q_back_propagate` |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER_U` | `x, m`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_q_ext_second_order_propagate` |
| `MIE.HENYEY_GREENSTEIN_PHASE_U` | `g, mu`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_henyey_greenstein_phase_propagate` |
| `MIE.HENYEY_GREENSTEIN_SAMPLE_U` | `g, u`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_henyey_greenstein_sample_propagate` |
| `MIE.CROSS_SECTION_U` | `q, radius`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_cross_section_propagate` |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION_U` | `c, radius`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_efficiency_from_cross_section_propagate` |
| `MIE.RAYLEIGH_PHASE_U` | `mu`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_phase_propagate` |
| `MIE.RAYLEIGH_PHASE_SAMPLE_U` | `u`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_rayleigh_phase_sample_propagate` |
| `MIE.SIZE_PARAMETER_U` | `radius, wavelength, n_medium`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_size_parameter_propagate` |
| `MIE.RADIUS_FROM_SIZE_PARAMETER_U` | `x, wavelength, n_medium`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_radius_from_size_parameter_propagate` |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER_U` | `x, radius, n_medium`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_wavelength_from_size_parameter_propagate` |
| `MIE.MASS_EXTINCTION_COEFFICIENT_U` | `q_ext, radius, density`, then one standard deviation for each | 1 row of value, std_dev, note | `rm_mie_mass_extinction_coefficient_propagate` |
| `MIE.RELATIVE_INDEX_U` | `m, n_medium`, then one standard deviation for each | 2 rows (re, im) of value, std_dev, note | `rm_mie_relative_index_propagate` |

## Build

Run from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`),
the Rust `x86_64-pc-windows-gnu` target, and wine installed:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline, locked Cargo builds with two jobs. Its XLL steps are
(a) the C static library, (b) the cross build with warnings as errors,
(c) clang-tidy and cppcheck, and (d) the UDF harness under wine.
Missing optional tools or the Rust target produce `SKIPPED` lines; require all
XLL steps to run when validating this binding. A successful full gate ends with
`GATE GREEN`. The output is `target/xll/ricemath_mie.xll`.

These are the cross-build commands used by the gate (after building the static
library). `NATIVE` comes from Rust's native-static-libs query, with the fallback
below when that query supplies no libraries:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-mie-capi
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_mie_capi.a
NATIVE=$(cargo rustc --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-mie-capi --lib \
  --crate-type staticlib -- --print native-static-libs 2>&1 | \
  sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror
-Icapi/include -Iexcel-xll/src"
mkdir -p target/xll
nice -n 10 x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc -shared \
  excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_mie.xll
nice -n 10 x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc \
  excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
```

## Install and unblock (owner steps)

The add-in is **never signed** (owner decision D55). There is no signing step
or certificate placeholder in the build. Windows SmartScreen or Excel may warn
about an unsigned add-in. Review the file's origin before choosing to load it;
follow your organization's security policy. An administrator may prohibit it.

1. Copy `ricemath_mie.xll` to a trusted folder on the Windows computer.
2. Before adding a downloaded file, right-click the XLL, select **Properties**,
   tick **Unblock**, then select **Apply** and **OK**. If Unblock is absent, the
   file may already be unblocked. Do not turn off security checks globally.
3. In Excel, select **File > Options > Add-ins**. Select **Excel Add-ins** in
   the Manage list and click **Go**, then **Browse** to the XLL and enable it.
4. Enter the example formulas below. Keep the Office.js add-in unloaded to avoid
   duplicate `MIE` names. Keep the XLL in its chosen folder for later Excel starts.

These are manual owner steps. The gate runs a console harness and does not
install into Excel or demonstrate approval under an organization's security policy.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from the public
Excel C API reference for interoperability. There is no Microsoft SDK file in the tree, and no Microsoft SDK file is fetched by the build. No SDK code was
copied. These declarations are project code under **MIT OR Apache-2.0**, like
the rest of the repository; they do not import an SDK licence.

Compile-time size checks pin the layout: 8-byte pointers, 2-byte `XCHAR`,
32-byte `XLOPER12`, and its type tag at byte offset 24. The union reserves
24 bytes for the largest member. These checks support the Windows x64 ABI only.
The harness supplies `MdCallBack12`, checks registration and coercion, and loads
exports through the Windows loader. A real Excel host is still needed to check
interactive installation and worksheet behavior.

## Lint and tests

GCC uses every flag in the Build block, including `-fanalyzer` and `-Werror`.
The gate also runs:

```sh
clang-tidy --config-file=excel-xll/.clang-tidy --quiet \
  excel-xll/src/xll.c excel-xll/tests/harness.c -- \
  --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src \
  -isystem "$(x86_64-w64-mingw32-gcc -print-sysroot)/usr/x86_64-w64-mingw32/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability \
  --error-exitcode=1 --inline-suppr --std=c11 --quiet \
  -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
nice -n 10 cargo run --offline --locked -j 2 --quiet \
  -p ricemath-mie-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_mie.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix stays in `target/xll/wine`. The DLL overrides disable `mscoree`
and `mshtml`, which this console host does not need. The fixture replay checks
the generated f64 rows, mapped errors, and scoped edge cases. It checks
numerical results bit for bit against the core results and compares the
scoped UDFs directly with the C ABI path. No fixture values are typed by hand.

Lint exceptions, if needed, use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. The document check needs no exception. Like the replay helper, it is included
for GCC and cppcheck; the clang-tidy pass sees its declaration in the harness.

`excel-xll/tests/docs.c` is included in the harness translation unit. Given the
guide exists, when the harness runs, then every registered ID must have exactly
one function table row and the example must match. Given a changed example line,
when the harness runs, then it fails and prints the first differing line with
both versions. Given this guide, the harness also checks required installation,
unsigned status and declaration wording, and rejects unfinished placeholder text.
Given the README diff, only the Excel XLL bullet is added by this row.

## Example

The harness calls the exported `MIE.Q_EXT`, `MIE.ASYMMETRY`, and
`MIE.SIZE_PARAMETER` adapters (efficiency, asymmetry and physical modules), then
calls `MIE.Q_EXT` with an invalid size parameter. These worksheet formulas use
radius 0.5 and vacuum wavelength 0.55 in the same length unit, and real medium
index 1. Values below use 12 significant digits (`%.12g`). The harness prints
and checks this block; its fixture replay and final failure count print separately.

<!-- expected output of the XLL harness example -->
```text
MIE.Q_EXT(2,{1.5,0.1}) = 1.94147843371
MIE.ASYMMETRY(2,{1.5,0.1}) = 0.657083024707
MIE.SIZE_PARAMETER(0.5,0.55,1) = 5.71198664289
MIE.Q_EXT(-1,{1.5,0.1}) = #NUM!
```

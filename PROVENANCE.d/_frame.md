# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S: `besselj`, `bessely` of half-integer order, `legendre`), imported by `tools/oracle/formulas.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (float64) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.special.spherical_jn`, `spherical_yn`) | 1.16.3 | BSD-3-Clause | documentation | route X values; source not read |
| Wiscombe, W. J. (1980), Improved Mie scattering algorithms | as published | see the publisher | text | named by the plan as a source; not read for the seed (`read: none`), not on the machine of the seed session |
| miepython | not installed | MIT | documentation and code, after a row adds it here as read | named by the plan as a source; not read for the seed (`read: none`) |
<!-- parts -->

The Rust code is written new from the Mie series of a homogeneous sphere (the coefficients `a_n`, `b_n` in
the Riccati-Bessel functions and the logarithmic derivative `D_n`), the standard recurrences of the
spherical Bessel functions, the recurrences of the angular functions `pi_n` and `tau_n`, and the Rayleigh
limit. The method choices (the downward recurrence of `D_n` and its start index, the ratio form of `psi_n`
above `n = x`, the rule for the number of terms) were derived and measured in the seed session against the
oracle; `PLAN.md` (design point C6) gives the measurements.

**No miepython code was read.** miepython (MIT, named by the plan row WAVE-4) was not installed where the
fixtures were made, and no code of it, of MIEV0 or of any other Mie library was read, translated or copied.
There is no independent Mie package among the validation routes of the seed. A later row may add a
comparison with miepython values when a session installs it; that row adds it as read in the table above
first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

## Citations

The README of the Rust crate gives these sources in plain words and links here for the details.
`none` in the Read column means that no source text or code was read. No locator is recorded for such a row.

| Source | Use | Read | Locator |
|---|---|---|---|
| Bohren, C. F. and Huffman, D. R. (1983), *Absorption and Scattering of Light by Small Particles* | textbook form of the Mie series | none | missing |
| Wiscombe, W. J. (1980), *Improved Mie scattering algorithms* | named as the source of the term rule form; the implemented rule uses larger constants | none | missing |
| miepython (MIT) | named as a source; not installed and not used for validation | none | missing |
| Rayleigh dipole limit | small-sphere formulas | none | missing |
| mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 (BSD-3-Clause) | reference values; the source code was not read | none | missing |

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of miepython or of MIEV0 while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

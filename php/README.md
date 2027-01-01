# ricemath-mie for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
The particle is a sphere of one material in a medium that does not absorb light.
The PHP package calls the C library of this project through the FFI extension of PHP.

## Install

You need PHP 8.2 or later with the extension `ffi`. The package is not on Packagist yet.

Until then, build it from the source. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-mie-capi
```

This makes the C library in `target/release/` (`libricemath_mie_capi.so` on Linux,
`libricemath_mie_capi.dylib` on macOS, `ricemath_mie_capi.dll` on Windows).
Copy the folder `php/` of the repository to a place that you choose, for example `../ricemath-mie-php`.
Use it as a Composer path repository. In the `composer.json` of your project write:

```json
{
    "repositories": [{"type": "path", "url": "../ricemath-mie-php"}],
    "require": {"ricemath/mie": "*"}
}
```

Then run `composer install` (or `composer update`). Composer links the folder as `vendor/ricemath/mie`.
Without Composer, use `require 'php/autoload.php';` instead of the line with `vendor/autoload.php`.

Tell the package where the C library is. The loader tries these places in this order:

1. the environment variable `RICEMATH_MIE_LIB` (the full path of the file),
2. the folder `lib/` of the package (copy the C library there),
3. the system search (for example `LD_LIBRARY_PATH` on Linux).

When no place works, the exception `MieException` has the kind `LoadFailed`. Its message names each place that was tried.

### The FFI extension and a web server

The package needs `ffi.enable=1` in `php.ini` for a web server (PHP-FPM, Apache). The default value is `preload`.
With `preload`, PHP lets only the command line and the scripts of `opcache.preload` use FFI, so a normal web
request fails. Set `ffi.enable=1` (or `true`) for the web server. On the command line you can also run
`php -d ffi.enable=1 script.php`. FFI lets a script call native code: enable it only on a server that you control.

## Quick start

Save this complete program as `example.php` in your project. Radius and wavelength use micrometres.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Mie\Complex;
use RiceMath\Mie\Mie;

$x = Mie::sizeParameter(0.5, 0.55, 1.0);
$q = Mie::qExt($x, new Complex(1.33, 0.0));
printf("x = %.6f\n", $x);
printf("q_ext = %.6f\n", $q);
printf("cross_section = %.6f um^2\n", Mie::crossSection($q, 0.5));
```

Run it:

```sh
RICEMATH_MIE_LIB=/path/to/libricemath_mie_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
x = 5.711987
q_ext = 3.926392
cross_section = 3.083781 um^2
```

All functions are static methods of the class `RiceMath\Mie\Mie`. The files use `declare(strict_types=1);`,
so a number argument must be an `int` or a `float`. A `float` method name ends with `F32` (for example `qExtF32`).
Complex numbers are `Complex` objects with `re` and `im`. Results are read-only objects.
For `coefficients` and `internalCoefficients` the result is a `Coefficients` object with the count `n` and the lists `a` and `b`.

## Errors

A failure throws `MieException`. No call returns a status code. The property `kind` is the enum `ErrorKind`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable`
or `LoadFailed`. The properties `field` and `reason` explain the failure. `position` is the zero-based C argument
position, or -1 when there is none. The properties `status`, `set`, `expected`, `found`, `index`, `expectedValue` and
`foundValue` hold all the fields of the C error detail. The bits 1, 2, 4, 8 and 16 of `set` (the constants
`MieException::SET_EXPECTED`, `SET_FOUND`, `SET_INDEX`, `SET_EXPECTED_VALUE` and `SET_FOUND_VALUE`) mark which of the
five values are present. A list that has the wrong length raises `InvalidArgumentException`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Mie\Complex;
use RiceMath\Mie\Mie;
use RiceMath\Mie\MieException;

try {
    Mie::qExt(0.0, new Complex(1.33, 0.0));
} catch (MieException $error) {
    echo $error->kind->name, ' ', $error->field, "\n";
    echo $error->reason, "\n";
}
```

Output:

```text
InvalidInput x
must be finite and between 2^-20 and 1e4
```

## A result with a standard deviation

The methods that end with `U` (and `F32U`) take `Measured` numbers (a value and a standard deviation) and return a
`MeasuredResult`. A complex result is a `MeasuredComplexResult` with the parts `re` and `im`.
`value` is the result and `stdDev` is its standard deviation. The inputs are independent.
The methods that end with `Propagate` take the list of values, the list of standard deviations and, if you have it,
the correlation matrix. They return a list of `MeasuredResult`, one for each output. Each has the `gradient`
(one partial derivative for each input).

Always read `note`. A note keeps a valid result. `note` is 0 when there is nothing to report.
Otherwise `noteText` says what it is. The kind of a note is `note & 255`: 1 means that an input is near a limit,
2 means that the result is not available (`value` and `stdDev` are NaN, and `isAvailable()` is false).
The note is `kind + 256 * p`, where `p` is the one-based position of the real input (a complex input counts twice:
the real part, then the imaginary part). A negative or NaN standard deviation throws `MieException` with `BadStdDev`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Mie\Measured;
use RiceMath\Mie\Mie;

$result = Mie::rayleighPhaseU(new Measured(1.0, 0.01));
printf("value = %.6f\n", $result->value);
printf("std_dev = %.6f\n", $result->stdDev);
printf("note = %d\n", $result->note);
echo $result->noteText, "\n";

$result = Mie::rayleighPhaseU(new Measured(0.5, 0.01));
printf("value = %.6f\n", $result->value);
printf("std_dev = %.6f\n", $result->stdDev);
printf("note = %d\n", $result->note);
```

Output:

```text
value = 0.119366
std_dev = 0.001194
note = 257
near_limit: input 1
value = 0.074604
std_dev = 0.000597
note = 0
```

## Functions

Each line of the table is one function. The `float` methods (`F32`) and the methods with a standard deviation
(`U`, `F32U`, `Propagate`) share the line of their function. Radius and wavelength must use the same length unit.
`mean*` methods take `(xs, weights, m)` as lists of numbers.

<!-- functions:begin -->
| Function | Inputs (units) | Result (unit) | PHP methods |
|---|---|---|---|
| `errorKind` | `code`: status code of the C library (no unit) | kind of the error (`ErrorKind`) | `errorKind` |
| `errorKindName` | `code`: status code of the C library (no unit) | name of the kind (text) | `errorKindName` |
| `version` |  | version of the library (text) | `version` |
| `terms` | `x`: size parameter (no unit) | count (no unit) | `terms`, `termsF32` |
| `workLen` | `x`: size parameter (no unit) | count (no unit) | `workLen`, `workLenF32` |
| `coefficients` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `coefficients`, `coefficientsF32` |
| `sizeParameter` | `radius`: length (same unit as the wavelength), `wavelength`: length (same unit as the radius), `nMedium`: refractive index of the medium (no unit) | size parameter (no unit) | `sizeParameter`, `sizeParameterF32`, `sizeParameterPropagate`, `sizeParameterU`, `sizeParameterF32U` |
| `relativeIndex` | `m`: relative refractive index (no unit), `nMedium`: refractive index of the medium (no unit) | relative refractive index (no unit) | `relativeIndex`, `relativeIndexF32`, `relativeIndexPropagate`, `relativeIndexU`, `relativeIndexF32U` |
| `crossSection` | `q`: efficiency (no unit), `radius`: length (same unit as the wavelength) | cross section (area, the length unit squared) | `crossSection`, `crossSectionF32`, `crossSectionPropagate`, `crossSectionU`, `crossSectionF32U` |
| `rayleighQSca` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `rayleighQSca`, `rayleighQScaF32`, `rayleighQScaPropagate`, `rayleighQScaU`, `rayleighQScaF32U` |
| `rayleighQAbs` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `rayleighQAbs`, `rayleighQAbsF32`, `rayleighQAbsPropagate`, `rayleighQAbsU`, `rayleighQAbsF32U` |
| `rayleighQExt` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `rayleighQExt`, `rayleighQExtF32`, `rayleighQExtPropagate`, `rayleighQExtU`, `rayleighQExtF32U` |
| `qExt` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qExt`, `qExtF32` |
| `qSca` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qSca`, `qScaF32` |
| `qAbs` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qAbs`, `qAbsF32` |
| `asymmetry` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `asymmetry`, `asymmetryF32` |
| `qPr` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qPr`, `qPrF32` |
| `qBack` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qBack`, `qBackF32` |
| `amplitudeS1` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `amplitudeS1`, `amplitudeS1F32` |
| `amplitudeS2` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `amplitudeS2`, `amplitudeS2F32` |
| `muellerS11` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `muellerS11`, `muellerS11F32` |
| `muellerS12` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `muellerS12`, `muellerS12F32` |
| `muellerS33` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `muellerS33`, `muellerS33F32` |
| `muellerS34` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `muellerS34`, `muellerS34F32` |
| `phaseFunction` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `phaseFunction`, `phaseFunctionF32` |
| `linearPolarization` | `x`: size parameter (no unit), `m`: relative refractive index (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `linearPolarization`, `linearPolarizationF32` |
| `internalCoefficients` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `internalCoefficients`, `internalCoefficientsF32` |
| `forwardAmplitude` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `forwardAmplitude`, `forwardAmplitudeF32` |
| `backAmplitude` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `backAmplitude`, `backAmplitudeF32` |
| `qExtOpticalTheorem` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `qExtOpticalTheorem`, `qExtOpticalTheoremF32` |
| `lidarRatio` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `lidarRatio`, `lidarRatioF32` |
| `singleScatteringAlbedo` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `singleScatteringAlbedo`, `singleScatteringAlbedoF32` |
| `anomalousDiffractionQExt` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `anomalousDiffractionQExt`, `anomalousDiffractionQExtF32`, `anomalousDiffractionQExtPropagate`, `anomalousDiffractionQExtU`, `anomalousDiffractionQExtF32U` |
| `anomalousDiffractionQAbs` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `anomalousDiffractionQAbs`, `anomalousDiffractionQAbsF32`, `anomalousDiffractionQAbsPropagate`, `anomalousDiffractionQAbsU`, `anomalousDiffractionQAbsF32U` |
| `meanQExt` | `xs`: list of size parameters (no unit), `weights`: list of weights (no unit), `m`: relative refractive index (no unit) | number (no unit) | `meanQExt`, `meanQExtF32` |
| `meanQSca` | `xs`: list of size parameters (no unit), `weights`: list of weights (no unit), `m`: relative refractive index (no unit) | number (no unit) | `meanQSca`, `meanQScaF32` |
| `meanQAbs` | `xs`: list of size parameters (no unit), `weights`: list of weights (no unit), `m`: relative refractive index (no unit) | number (no unit) | `meanQAbs`, `meanQAbsF32` |
| `henyeyGreensteinPhase` | `g`: asymmetry (no unit), `mu`: cosine of the angle (no unit) | number (no unit) | `henyeyGreensteinPhase`, `henyeyGreensteinPhaseF32`, `henyeyGreensteinPhasePropagate`, `henyeyGreensteinPhaseU`, `henyeyGreensteinPhaseF32U` |
| `henyeyGreensteinSample` | `g`: asymmetry (no unit), `u`: number from 0 to 1 (no unit) | number (no unit) | `henyeyGreensteinSample`, `henyeyGreensteinSampleF32`, `henyeyGreensteinSamplePropagate`, `henyeyGreensteinSampleU`, `henyeyGreensteinSampleF32U` |
| `rayleighPhase` | `mu`: cosine of the angle (no unit) | number (no unit) | `rayleighPhase`, `rayleighPhaseF32`, `rayleighPhasePropagate`, `rayleighPhaseU`, `rayleighPhaseF32U` |
| `rayleighPhaseSample` | `u`: number from 0 to 1 (no unit) | number (no unit) | `rayleighPhaseSample`, `rayleighPhaseSampleF32`, `rayleighPhaseSamplePropagate`, `rayleighPhaseSampleU`, `rayleighPhaseSampleF32U` |
| `radiusFromSizeParameter` | `x`: size parameter (no unit), `wavelength`: length (same unit as the radius), `nMedium`: refractive index of the medium (no unit) | length (same unit as the wavelength) | `radiusFromSizeParameter`, `radiusFromSizeParameterF32`, `radiusFromSizeParameterPropagate`, `radiusFromSizeParameterU`, `radiusFromSizeParameterF32U` |
| `wavelengthFromSizeParameter` | `x`: size parameter (no unit), `radius`: length (same unit as the wavelength), `nMedium`: refractive index of the medium (no unit) | length (same unit as the radius) | `wavelengthFromSizeParameter`, `wavelengthFromSizeParameterF32`, `wavelengthFromSizeParameterPropagate`, `wavelengthFromSizeParameterU`, `wavelengthFromSizeParameterF32U` |
| `efficiencyFromCrossSection` | `c`: cross section (area, the length unit squared), `radius`: length (same unit as the wavelength) | number (no unit) | `efficiencyFromCrossSection`, `efficiencyFromCrossSectionF32`, `efficiencyFromCrossSectionPropagate`, `efficiencyFromCrossSectionU`, `efficiencyFromCrossSectionF32U` |
| `massExtinctionCoefficient` | `qExt`: efficiency (no unit), `radius`: length (same unit as the wavelength), `density`: mass density | area per mass | `massExtinctionCoefficient`, `massExtinctionCoefficientF32`, `massExtinctionCoefficientPropagate`, `massExtinctionCoefficientU`, `massExtinctionCoefficientF32U` |
| `rayleighQBack` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `rayleighQBack`, `rayleighQBackF32`, `rayleighQBackPropagate`, `rayleighQBackU`, `rayleighQBackF32U` |
| `rayleighQExtSecondOrder` | `x`: size parameter (no unit), `m`: relative refractive index (no unit) | number (no unit) | `rayleighQExtSecondOrder`, `rayleighQExtSecondOrderF32`, `rayleighQExtSecondOrderPropagate`, `rayleighQExtSecondOrderU`, `rayleighQExtSecondOrderF32U` |
| `forwardAmplitudeRatio` | | not in this package: the forms of this language come with its own task | |
| `forwardAmplitudeI64` | | not in this package: the forms of this language come with its own task | |
| `backAmplitudeRatio` | | not in this package: the forms of this language come with its own task | |
| `backAmplitudeI64` | | not in this package: the forms of this language come with its own task | |
| `qExtOpticalTheoremRatio` | | not in this package: the forms of this language come with its own task | |
| `qExtOpticalTheoremI64` | | not in this package: the forms of this language come with its own task | |
| `amplitudeS1Ratio` | | not in this package: the forms of this language come with its own task | |
| `amplitudeS1I64` | | not in this package: the forms of this language come with its own task | |
| `amplitudeS2Ratio` | | not in this package: the forms of this language come with its own task | |
| `amplitudeS2I64` | | not in this package: the forms of this language come with its own task | |
| `asymmetryRatio` | | not in this package: the forms of this language come with its own task | |
| `asymmetryI64` | | not in this package: the forms of this language come with its own task | |
| `qPrRatio` | | not in this package: the forms of this language come with its own task | |
| `qPrI64` | | not in this package: the forms of this language come with its own task | |
| `qBackRatio` | | not in this package: the forms of this language come with its own task | |
| `qBackI64` | | not in this package: the forms of this language come with its own task | |
| `lidarRatioRatio` | | not in this package: the forms of this language come with its own task | |
| `lidarRatioI64` | | not in this package: the forms of this language come with its own task | |
| `termsRatio` | | not in this package: the forms of this language come with its own task | |
| `termsI64` | | not in this package: the forms of this language come with its own task | |
| `workLenRatio` | | not in this package: the forms of this language come with its own task | |
| `workLenI64` | | not in this package: the forms of this language come with its own task | |
| `coefficientsRatio` | | not in this package: the forms of this language come with its own task | |
| `coefficientsI64` | | not in this package: the forms of this language come with its own task | |
| `internalCoefficientsRatio` | | not in this package: the forms of this language come with its own task | |
| `internalCoefficientsI64` | | not in this package: the forms of this language come with its own task | |
| `qExtRatio` | | not in this package: the forms of this language come with its own task | |
| `qExtI64` | | not in this package: the forms of this language come with its own task | |
| `qScaRatio` | | not in this package: the forms of this language come with its own task | |
| `qScaI64` | | not in this package: the forms of this language come with its own task | |
| `qAbsRatio` | | not in this package: the forms of this language come with its own task | |
| `qAbsI64` | | not in this package: the forms of this language come with its own task | |
| `singleScatteringAlbedoRatio` | | not in this package: the forms of this language come with its own task | |
| `singleScatteringAlbedoI64` | | not in this package: the forms of this language come with its own task | |
| `anomalousDiffractionQExtRatio` | | not in this package: the forms of this language come with its own task | |
| `anomalousDiffractionQExtI64` | | not in this package: the forms of this language come with its own task | |
| `anomalousDiffractionQAbsRatio` | | not in this package: the forms of this language come with its own task | |
| `anomalousDiffractionQAbsI64` | | not in this package: the forms of this language come with its own task | |
| `muellerS11Ratio` | | not in this package: the forms of this language come with its own task | |
| `muellerS11I64` | | not in this package: the forms of this language come with its own task | |
| `muellerS12Ratio` | | not in this package: the forms of this language come with its own task | |
| `muellerS12I64` | | not in this package: the forms of this language come with its own task | |
| `muellerS33Ratio` | | not in this package: the forms of this language come with its own task | |
| `muellerS33I64` | | not in this package: the forms of this language come with its own task | |
| `muellerS34Ratio` | | not in this package: the forms of this language come with its own task | |
| `muellerS34I64` | | not in this package: the forms of this language come with its own task | |
| `phaseFunctionRatio` | | not in this package: the forms of this language come with its own task | |
| `phaseFunctionI64` | | not in this package: the forms of this language come with its own task | |
| `linearPolarizationRatio` | | not in this package: the forms of this language come with its own task | |
| `linearPolarizationI64` | | not in this package: the forms of this language come with its own task | |
| `henyeyGreensteinPhaseRatio` | | not in this package: the forms of this language come with its own task | |
| `henyeyGreensteinPhaseI64` | | not in this package: the forms of this language come with its own task | |
| `henyeyGreensteinSampleRatio` | | not in this package: the forms of this language come with its own task | |
| `henyeyGreensteinSampleI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighPhaseRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighPhaseI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighPhaseSampleRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighPhaseSampleI64` | | not in this package: the forms of this language come with its own task | |
| `sizeParameterRatio` | | not in this package: the forms of this language come with its own task | |
| `sizeParameterI64` | | not in this package: the forms of this language come with its own task | |
| `relativeIndexRatio` | | not in this package: the forms of this language come with its own task | |
| `relativeIndexI64` | | not in this package: the forms of this language come with its own task | |
| `crossSectionRatio` | | not in this package: the forms of this language come with its own task | |
| `crossSectionI64` | | not in this package: the forms of this language come with its own task | |
| `radiusFromSizeParameterRatio` | | not in this package: the forms of this language come with its own task | |
| `radiusFromSizeParameterI64` | | not in this package: the forms of this language come with its own task | |
| `wavelengthFromSizeParameterRatio` | | not in this package: the forms of this language come with its own task | |
| `wavelengthFromSizeParameterI64` | | not in this package: the forms of this language come with its own task | |
| `efficiencyFromCrossSectionRatio` | | not in this package: the forms of this language come with its own task | |
| `efficiencyFromCrossSectionI64` | | not in this package: the forms of this language come with its own task | |
| `massExtinctionCoefficientRatio` | | not in this package: the forms of this language come with its own task | |
| `massExtinctionCoefficientI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighQScaRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighQScaI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighQAbsRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighQAbsI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighQExtRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighQExtI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighQBackRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighQBackI64` | | not in this package: the forms of this language come with its own task | |
| `rayleighQExtSecondOrderRatio` | | not in this package: the forms of this language come with its own task | |
| `rayleighQExtSecondOrderI64` | | not in this package: the forms of this language come with its own task | |
| `noteText` | `note`: note of a result (no unit) | text of the note (text) | `noteText` |

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**PHP:** `Mie::terms(float $x): int`

### workLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**PHP:** `Mie::workLen(float $x): int`

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**PHP:** `Mie::coefficients(float $x, Complex $m): Coefficients`

### sizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**PHP:** `Mie::sizeParameter(float $radius, float $wavelength, float $nMedium): float`

### relativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**PHP:** `Mie::relativeIndex(Complex $m, float $nMedium): Complex`

### crossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**PHP:** `Mie::crossSection(float $q, float $radius): float`

### rayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**PHP:** `Mie::rayleighQSca(float $x, Complex $m): float`

### rayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**PHP:** `Mie::rayleighQAbs(float $x, Complex $m): float`

### rayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**PHP:** `Mie::rayleighQExt(float $x, Complex $m): float`

### qExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**PHP:** `Mie::qExt(float $x, Complex $m): float`

### qSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**PHP:** `Mie::qSca(float $x, Complex $m): float`

### qAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**PHP:** `Mie::qAbs(float $x, Complex $m): float`

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**PHP:** `Mie::asymmetry(float $x, Complex $m): float`

### qPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**PHP:** `Mie::qPr(float $x, Complex $m): float`

### qBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**PHP:** `Mie::qBack(float $x, Complex $m): float`

### amplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**PHP:** `Mie::amplitudeS1(float $x, Complex $m, float $mu): Complex`

### amplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**PHP:** `Mie::amplitudeS2(float $x, Complex $m, float $mu): Complex`

### muellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**PHP:** `Mie::muellerS11(float $x, Complex $m, float $mu): float`

### muellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**PHP:** `Mie::muellerS12(float $x, Complex $m, float $mu): float`

### muellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**PHP:** `Mie::muellerS33(float $x, Complex $m, float $mu): float`

### muellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**PHP:** `Mie::muellerS34(float $x, Complex $m, float $mu): float`

### phaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**PHP:** `Mie::phaseFunction(float $x, Complex $m, float $mu): float`

### linearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**PHP:** `Mie::linearPolarization(float $x, Complex $m, float $mu): float`

### internalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**PHP:** `Mie::internalCoefficients(float $x, Complex $m): Coefficients`

### forwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**PHP:** `Mie::forwardAmplitude(float $x, Complex $m): Complex`

### backAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**PHP:** `Mie::backAmplitude(float $x, Complex $m): Complex`

### qExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**PHP:** `Mie::qExtOpticalTheorem(float $x, Complex $m): float`

### lidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**PHP:** `Mie::lidarRatio(float $x, Complex $m): float`

### singleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**PHP:** `Mie::singleScatteringAlbedo(float $x, Complex $m): float`

### anomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**PHP:** `Mie::anomalousDiffractionQExt(float $x, Complex $m): float`

### anomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**PHP:** `Mie::anomalousDiffractionQAbs(float $x, Complex $m): float`

### meanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**PHP:** `Mie::meanQExt(array $xs, array $weights, Complex $m): float`

### meanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**PHP:** `Mie::meanQSca(array $xs, array $weights, Complex $m): float`

### meanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**PHP:** `Mie::meanQAbs(array $xs, array $weights, Complex $m): float`

### henyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**PHP:** `Mie::henyeyGreensteinPhase(float $g, float $mu): float`

### henyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**PHP:** `Mie::henyeyGreensteinSample(float $g, float $u): float`

### rayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**PHP:** `Mie::rayleighPhase(float $mu): float`

### rayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**PHP:** `Mie::rayleighPhaseSample(float $u): float`

### radiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**PHP:** `Mie::radiusFromSizeParameter(float $x, float $wavelength, float $nMedium): float`

### wavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**PHP:** `Mie::wavelengthFromSizeParameter(float $x, float $radius, float $nMedium): float`

### efficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**PHP:** `Mie::efficiencyFromCrossSection(float $c, float $radius): float`

### massExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**PHP:** `Mie::massExtinctionCoefficient(float $qExt, float $radius, float $density): float`

### rayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**PHP:** `Mie::rayleighQBack(float $x, Complex $m): float`

### rayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**PHP:** `Mie::rayleighQExtSecondOrder(float $x, Complex $m): float`

### anomalousDiffractionQExtPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::anomalousDiffractionQExtPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### anomalousDiffractionQAbsPropagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::anomalousDiffractionQAbsPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighPhasePropagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**PHP:** `Mie::rayleighPhasePropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### henyeyGreensteinPhasePropagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::henyeyGreensteinPhasePropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### henyeyGreensteinSamplePropagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::henyeyGreensteinSamplePropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighPhaseSamplePropagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**PHP:** `Mie::rayleighPhaseSamplePropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### sizeParameterPropagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::sizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### relativeIndexPropagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**PHP:** `Mie::relativeIndexPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### crossSectionPropagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::crossSectionPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### radiusFromSizeParameterPropagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::radiusFromSizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### wavelengthFromSizeParameterPropagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::wavelengthFromSizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### efficiencyFromCrossSectionPropagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::efficiencyFromCrossSectionPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### massExtinctionCoefficientPropagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::massExtinctionCoefficientPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighQScaPropagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::rayleighQScaPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighQAbsPropagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::rayleighQAbsPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighQExtPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::rayleighQExtPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighQBackPropagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::rayleighQBackPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### rayleighQExtSecondOrderPropagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**PHP:** `Mie::rayleighQExtSecondOrderPropagate(array $values, array $stdDevs, ?array $correlation = null): array`

### anomalousDiffractionQExtU

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

**PHP:** `Mie::anomalousDiffractionQExtU(Measured $x, MeasuredComplex $m): MeasuredResult`

### anomalousDiffractionQAbsU

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

**PHP:** `Mie::anomalousDiffractionQAbsU(Measured $x, MeasuredComplex $m): MeasuredResult`

### henyeyGreensteinPhaseU

**In plain words:** Gives the Henyey-Greenstein phase density and its standard deviation from a measured mean cosine and scattering cosine.

**PHP:** `Mie::henyeyGreensteinPhaseU(Measured $g, Measured $mu): MeasuredResult`

### henyeyGreensteinSampleU

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured mean cosine and a measured uniform number.

**PHP:** `Mie::henyeyGreensteinSampleU(Measured $g, Measured $u): MeasuredResult`

### rayleighPhaseU

**In plain words:** Gives the Rayleigh phase density and its standard deviation from a measured scattering cosine.

**PHP:** `Mie::rayleighPhaseU(Measured $mu): MeasuredResult`

### rayleighPhaseSampleU

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured uniform number.

**PHP:** `Mie::rayleighPhaseSampleU(Measured $u): MeasuredResult`

### sizeParameterU

**In plain words:** Gives the size parameter and its standard deviation from a measured radius, wavelength and medium index.

**PHP:** `Mie::sizeParameterU(Measured $radius, Measured $wavelength, Measured $nMedium): MeasuredResult`

### relativeIndexU

**In plain words:** Gives the relative refractive index and its standard deviations from a measured particle index and medium index.

**PHP:** `Mie::relativeIndexU(MeasuredComplex $m, Measured $nMedium): MeasuredComplexResult`

### crossSectionU

**In plain words:** Gives a cross section and its standard deviation from measured inputs.

**PHP:** `Mie::crossSectionU(Measured $q, Measured $radius): MeasuredResult`

### radiusFromSizeParameterU

**In plain words:** Gives a radius and its standard deviation from measured inputs.

**PHP:** `Mie::radiusFromSizeParameterU(Measured $x, Measured $wavelength, Measured $nMedium): MeasuredResult`

### wavelengthFromSizeParameterU

**In plain words:** Gives a vacuum wavelength and its standard deviation from measured inputs.

**PHP:** `Mie::wavelengthFromSizeParameterU(Measured $x, Measured $radius, Measured $nMedium): MeasuredResult`

### efficiencyFromCrossSectionU

**In plain words:** Gives an efficiency and its standard deviation from measured inputs.

**PHP:** `Mie::efficiencyFromCrossSectionU(Measured $c, Measured $radius): MeasuredResult`

### massExtinctionCoefficientU

**In plain words:** Gives a mass extinction coefficient and its standard deviation from measured inputs.

**PHP:** `Mie::massExtinctionCoefficientU(Measured $qExt, Measured $radius, Measured $density): MeasuredResult`

### rayleighQScaU

**In plain words:** Gives the scattering efficiency and its standard deviation from measured inputs.

**PHP:** `Mie::rayleighQScaU(Measured $x, MeasuredComplex $m): MeasuredResult`

### rayleighQAbsU

**In plain words:** Gives the absorption efficiency and its standard deviation from measured inputs.

**PHP:** `Mie::rayleighQAbsU(Measured $x, MeasuredComplex $m): MeasuredResult`

### rayleighQExtU

**In plain words:** Gives the extinction efficiency and its standard deviation from measured inputs.

**PHP:** `Mie::rayleighQExtU(Measured $x, MeasuredComplex $m): MeasuredResult`

### rayleighQBackU

**In plain words:** Gives the backscattering efficiency and its standard deviation from measured inputs.

**PHP:** `Mie::rayleighQBackU(Measured $x, MeasuredComplex $m): MeasuredResult`

### rayleighQExtSecondOrderU

**In plain words:** Gives the extinction efficiency with the second-order term and its standard deviation from measured inputs.

**PHP:** `Mie::rayleighQExtSecondOrderU(Measured $x, MeasuredComplex $m): MeasuredResult`

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, forward_amplitude_u, back_amplitude_u, q_ext_optical_theorem_u, amplitude_s1_u, amplitude_s2_u, asymmetry_u, q_pr_u, q_back_u, lidar_ratio_u, mean_q_ext_u, mean_q_sca_u, mean_q_abs_u, q_ext_u, q_sca_u, q_abs_u, single_scattering_albedo_u, mueller_s11_u, mueller_s12_u, mueller_s33_u, mueller_s34_u, phase_function_u, linear_polarization_u
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

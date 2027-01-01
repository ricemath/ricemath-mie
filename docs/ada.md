**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

# Ada: ricemath_mie

This library calculates what happens when light meets a round particle. It is the Ada port of the
ricemath-mie crate. It uses no allocation and raises no exception for a bad input. Each function returns
a value and a `Fault` that tells you what went wrong.

## Install

The crate is not in the Alire index yet. Install from a copy of this repository. Use an Ada 2022 compiler.

With Alire, make a copy, then add the crate from the folder `ada/` of the copy. The crate name is the name in `ada/alire.toml`:

```sh
git clone https://github.com/ricemath/ricemath-mie
alr with ricemath_mie --use=ricemath-mie/ada
```

Use the path of your copy in `--use=`. Without `--use`, `alr with` fails, because the index has no such crate.

Without Alire, use the project file `ada/ricemath_mie.gpr` with `gprbuild`. In your own project file, write `with "ricemath-mie/ada/ricemath_mie.gpr";`.

## Use

Each package of the library is generic over the float type. Make an instance, then call it:

```ada
with Ricemath_Mie;
with Ricemath_Mie.Efficiency;

procedure Demo is
   package Eff is new Ricemath_Mie.Efficiency (Long_Float);
begin
   null;
end Demo;
```

These packages are generic: `Coefficients`, `Efficiency`, `Amplitude`, `Asymmetry`, `Backscatter`,
`Mueller`, `Phase` and `Rayleigh`. All are children of `Ricemath_Mie`. Use `Float` or `Long_Float`.
`Complex` is a record with the parts `Re` and `Im`. `Complex_Array` is an array of `Complex`.

Series functions need a work array. Call `Work_Len (X, Count, Fault)` of the instance of `Coefficients`
(it is also at `Eff.Shared`) and declare `Work : Eff.Complex_Array (1 .. Count)`. Reuse the array between
calls. Two calls at the same time need two arrays.

Common units: `X` is the size parameter, `M` is the relative refractive index and `Mu` is the cosine of the
scattering angle. All of them have no unit. Phase functions are per steradian.

## Errors

Every function has the out parameter `Fault : out Error`. `Fault.Kind` is `Ok`, `Invalid_Input` or
`No_Value`. `Invalid_Input` has `Name` and `Reason`. `No_Value` has `Why`. Check `Fault.Kind = Ok`
before you use the result. `Message (Fault)` gives the same text as the Rust library:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Functions

### Terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Ada call:** `Series.Terms (X, Count, Fault);` with `package Series is new Ricemath_Mie.Coefficients (Long_Float);`

**Parameter types:** `X : Long_Float`; `Count : out Natural`, `Fault : out Error`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` element count.

**It fails when:** The size parameter breaks its limit above. The function sets `Fault` and the result is not valid.

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

**Example:** `Series.Terms (X, Count, Fault); if Fault.Kind /= Ok then ... end if;`

### Work_Len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Ada call:** `Series.Work_Len (X, Count, Fault);` with `package Series is new Ricemath_Mie.Coefficients (Long_Float);`

**Parameter types:** `X : Long_Float`; `Count : out Natural`, `Fault : out Error`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` count of complex elements, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above. The function sets `Fault` and the result is not valid.

**Method:** Doubles the term count.

**Example:** `Series.Work_Len (X, Count, Fault); if Fault.Kind /= Ok then ... end if;`

### Coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Ada call:** `Series.Coefficients (X, M, A, B, Count, Fault);` with `package Series is new Ricemath_Mie.Coefficients (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `A, B : in out Complex_Array`, at least `Terms (X)` elements; `Count : out Natural`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable arrays of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each array; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Uses downward and upward recurrences for the Mie coefficients.

**Example:** `Series.Coefficients (X, M, A, B, Count, Fault); if Fault.Kind /= Ok then ... end if;`

### Internal_Coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Ada call:** `Series.Internal_Coefficients (X, M, C, D, Count, Fault);` with `package Series is new Ricemath_Mie.Coefficients (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `C, D : in out Complex_Array`, at least `Terms (X)` elements; `Count : out Natural`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable arrays of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each array, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. The function sets `Fault` and the result is not valid.

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

**Example:** `Series.Internal_Coefficients (X, M, C, D, Count, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Ada call:** `Eff.Q_Ext (X, M, Work, Value, Fault);` with `package Eff is new Ricemath_Mie.Efficiency (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums the real parts of the Mie coefficients.

**Example:** `Eff.Q_Ext (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Ada call:** `Eff.Q_Sca (X, M, Work, Value, Fault);` with `package Eff is new Ricemath_Mie.Efficiency (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums squared moduli of the Mie coefficients.

**Example:** `Eff.Q_Sca (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Ada call:** `Eff.Q_Abs (X, M, Work, Value, Fault);` with `package Eff is new Ricemath_Mie.Efficiency (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Subtracts the scattering sum from the extinction sum.

**Example:** `Eff.Q_Abs (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Single_Scattering_Albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Ada call:** `Eff.Single_Scattering_Albedo (X, M, Work, Value, Fault);` with `package Eff is new Ricemath_Mie.Efficiency (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. The function sets `Fault` and the result is not valid.

**Method:** Divides the scattering sum by the extinction sum.

**Example:** `Eff.Single_Scattering_Albedo (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Forward_Amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Ada call:** `Amp.Forward_Amplitude (X, M, Work, Value, Fault);` with `package Amp is new Ricemath_Mie.Amplitude (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Complex`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums coefficient pairs from highest order to lowest order.

**Example:** `Amp.Forward_Amplitude (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Back_Amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Ada call:** `Amp.Back_Amplitude (X, M, Work, Value, Fault);` with `package Amp is new Ricemath_Mie.Amplitude (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Complex`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums alternating coefficient differences from highest order to lowest order.

**Example:** `Amp.Back_Amplitude (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Ext_Optical_Theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Ada call:** `Amp.Q_Ext_Optical_Theorem (X, M, Work, Value, Fault);` with `package Amp is new Ricemath_Mie.Amplitude (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

**Example:** `Amp.Q_Ext_Optical_Theorem (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Amplitude_S1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Ada call:** `Amp.Amplitude_S1 (X, M, Mu, Work, Value, Fault);` with `package Amp is new Ricemath_Mie.Amplitude (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Complex`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums the angular Mie series with angular recurrences.

**Example:** `Amp.Amplitude_S1 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Amplitude_S2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Ada call:** `Amp.Amplitude_S2 (X, M, Mu, Work, Value, Fault);` with `package Amp is new Ricemath_Mie.Amplitude (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Complex`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums the angular Mie series with angular recurrences.

**Example:** `Amp.Amplitude_S2 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Ada call:** `Asym.Asymmetry (X, M, Work, Value, Fault);` with `package Asym is new Ricemath_Mie.Asymmetry (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. The function sets `Fault` and the result is not valid.

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

**Example:** `Asym.Asymmetry (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Ada call:** `Asym.Q_Pr (X, M, Work, Value, Fault);` with `package Asym is new Ricemath_Mie.Asymmetry (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Combines extinction with the direction-weighted scattering sum.

**Example:** `Asym.Q_Pr (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Q_Back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Ada call:** `Back.Q_Back (X, M, Work, Value, Fault);` with `package Back is new Ricemath_Mie.Backscatter (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

**Example:** `Back.Q_Back (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Lidar_Ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Ada call:** `Back.Lidar_Ratio (X, M, Work, Value, Fault);` with `package Back is new Ricemath_Mie.Backscatter (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. The function sets `Fault` and the result is not valid.

**Method:** Divides extinction by backscattering and multiplies by four pi.

**Example:** `Back.Lidar_Ratio (X, M, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Mueller_S11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Ada call:** `Mue.Mueller_S11 (X, M, Mu, Work, Value, Fault);` with `package Mue is new Ricemath_Mie.Mueller (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Averages the two squared amplitude moduli.

**Example:** `Mue.Mueller_S11 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Mueller_S12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Ada call:** `Mue.Mueller_S12 (X, M, Mu, Work, Value, Fault);` with `package Mue is new Ricemath_Mie.Mueller (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Takes half the difference of the squared amplitude moduli.

**Example:** `Mue.Mueller_S12 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Mueller_S33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Ada call:** `Mue.Mueller_S33 (X, M, Mu, Work, Value, Fault);` with `package Mue is new Ricemath_Mie.Mueller (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Takes the real part of S2 times the conjugate of S1.

**Example:** `Mue.Mueller_S33 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Mueller_S34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Ada call:** `Mue.Mueller_S34 (X, M, Mu, Work, Value, Fault);` with `package Mue is new Ricemath_Mie.Mueller (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

**Example:** `Mue.Mueller_S34 (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Phase_Function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Ada call:** `Pha.Phase_Function (X, M, Mu, Work, Value, Fault);` with `package Pha is new Ricemath_Mie.Phase (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. The function sets `Fault` and the result is not valid.

**Method:** Divides angular intensity by the total scattering normalization.

**Example:** `Pha.Phase_Function (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Linear_Polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Ada call:** `Pha.Linear_Polarization (X, M, Mu, Work, Value, Fault);` with `package Pha is new Ricemath_Mie.Phase (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`), `Mu : Long_Float` (cosine of the angle); `Work : in out Complex_Array`, at least `Work_Len (X)` elements; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable array of complex temporary values; at least `Work_Len (X)` elements; initial values do not matter.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. The function sets `Fault` and the result is not valid.

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

**Example:** `Pha.Linear_Polarization (X, M, Mu, Work, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Rayleigh_Q_Sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Ada call:** `Ray.Q_Sca (X, M, Value, Fault);` with `package Ray is new Ricemath_Mie.Rayleigh (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work array is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The function sets `Fault` and the result is not valid.

**Method:** Uses the Rayleigh dipole expression.

**Example:** `Ray.Q_Sca (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Rayleigh_Q_Abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Ada call:** `Ray.Q_Abs (X, M, Value, Fault);` with `package Ray is new Ricemath_Mie.Rayleigh (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work array is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The function sets `Fault` and the result is not valid.

**Method:** Uses the imaginary part of the Rayleigh dipole response.

**Example:** `Ray.Q_Abs (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Rayleigh_Q_Ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Ada call:** `Ray.Q_Ext (X, M, Value, Fault);` with `package Ray is new Ricemath_Mie.Rayleigh (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work array is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The function sets `Fault` and the result is not valid.

**Method:** Adds the Rayleigh scattering and absorption expressions.

**Example:** `Ray.Q_Ext (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Rayleigh_Q_Back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Ada call:** `Ray.Q_Back (X, M, Value, Fault);` with `package Ray is new Ricemath_Mie.Rayleigh (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work array is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The function sets `Fault` and the result is not valid.

**Method:** Uses the backward Rayleigh dipole expression.

**Example:** `Ray.Q_Back (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### Rayleigh_Q_Ext_Second_Order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Ada call:** `Ray.Q_Ext_Second_Order (X, M, Value, Fault);` with `package Ray is new Ricemath_Mie.Rayleigh (Long_Float);`

**Parameter types:** `X : Long_Float`, `M : Complex` (record with `Re`, `Im`); `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work array is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. The function sets `Fault` and the result is not valid.

**Method:** Applies the second-order Rayleigh extinction expression.

**Example:** `Ray.Q_Ext_Second_Order (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

Not in this language: henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, size_parameter, relative_index, cross_section, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section, mass_extinction_coefficient, Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, rayleigh_q_sca_batch, rayleigh_q_abs_batch, rayleigh_q_ext_batch, batch_kernel, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Ada call:** `Anom.Q_Ext (X, M, Value, Fault);` with `package Anom is new Ricemath_Mie.Anomalous_Diffraction (Long_Float);`. The package also has `Measured` overloads for inputs with an uncertainty (see the uncertainty section).

**Parameter types:** `X : Long_Float`, `M : Complex`; `Value : out Long_Float`; `Fault : out Error`. No work array is needed.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

**Example:** `Anom.Q_Ext (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Ada call:** `Anom.Q_Abs (X, M, Value, Fault);` with the same package as `anomalous_diffraction_q_ext`.

**Parameter types:** `X : Long_Float`, `M : Complex`; `Value : out Long_Float`; `Fault : out Error`. No work array is needed.

**Inputs:** as for `anomalous_diffraction_q_ext`.

**Result:** Dimensionless absorption efficiency. It is 0 for a real index.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. The function sets `Fault` and the result is not valid.

**Method:** Evaluates the absorbed part of the anomalous diffraction expression.

**Example:** `Anom.Q_Abs (X, M, Value, Fault); if Fault.Kind /= Ok then ... end if;`

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Ada call:** `Eff.Mean_Q_Ext (Xs, Ws, M, Work, Y, F);` with `package Eff is new Ricemath_Mie.Efficiency (Long_Float);`.

**Result:** Area-weighted mean of the extinction efficiency over the sizes. Errors are as for `Q_Ext`. The mean is not valid when the result is not finite.

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Ada call:** `Eff.Mean_Q_Sca (Xs, Ws, M, Work, Y, F);` with the same package as `mean_q_ext`.

**Result:** Area-weighted mean of the scattering efficiency over the sizes. Errors are as for `Q_Sca`. The mean is not valid when the result is not finite.

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Ada call:** `Eff.Mean_Q_Abs (Xs, Ws, M, Work, Y, F);` with the same package as `mean_q_ext`.

**Result:** Area-weighted mean of the absorption efficiency over the sizes. Errors are as for `Q_Abs`. The mean is not valid when the result is not finite.

### anomalous_diffraction_q_ext_u

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

Ada call: the `Measured` overload of `Anomalous_Diffraction.Q_Ext` with `Result : out U.Output` (see the uncertainty section).

### anomalous_diffraction_q_ext_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

Ada call: the `Measured` overload of `Anomalous_Diffraction.Q_Ext` with a `U.Correlation` argument (see the uncertainty section).

### anomalous_diffraction_q_abs_u

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

Ada call: the `Measured` overload of `Anomalous_Diffraction.Q_Abs` with `Result : out U.Output` (see the uncertainty section).

### anomalous_diffraction_q_abs_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

Ada call: the `Measured` overload of `Anomalous_Diffraction.Q_Abs` with a `U.Correlation` argument (see the uncertainty section).

### Relative_Index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Ada call:** `Phys.Relative_Index (M_Particle, N_Medium, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `M_Particle : Complex`, `N_Medium : Long_Float`; `Value : out Complex`.

**Inputs:**

- `m_particle`: dimensionless complex index of the particle; finite nonnegative parts, modulus greater than 0 and at most 1000.
- `n_medium`: refractive index of the medium; finite and greater than 0.

**Result:** The index of the particle relative to the medium, dimensionless: both parts divided by `n_medium`.

**It fails when:** `m_particle` or `n_medium` breaks a limit above (`m` is checked first), or a part of the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Divides each part of `m_particle` by `n_medium`.

**Example:** `Phys.Relative_Index ((1.5, 0.0), 1.33, M, Fault);` gives `M.Re = 1.12781954887218E+00, M.Im = 0.0` and `Fault.Kind = Ok`.

### Cross_Section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Ada call:** `Phys.Cross_Section (Q, Radius, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `Q : Long_Float`, `Radius : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: sphere radius, in any length unit; finite and greater than 0.

**Result:** The cross section in the length unit of `radius`, squared.

**It fails when:** `q` or `radius` breaks a limit above (`q` is checked first), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `q * pi * radius * radius`, from left to right.

**Example:** `Phys.Cross_Section (2.0, 0.5, Value, Fault);` gives `1.57079632679490E+00` and `Fault.Kind = Ok`.

### Radius_From_Size_Parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Ada call:** `Phys.Radius_From_Size_Parameter (X, Wavelength, N_Medium, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `X`, `Wavelength`, `N_Medium : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0.
- `wavelength`: vacuum wavelength, in any length unit; finite and greater than 0.
- `n_medium`: refractive index of the medium; finite and greater than 0.

**Result:** The radius, in the unit of `wavelength`.

**It fails when:** An input breaks a limit above (checked in the order x, wavelength, n_medium), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `x * wavelength / (2 * pi * n_medium)`.

**Example:** `Phys.Radius_From_Size_Parameter (1.0, 0.5, 1.0, Value, Fault);` gives `7.95774715459477E-02` and `Fault.Kind = Ok`.

### Wavelength_From_Size_Parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Ada call:** `Phys.Wavelength_From_Size_Parameter (X, Radius, N_Medium, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `X`, `Radius`, `N_Medium : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0.
- `radius`: sphere radius, in any length unit; finite and greater than 0.
- `n_medium`: refractive index of the medium; finite and greater than 0.

**Result:** The vacuum wavelength, in the unit of `radius`.

**It fails when:** An input breaks a limit above (checked in the order x, radius, n_medium), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `2 * pi * radius * n_medium / x`.

**Example:** `Phys.Wavelength_From_Size_Parameter (1.0, 0.5, 1.0, Value, Fault);` gives `3.14159265358979E+00` and `Fault.Kind = Ok`.

### Size_Parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Ada call:** `Phys.Size_Parameter (Radius, Wavelength, N_Medium, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `Radius`, `Wavelength`, `N_Medium : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `radius`: sphere radius; finite and greater than 0.
- `wavelength`: vacuum wavelength, same unit as `radius`; finite and greater than 0.
- `n_medium`: refractive index of the medium; finite and greater than 0.

**Result:** The dimensionless size parameter `x`.

**It fails when:** An input breaks a limit above (checked in the order radius, wavelength, n_medium), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `2 * pi * radius * n_medium / wavelength`.

**Example:** `Phys.Size_Parameter (0.5, 0.5, 1.33, Value, Fault);` gives `8.35663645854885E+00` and `Fault.Kind = Ok`.

### Efficiency_From_Cross_Section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Ada call:** `Phys.Efficiency_From_Cross_Section (C, Radius, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `C`, `Radius : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `c`: cross-section area; finite and at least 0.
- `radius`: sphere radius; finite and greater than 0.

**Result:** The dimensionless efficiency.

**It fails when:** An input breaks a limit above (checked in the order c, radius), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `c / (pi * radius**2)`.

**Example:** `Phys.Efficiency_From_Cross_Section (1.5707963267949, 0.5, Value, Fault);` gives `2.0` (to rounding) and `Fault.Kind = Ok`.

### Mass_Extinction_Coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Ada call:** `Phys.Mass_Extinction_Coefficient (Q_Ext, Radius, Density, Value, Fault);` with `package Phys is new Ricemath_Mie.Physical (Long_Float);`

**Parameter types:** `Q_Ext`, `Radius`, `Density : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `q_ext`: extinction efficiency; finite and at least 0.
- `radius`: sphere radius; finite and greater than 0.
- `density`: particle mass density; finite and greater than 0.

**Result:** Area per mass, in the units of `radius` and `density`.

**It fails when:** An input breaks a limit above (checked in the order q_ext, radius, density), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `3 * q_ext / (4 * density * radius)`.

**Example:** `Phys.Mass_Extinction_Coefficient (2.0, 1.0E-6, 1500.0, Value, Fault);` gives `1.0E+03` and `Fault.Kind = Ok`.

### Henyey_Greenstein_Phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Ada call:** `Samp.Henyey_Greenstein_Phase (G, Mu, Value, Fault);` with `package Samp is new Ricemath_Mie.Sampling (Long_Float);`

**Parameter types:** `G`, `Mu : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `g`: dimensionless asymmetry parameter; finite and strictly between -1 and 1.
- `mu`: cosine of the scattering angle; finite, from -1 to 1.

**Result:** The normalized phase function, in sr^-1.

**It fails when:** `g` or `mu` breaks a limit above (`g` is checked first), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates `(1 - g^2) / (4 pi d sqrt(d))` with `d = (1 - g)^2 + 2 g (1 - mu)`.

**Example:** `Samp.Henyey_Greenstein_Phase (0.5, 0.5, Value, Fault);` gives `9.18881492369653E-02` and `Fault.Kind = Ok`.

### Henyey_Greenstein_Sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Ada call:** `Samp.Henyey_Greenstein_Sample (G, U, Value, Fault);` with `package Samp is new Ricemath_Mie.Sampling (Long_Float);`

**Parameter types:** `G`, `U : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `g`: dimensionless asymmetry parameter; finite and strictly between -1 and 1.
- `u`: uniform number; finite, from 0 to 1.

**Result:** The scattering cosine from -1 to 1. `U = 0` gives -1 and `U = 1` gives 1.

**It fails when:** `g` or `u` breaks a limit above (`g` is checked first), or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Inverts the cumulative distribution; for `abs G < 0.001` it uses a first-order form.

**Example:** `Samp.Henyey_Greenstein_Sample (0.5, 0.25, Value, Fault);` gives `2.50000000000000E-01` and `Fault.Kind = Ok`.

### Rayleigh_Phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Ada call:** `Samp.Rayleigh_Phase (Mu, Value, Fault);` with `package Samp is new Ricemath_Mie.Sampling (Long_Float);`

**Parameter types:** `Mu : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `mu`: cosine of the scattering angle; finite, from -1 to 1.

**Result:** The normalized phase function `3 (1 + mu^2) / (16 pi)`, in sr^-1.

**It fails when:** `mu` breaks the limit above, or the result is not finite. The procedure sets `Fault` and the result is not valid.

**Method:** Calculates the formula above in the type of the call.

**Example:** `Samp.Rayleigh_Phase (0.5, Value, Fault);` gives `7.46038795743259E-02` and `Fault.Kind = Ok`.

### Rayleigh_Phase_Sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Ada call:** `Samp.Rayleigh_Phase_Sample (U, Value, Fault);` with `package Samp is new Ricemath_Mie.Sampling (Long_Float);`

**Parameter types:** `U : Long_Float`; `Value : out Long_Float`.

**Inputs:**

- `u`: uniform number; finite, from 0 to 1.

**Result:** The scattering cosine from -1 to 1. `U = 0.5` gives 0.

**It fails when:** `u` breaks the limit above. For `U = 1.5` the message is `invalid input u: must be finite and between 0 and 1`. The procedure sets `Fault` and the result is not valid.

**Method:** Inverts the cumulative distribution with a closed cubic-root form.

**Example:** `Samp.Rayleigh_Phase_Sample (0.25, Value, Fault);` gives `-5.96071637983322E-01` and `Fault.Kind = Ok`.

## Example

The program is [ada/examples/mie_example.adb](../ada/examples/mie_example.adb). It finds the efficiencies
of a sphere with `X = 1.0` and `M = 1.5 + 0.0i`. Then it makes one error with `X = 0.0`. The test
`Doc_Tests` keeps this page equal to the program. To run it, use
`gprbuild -P ada/examples/ricemath_mie_examples.gpr` and start `show_example`.

<!-- code of ada/examples/mie_example.adb -->
```ada
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Mie;
with Ricemath_Mie.Efficiency;

package body Mie_Example is
   package Efficiency is new Ricemath_Mie.Efficiency (Long_Float);
   package Float_IO is new Ada.Text_IO.Float_IO (Long_Float);

   function Image (Value : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Float_IO.Put (Text, Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   function Output return String is
      X      : constant Long_Float := 1.0;
      M      : constant Efficiency.Complex := (Re => 1.5, Im => 0.0);
      Count  : Natural;
      Fault  : Ricemath_Mie.Error;
      Value  : Long_Float;
      Result : Unbounded_String;
   begin
      Efficiency.Shared.Work_Len (X, Count, Fault);
      declare
         Work : Efficiency.Complex_Array (1 .. Count);
      begin
         Efficiency.Q_Ext (X, M, Work, Value, Fault);
         Append (Result, "q_ext = " & Image (Value) & ASCII.LF);
         Efficiency.Q_Sca (X, M, Work, Value, Fault);
         Append (Result, "q_sca = " & Image (Value) & ASCII.LF);
         Efficiency.Single_Scattering_Albedo (X, M, Work, Value, Fault);
         Append (Result, "albedo = " & Image (Value) & ASCII.LF);
         Efficiency.Q_Ext (0.0, M, Work, Value, Fault);
         Append (Result, "error = " & Ricemath_Mie.Message (Fault) & ASCII.LF);
      end;
      return To_String (Result);
   end Output;
end Mie_Example;
```

<!-- expected output of ada/examples/show_example -->
```text
q_ext = 0.215098
q_sca = 0.215098
albedo = 1.000000
error = invalid input x: must be finite and between 2^-20 and 1e4
```

## Uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The five `Rayleigh` functions have same-name overloads for inputs with a standard deviation. The plain
calls do not change: their signatures, results, errors and dependencies stay as they are. Both calls
side by side (`U` is the `Uncertain` instance inside the `Rayleigh` instance):

```ada
--  plain call
Q_Sca (0.1, (1.5, 0.01), Value, Fault);
--  call with uncertainty: x, m_re and m_im each have a Value and a Std_Dev
Q_Sca ((0.1, 0.001), ((1.5, 0.01), (0.01, 0.0)), Result, Fault);
Ada.Text_IO.Put_Line (U.Image (Result));
```

The inputs are `U.Measured` values (`Value`, `Std_Dev`); the complex index is a `U.Measured_Complex`.

`Result.Value` has the bits of the plain call. `Result.Grad` is the full gradient for x, m_re and m_im,
also for exact inputs (`Std_Dev = 0.0`). The standard deviation uses the full covariance sum; the default
is independent inputs, and a `U.Correlation` matrix can come before `Result`. `Fault` is the plain error.
A `Std_Dev` that is negative, infinite or NaN raises `U.Std_Dev_Error`, and a matrix that is not valid
raises `U.Correlation_Error`.

`Result.Note` belongs to that output. When an input plus or minus 2 standard deviations leaves its range,
or a seam is within reach, the call still succeeds and `Result.Note.Kind` is `Near_Limit`; `Note.Input`
names the input. `U.Image (Result)` shows `value +/- std_dev (near_limit: x)`. An output that jumps at a
seam has no value: `U.Nominal` raises `U.Unavailable_Error`, and a call with no available output raises it
too. The plain calls do not change.

### Functions with an uncertainty form

Each function that has an uncertainty form in the C header (`_u` or `_propagate`) has a `Measured`
overload in Ada.

- `Ricemath_Mie.Rayleigh`: `Q_Ext`, `Q_Sca`, `Q_Abs`, `Q_Back`, `Q_Ext_Second_Order`.
- `Ricemath_Mie.Anomalous_Diffraction`: `Q_Ext`, `Q_Abs` (the C names `anomalous_diffraction_q_ext` and `anomalous_diffraction_q_abs`).
- `Ricemath_Mie.Physical`: `Relative_Index`, `Size_Parameter`, `Radius_From_Size_Parameter`,
  `Wavelength_From_Size_Parameter`, `Cross_Section`, `Efficiency_From_Cross_Section`,
  `Mass_Extinction_Coefficient`.
- `Ricemath_Mie.Sampling`: `Henyey_Greenstein_Phase`, `Henyey_Greenstein_Sample`, `Rayleigh_Phase`,
  `Rayleigh_Phase_Sample`.

Example: `Henyey_Greenstein_Phase` with g = 0.5 and mu = 0.25, as a plain call and with a standard
deviation on each input (source: `ada/examples/uncertain_example.adb`).

```ada
package Sampling is new Ricemath_Mie.Sampling (Long_Float);
package U renames Sampling.Unc;
--  plain call
Sampling.Henyey_Greenstein_Phase (0.5, 0.25, Value, Fault);
--  call with uncertainty
Sampling.Henyey_Greenstein_Phase ((0.5, 0.01), (0.25, 0.02), Result, Fault);
Ada.Text_IO.Put_Line ("with uncertainty = " & U.Image (Result));
```

The program prints:

```text
plain value =  5.96831036594608E-02
with uncertainty = 5.96831036594608E-02 +/- 2.17988626880959E-03
```

## Release notes

- 0.1.1: the Ada port has the functions of this page. Results follow the Rust library.

## Licence

MIT or Apache-2.0, at your option.

## Technical notes
### Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `forward_amplitude_u` | Not exported; the Ada form comes with its own task. |
| `back_amplitude_u` | Not exported; the Ada form comes with its own task. |
| `q_ext_optical_theorem_u` | Not exported; the Ada form comes with its own task. |
| `amplitude_s1_u` | Not exported; the Ada form comes with its own task. |
| `amplitude_s2_u` | Not exported; the Ada form comes with its own task. |
| `asymmetry_u` | Not exported; the Ada form comes with its own task. |
| `q_pr_u` | Not exported; the Ada form comes with its own task. |
| `q_back_u` | Not exported; the Ada form comes with its own task. |
| `lidar_ratio_u` | Not exported; the Ada form comes with its own task. |
| `mean_q_ext_u` | Not exported; the Ada form comes with its own task. |
| `mean_q_sca_u` | Not exported; the Ada form comes with its own task. |
| `mean_q_abs_u` | Not exported; the Ada form comes with its own task. |
| `q_ext_u` | Not exported; the Ada form comes with its own task. |
| `q_sca_u` | Not exported; the Ada form comes with its own task. |
| `q_abs_u` | Not exported; the Ada form comes with its own task. |
| `single_scattering_albedo_u` | Not exported; the Ada form comes with its own task. |
| `mueller_s11_u` | Not exported; the Ada form comes with its own task. |
| `mueller_s12_u` | Not exported; the Ada form comes with its own task. |
| `mueller_s33_u` | Not exported; the Ada form comes with its own task. |
| `mueller_s34_u` | Not exported; the Ada form comes with its own task. |
| `phase_function_u` | Not exported; the Ada form comes with its own task. |
| `linear_polarization_u` | Not exported; the Ada form comes with its own task. |


`tools/ada_uncertainty_coverage.py --check` runs in `tools/gate.sh` and fails when a `Measured` overload is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

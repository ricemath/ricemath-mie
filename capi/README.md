# ricemath-mie C library

The C interface of `ricemath-mie`. The header is `include/ricemath_mie.h`; the page is `docs/c-api.md`.

## Number types

Each function with a real input has these forms:

- `rm_mie_NAME`: `double`. `rm_mie_NAME_f32`: `float`.
- `rm_mie_NAME_ratio`: an `rm_ratio` (`int64_t num`, `int64_t den`) for each real input. A `den` of 0
  is an error. The result is a `double`; an exact result is an `rm_ratio`, and a result that does not
  fit in it is an error.
- `rm_mie_NAME_i64`: an `int64_t` for each real input. C changes an `int64_t` to `double` with no
  message, also above 2^53; this form gives an error for a whole number that `double` cannot hold.

Example, with its output:

```c
#include "ricemath_mie.h"
#include <stdint.h>
#include <stdio.h>
int main(void) {
    rm_mie_error_detail detail;
    float single = 0;
    double plain = 0, exact_int = 0, too_big = 0;
    rm_ratio mass = {0, 1};
    rm_ratio half = {1, 2};
    rm_ratio index = {133, 100};
    rm_ratio q = {2, 1};
    rm_ratio radius = {1, 1000000};
    rm_ratio density = {1500, 1};
    int32_t code = rm_mie_size_parameter_f32(0.5f, 0.5f, 1.33f, &single, &detail);
    if (code != 0) return 1;
    printf("f32 %.5f\n", (double)single);
    code = rm_mie_size_parameter_ratio(half, half, index, &plain, &detail);
    if (code != 0) return 1;
    printf("ratio %.6f\n", plain);
    code = rm_mie_size_parameter_i64(1, 2, 1, &exact_int, &detail);
    if (code != 0) return 1;
    printf("i64 %.6f\n", exact_int);
    code = rm_mie_size_parameter_i64(9007199254740993, 1, 1, &too_big, &detail);
    printf("2^53+1 %d %s\n", (int)rm_mie_error_kind(code), detail.field);
    code = rm_mie_mass_extinction_coefficient_ratio(q, radius, density, &mass, &detail);
    if (code != 0) return 1;
    printf("exact %lld/%lld\n", (long long)mass.num, (long long)mass.den);
    return 0;
}
```

```text
f32 8.35664
ratio 8.356636
i64 3.141593
2^53+1 1 radius
exact 1000/1
```

`rm_mie_mean_q_ext`, `rm_mie_mean_q_sca` and `rm_mie_mean_q_abs` have no `_ratio` and `_i64` form:
they take arrays of real numbers, and the form needs a work array of `double`, which the library does not
allocate. The generated files are `src/forms.rs` and `tests/forms_generated.rs`
(`python3 -I tools/gen_c_forms.py`).

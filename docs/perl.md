# Perl

## Status

The distribution `Math::RiceMath::Mie` in `perl/` is complete: bindings for every
numerical function in f64 and f32, fixture replay with equal bits, this document and a
checked example. It is not on CPAN and there is no release.

## Why this route

The binding is pure Perl over the C library through `FFI::Platypus` 2.x. It needs no
C compiler and no XS code. The binding has no numerical formulas of its own: every result
is computed by the C library `capi/`, so it has the bits of the Rust core. See
[the C document](c-api.md) for the C functions.

## Setup

From the repository root, build the C library and run the example:

```sh
cargo build --release -p ricemath-mie-capi
perl -Iperl/lib perl/examples/example.pl
```

`FFI::Platypus` 2.00 or later must be installed. The module loads the shared library
`target/release/libricemath_mie_capi.so` (`.dylib` on macOS) relative to the checkout.
Set `RICEMATH_MIE_LIB` to use another file. A missing library dies with
`Math::RiceMath::Mie::Error::LibraryNotFound`.

## API

Import names with `use Math::RiceMath::Mie qw(q_ext terms);`. All names in `@EXPORT_OK`
are listed below. Arguments are positional. The index `m` is an array ref `[re, im]`, a
hash ref `{re, im}` or a real number. The optional last argument `work` is a count of
work elements; the default is `work_len(x)`. `mu` is the scattering-angle cosine. A
complex result is a hash ref `{re, im}`. `coefficients` and `internal_coefficients`
return `{count, a, b}` or `{count, c, d}` with lists of `{re, im}`. Each `_f32` twin
rounds inputs to f32, computes in f32 and returns the widened result.

| Function | f32 twin | C function | Arguments | Result |
|---|---|---|---|---|
| `terms` | `terms_f32` | `rm_mie_terms` | `x` | integer |
| `work_len` | `work_len_f32` | `rm_mie_work_len` | `x` | integer |
| `coefficients` | `coefficients_f32` | `rm_mie_coefficients` | `x, m, a, b` | hash |
| `internal_coefficients` | `internal_coefficients_f32` | `rm_mie_internal_coefficients` | `x, m, c, d` | hash |
| `forward_amplitude` | `forward_amplitude_f32` | `rm_mie_forward_amplitude` | `x, m, work` | `{re, im}` |
| `back_amplitude` | `back_amplitude_f32` | `rm_mie_back_amplitude` | `x, m, work` | `{re, im}` |
| `q_ext_optical_theorem` | `q_ext_optical_theorem_f32` | `rm_mie_q_ext_optical_theorem` | `x, m, work` | number |
| `amplitude_s1` | `amplitude_s1_f32` | `rm_mie_amplitude_s1` | `x, m, mu, work` | `{re, im}` |
| `amplitude_s2` | `amplitude_s2_f32` | `rm_mie_amplitude_s2` | `x, m, mu, work` | `{re, im}` |
| `asymmetry` | `asymmetry_f32` | `rm_mie_asymmetry` | `x, m, work` | number |
| `q_pr` | `q_pr_f32` | `rm_mie_q_pr` | `x, m, work` | number |
| `q_back` | `q_back_f32` | `rm_mie_q_back` | `x, m, work` | number |
| `lidar_ratio` | `lidar_ratio_f32` | `rm_mie_lidar_ratio` | `x, m, work` | number |
| `q_ext` | `q_ext_f32` | `rm_mie_q_ext` | `x, m, work` | number |
| `q_sca` | `q_sca_f32` | `rm_mie_q_sca` | `x, m, work` | number |
| `q_abs` | `q_abs_f32` | `rm_mie_q_abs` | `x, m, work` | number |
| `single_scattering_albedo` | `single_scattering_albedo_f32` | `rm_mie_single_scattering_albedo` | `x, m, work` | number |
| `mean_q_ext` | `mean_q_ext_f32` | `rm_mie_mean_q_ext` | `xs, weights, m, work` | number |
| `mean_q_sca` | `mean_q_sca_f32` | `rm_mie_mean_q_sca` | `xs, weights, m, work` | number |
| `mean_q_abs` | `mean_q_abs_f32` | `rm_mie_mean_q_abs` | `xs, weights, m, work` | number |
| `anomalous_diffraction_q_ext` | `anomalous_diffraction_q_ext_f32` | `rm_mie_anomalous_diffraction_q_ext` | `x, m` | number |
| `anomalous_diffraction_q_abs` | `anomalous_diffraction_q_abs_f32` | `rm_mie_anomalous_diffraction_q_abs` | `x, m` | number |
| `mueller_s11` | `mueller_s11_f32` | `rm_mie_mueller_s11` | `x, m, mu, work` | number |
| `mueller_s12` | `mueller_s12_f32` | `rm_mie_mueller_s12` | `x, m, mu, work` | number |
| `mueller_s33` | `mueller_s33_f32` | `rm_mie_mueller_s33` | `x, m, mu, work` | number |
| `mueller_s34` | `mueller_s34_f32` | `rm_mie_mueller_s34` | `x, m, mu, work` | number |
| `phase_function` | `phase_function_f32` | `rm_mie_phase_function` | `x, m, mu, work` | number |
| `linear_polarization` | `linear_polarization_f32` | `rm_mie_linear_polarization` | `x, m, mu, work` | number |
| `henyey_greenstein_phase` | `henyey_greenstein_phase_f32` | `rm_mie_henyey_greenstein_phase` | `g, mu` | number |
| `henyey_greenstein_sample` | `henyey_greenstein_sample_f32` | `rm_mie_henyey_greenstein_sample` | `g, u` | number |
| `rayleigh_phase` | `rayleigh_phase_f32` | `rm_mie_rayleigh_phase` | `mu` | number |
| `rayleigh_phase_sample` | `rayleigh_phase_sample_f32` | `rm_mie_rayleigh_phase_sample` | `u` | number |
| `size_parameter` | `size_parameter_f32` | `rm_mie_size_parameter` | `radius, wavelength, n_medium` | number |
| `relative_index` | `relative_index_f32` | `rm_mie_relative_index` | `m_particle, n_medium` | `{re, im}` |
| `cross_section` | `cross_section_f32` | `rm_mie_cross_section` | `q, radius` | number |
| `radius_from_size_parameter` | `radius_from_size_parameter_f32` | `rm_mie_radius_from_size_parameter` | `x, wavelength, n_medium` | number |
| `wavelength_from_size_parameter` | `wavelength_from_size_parameter_f32` | `rm_mie_wavelength_from_size_parameter` | `x, radius, n_medium` | number |
| `efficiency_from_cross_section` | `efficiency_from_cross_section_f32` | `rm_mie_efficiency_from_cross_section` | `c, radius` | number |
| `mass_extinction_coefficient` | `mass_extinction_coefficient_f32` | `rm_mie_mass_extinction_coefficient` | `q_ext, radius, density` | number |
| `rayleigh_q_sca` | `rayleigh_q_sca_f32` | `rm_mie_rayleigh_q_sca` | `x, m` | number |
| `rayleigh_q_abs` | `rayleigh_q_abs_f32` | `rm_mie_rayleigh_q_abs` | `x, m` | number |
| `rayleigh_q_ext` | `rayleigh_q_ext_f32` | `rm_mie_rayleigh_q_ext` | `x, m` | number |
| `rayleigh_q_back` | `rayleigh_q_back_f32` | `rm_mie_rayleigh_q_back` | `x, m` | number |
| `rayleigh_q_ext_second_order` | `rayleigh_q_ext_second_order_f32` | `rm_mie_rayleigh_q_ext_second_order` | `x, m` | number |

## Errors

A non-zero code of the C library dies with an object of a subclass of
`Math::RiceMath::Mie::Error`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or
`UnknownError`. Test the kind with `->isa`. The object has the methods `status` (the full
C code), `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`,
`expected_value` and `found_value`; the last five are `undef` when the C library gives no
value. Stringified, the object reads `kind_name: field: reason`.

## Lint and tests

`tools/gate.sh` runs these Perl steps:

- `perl -c` on every file, and `podchecker` on every `.pm` file;
- `perlcritic` at severity 3 with `perl/.perlcriticrc`;
- `perltidy` with `perl/.perltidyrc`, which must show no change;
- `prove -I perl/lib -r perl/t`, which runs every test, including `20-docs.t` (the example
  and this document) and `21-dist.t` (`perl Makefile.PL`, `make distcheck` and
  `make dist` in a temporary copy outside the tree).

A critic exception is a line comment with a policy and a reason:

```perl
no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven symbols.
```

## Example

[The example](../perl/examples/example.pl) models the same water droplet as
[the C example](../capi/examples/example.c) and [the Python example](python.md): radius
0.5 and vacuum wavelength 0.55 micrometres, medium index 1 and particle index 1.33.
It prints f64 results with 15 significant digits, f32 with 6, then catches
`Math::RiceMath::Mie::Error::InvalidInput` for `q_ext(2e4, m)` and prints its code, kind,
kind name and field. `perl/t/20-docs.t` checks that this block equals the script and that
the output equals the text block after the marker.

```perl
#!/usr/bin/perl
# Water droplet: lengths are in micrometres, like the C and Python examples.
use strict;
use warnings;
use Math::RiceMath::Mie qw(
    size_parameter relative_index work_len q_ext q_sca q_abs
    asymmetry cross_section phase_function amplitude_s1 q_ext_f32
);

my ( $radius, $wavelength, $n_medium ) = ( 0.5, 0.55, 1.0 );
my $x = size_parameter( $radius, $wavelength, $n_medium );
printf "size_parameter = %.15g\n", $x;
my $m = relative_index( 1.33, $n_medium );
printf "relative_index = %.15g %.15g\n", $m->{re}, $m->{im};
printf "work_len = %d\n",                work_len($x);
my $ext = q_ext( $x, $m );
printf "q_ext = %.15g\n",         $ext;
printf "q_sca = %.15g\n",         q_sca( $x, $m );
printf "q_abs = %.15g\n",         q_abs( $x, $m );
printf "asymmetry = %.15g\n",     asymmetry( $x, $m );
printf "cross_section = %.15g\n", cross_section( $ext, $radius );

for my $mu ( -1, 0, 1 ) {
    printf "phase_function(%d) = %.15g\n", $mu, phase_function( $x, $m, $mu );
}
my $s1 = amplitude_s1( $x, $m, 1.0 );
printf "amplitude_s1(1) = %.15g %.15g\n", $s1->{re}, $s1->{im};
printf "q_ext_f32 = %.6g\n",              q_ext_f32( $x, $m );

my $ok = eval { q_ext( 2e4, $m ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Mie::Error::InvalidInput') ) {
    printf "q_ext(2e4) = %d %d %s %s\n", $error->status, $error->kind, $error->kind_name,
        $error->field;
}
else {
    print "q_ext(2e4) did not fail as expected\n";
}
```

<!-- expected output of perl/examples/example.pl -->
```text
size_parameter = 5.71198664289053
relative_index = 1.33 0
work_len = 46
q_ext = 3.92639210421455
q_sca = 3.92639210421455
q_abs = 0
asymmetry = 0.855569147269044
cross_section = 3.08378114742835
phase_function(-1) = 0.0102390345096381
phase_function(0) = 0.00750128811449071
phase_function(1) = 2.67545744925453
amplitude_s1(1) = 32.0263940431061 -7.14582038829476
q_ext_f32 = 3.92639
q_ext(2e4) = 257 1 invalid_input x
```

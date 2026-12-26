# Choose a Mie scattering function

Find Rust functions for homogeneous-sphere Mie scattering: dimensionless efficiencies and amplitudes, phase functions in `sr^-1`, polarization, and cross sections in length units squared.

## What you can compute

The pages follow the task order in the [README](../../README.md#what-you-can-compute).

- [Compute Mie scattering efficiencies](mie-scattering-efficiencies.md): Compute extinction, scattering, absorption, and backscattering efficiencies.
- [Compute asymmetry and radiation pressure efficiency](asymmetry-and-radiation-pressure.md): Compute the mean scattering-angle cosine and radiation pressure efficiency.
- [Compute Mie coefficients and size work slices](mie-coefficients-and-work-slices.md): Obtain complex series coefficients and size caller-owned buffers.
- [Compute scattering amplitudes S1 and S2](scattering-amplitudes.md): Evaluate perpendicular and parallel complex amplitudes at an angle cosine.
- [Compute Mueller matrix elements](mueller-matrix-elements.md): Evaluate intensity and polarization combinations of the Mie amplitudes.
- [Compute the phase function and linear polarization](phase-function-and-polarization.md): Normalize angular intensity over the sphere and compute the degree of linear polarization.
- [Compute small-sphere efficiencies in the Rayleigh dipole limit](rayleigh-small-sphere-efficiencies.md): Evaluate the dipole formulas without work slices.
- [Convert physical quantities to Mie inputs and cross sections](size-parameter-relative-index-and-cross-section.md): Convert physical lengths and indices to inputs and efficiencies to areas.

## Which function do I need?

| Question or synonym | Functions | Guide |
|---|---|---|
| How much light is extinguished, scattered, or absorbed? | `q_ext`, `q_sca`, `q_abs` | [Mie efficiencies](mie-scattering-efficiencies.md) |
| What is the backscatter efficiency? | `q_back` | [Backscattering convention](mie-scattering-efficiencies.md) |
| What is g, the mean cosine, or radiation pressure efficiency? | `asymmetry`, `q_pr` | [Asymmetry and pressure](asymmetry-and-radiation-pressure.md) |
| How do I get a_n and b_n, the Riccati–Bessel coefficients, or size buffers? | `coefficients`, `terms`, `work_len` | [Coefficients and work slices](mie-coefficients-and-work-slices.md) |
| What are the perpendicular and parallel scattering amplitudes S1 and S2? | `amplitude_s1`, `amplitude_s2` | [Scattering amplitudes](scattering-amplitudes.md) |
| How do I get the scattering matrix or Mueller intensity elements? | `mueller_s11`, `mueller_s12`, `mueller_s33`, `mueller_s34` | [Mueller elements](mueller-matrix-elements.md) |
| What is the normalized angular intensity or degree of linear polarization? | `phase_function`, `linear_polarization` | [Phase function and polarization](phase-function-and-polarization.md) |
| How do I use the small-particle or Rayleigh dipole approximation? | `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext` | [Small-sphere efficiencies](rayleigh-small-sphere-efficiencies.md) |
| How do I convert radius and vacuum wavelength to x, particle index to relative m, or efficiency to area? | `size_parameter`, `relative_index`, `cross_section` | [Physical inputs and cross sections](size-parameter-relative-index-and-cross-section.md) |

## Measured inputs

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a value and a standard deviation for each input and get the standard deviation of the result.

All README task groups have pages. See the [validation report](../validation-report.json) and
[plan](../../PLAN.md) for the measured checks and their limits.

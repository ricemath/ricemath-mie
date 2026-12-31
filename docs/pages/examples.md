# Worked examples

These examples show how to turn measurements into scattering results.

## Estimate how much light a bead removes

A bead has a radius of 0.5 micrometres in a medium with index 1.0. The vacuum wavelength is 0.55 micrometres, and the bead index is 1.33.

```rust
use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};
let radius = 0.5_f64; // micrometres
let wavelength = 0.55; // micrometres
let x = size_parameter(radius, wavelength, 1.0).unwrap();
let m = Complex::new(1.33, 0.0);
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let q = q_ext(x, m, &mut work).unwrap();
let area = cross_section(q, radius).unwrap();
println!("x={x:.6}, Q_ext={q:.6}, area={area:.6} um^2");
```

```text
x=5.711987, Q_ext=3.926392, area=3.083781 um^2
```

```python
import pyrmathmie as mie

radius = 0.5  # micrometres
wavelength = 0.55  # micrometres
x = mie.size_parameter(radius, wavelength, 1.0)
m = 1.33 + 0j
q = mie.q_ext(x, m)
area = mie.cross_section(q, radius)
print(f"x={x:.6f}, Q_ext={q:.6f}, area={area:.6f} um^2")
```

```text
x=5.711987, Q_ext=3.926392, area=3.083781 um^2
```

The area is the particle's effective extinction area for that wavelength.

## Estimate scattering by a very small particle

A particle has dimensionless size parameter 0.01 and dimensionless relative refractive index 1.5 + 0.01i. The Rayleigh approximation gives dimensionless efficiencies without a work buffer.

```rust
use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_ext, rayleigh_q_sca};
let x = 0.01_f64;
let m = Complex::new(1.5, 0.01);
let scattering = rayleigh_q_sca(x, m).unwrap();
let absorption = rayleigh_q_abs(x, m).unwrap();
let extinction = rayleigh_q_ext(x, m).unwrap();
println!("Q_sca={scattering:.3e}, Q_abs={absorption:.8}, Q_ext={extinction:.8}");
```

```text
Q_sca=2.308e-9, Q_abs=0.00019931, Q_ext=0.00019931
```

Absorption is much larger than scattering for these inputs.

```python
import pyrmathmie as mie

x = 0.01
m = 1.5 + 0.01j
scattering = mie.rayleigh_q_sca(x, m)
absorption = mie.rayleigh_q_abs(x, m)
extinction = mie.rayleigh_q_ext(x, m)
scattering_text = f"{scattering:.3e}".replace("e-0", "e-")
print(f"Q_sca={scattering_text}, Q_abs={absorption:.8f}, Q_ext={extinction:.8f}")
```

```text
Q_sca=2.308e-9, Q_abs=0.00019931, Q_ext=0.00019931
```

This result helps identify which loss process dominates for a small particle.

## Check intensity at a right angle

A sphere has dimensionless size parameter 1.0 and relative index 1.5 + 0.01i. At a right angle, the cosine of the scattering angle is zero.

```rust
use ricemath_mie::{Complex, linear_polarization, phase_function, work_len};
let x = 1.0_f64;
let m = Complex::new(1.5, 0.01);
let mu = 0.0;
let mut work = vec![Complex::default(); work_len(x).unwrap()];
let intensity = phase_function(x, m, mu, &mut work).unwrap();
let polarization = linear_polarization(x, m, mu, &mut work).unwrap();
println!("phase={intensity:.6} sr^-1, linear polarization={polarization:.6}");
```

```text
phase=0.057390 sr^-1, linear polarization=0.992666
```

The near unity polarization means the scattered light is strongly polarized at this angle.

```python
import pyrmathmie as mie

x = 1.0
m = 1.5 + 0.01j
mu = 0.0
intensity = mie.phase_function(x, m, mu)
polarization = mie.linear_polarization(x, m, mu)
print(f"phase={intensity:.6f} sr^-1, linear polarization={polarization:.6f}")
```

```text
phase=0.057390 sr^-1, linear polarization=0.992666
```

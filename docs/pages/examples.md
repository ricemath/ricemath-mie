# Worked examples

These examples use light wavelength and sphere radius to calculate quantities that help size sensors and compare particles.

## Find the size parameter of a sphere in water

A bead has a radius of 0.5 micrometres. The vacuum wavelength is 0.5 micrometres, and water has refractive index 1.33. The size parameter has no unit.

```rust
use ricemath_mie::physical::size_parameter;

let x = size_parameter(0.5_f64, 0.5, 1.33).unwrap();
println!("x = {x:.6}");
```

```text
x = 8.356636
```

```python
from pyrmathmie import size_parameter

x = size_parameter(0.5, 0.5, 1.33)
print(f"x = {x:.6f}")
```

```text
x = 8.356636
```

This value gives the relative particle size that a Mie calculation needs.

## Estimate scattering and absorption by a small bead

A bead has size parameter 0.1 and relative refractive index 1.5 + 0.1i. The Rayleigh approximation gives dimensionless efficiencies.

```rust
use ricemath_mie::{Complex, rayleigh_q_abs, rayleigh_q_sca};

let m = Complex::new(1.5_f64, 0.1);
let q_sca = rayleigh_q_sca(0.1, m).unwrap();
let q_abs = rayleigh_q_abs(0.1, m).unwrap();
println!("Q_sca = {q_sca:.8e}");
println!("Q_abs = {q_abs:.8e}");
```

```text
Q_sca = 2.40223752e-05
Q_abs = 1.99251699e-02
```

```python
from pyrmathmie import rayleigh_q_abs, rayleigh_q_sca

q_sca = rayleigh_q_sca(0.1, 1.5 + 0.1j)
q_abs = rayleigh_q_abs(0.1, 1.5 + 0.1j)
print(f"Q_sca = {q_sca:.8e}".replace("e-0", "e-").replace("e+0", "e+"))
print(f"Q_abs = {q_abs:.8e}".replace("e-0", "e-").replace("e+0", "e+"))
```

```text
Q_sca = 2.40223752e-05
Q_abs = 1.99251699e-02
```

The bead absorbs more light than it scatters at this size and index.

## Convert an efficiency to an area

A particle has radius 0.25 micrometres and efficiency 2. Cross section is the effective area for removing light from the beam.

```rust
use ricemath_mie::physical::cross_section;

let area = cross_section(2.0_f64, 0.25e-6).unwrap();
println!("area = {area:.8e} m^2");
```

```text
area = 3.92699082e-13 m^2
```

```python
from pyrmathmie import cross_section

area = cross_section(2.0, 0.25e-6)
print(f"area = {area:.8e} m^2")
```

```text
area = 3.92699082e-13 m^2
```

This area lets a sensor model estimate how much incident light the particle removes.

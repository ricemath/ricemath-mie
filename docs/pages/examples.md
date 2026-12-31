# Worked examples

These examples show calculations for sphere size, total light loss, and light traveling in one direction.


## Find a droplet's size parameter

A droplet has a radius of 0.5 micrometres in a medium with index 1.0. The vacuum wavelength is 0.55 micrometres.

```rust
use ricemath_mie::size_parameter;

fn main() {
    let x = size_parameter(0.5_f64, 0.55, 1.0).unwrap();
    println!("x = {x:.6}");
}
```

```text
x = 5.711987
```

```python
import pyrmathmie as mie

x = mie.size_parameter(0.5, 0.55, 1.0)
print(f"x = {x:.6f}")
```

```text
x = 5.711987
```

The size parameter lets you compare the sphere radius with the wavelength in its medium.

## Estimate a droplet's extinction area

A droplet has a radius of 0.5 micrometres. Its relative refractive index is 1.33, and the vacuum wavelength is 0.55 micrometres.

```rust
use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};

fn main() {
    let radius = 0.5_f64;
    let x = size_parameter(radius, 0.55, 1.0).unwrap();
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let q = q_ext(x, Complex::new(1.33, 0.0), &mut work).unwrap();
    let area = cross_section(q, radius).unwrap();
    println!("q_ext = {q:.6}");
    println!("cross_section = {area:.6} um^2");
}
```

```text
q_ext = 3.926392
cross_section = 3.083781 um^2
```

```python
import pyrmathmie as mie

radius = 0.5
x = mie.size_parameter(radius, 0.55, 1.0)
q = mie.q_ext(x, 1.33 + 0j)
area = mie.cross_section(q, radius)
print(f"q_ext = {q:.6f}")
print(f"cross_section = {area:.6f} um^2")
```

```text
q_ext = 3.926392
cross_section = 3.083781 um^2
```

The cross section is the effective area that describes how much incident light the droplet removes.

## Measure scattering straight ahead

For the same droplet, the forward direction has angle zero, so its cosine is 1. The amplitude is complex and has no length unit.

```rust
use ricemath_mie::{Complex, amplitude_s1, size_parameter, work_len};

fn main() {
    let x = size_parameter(0.5_f64, 0.55, 1.0).unwrap();
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let s = amplitude_s1(x, Complex::new(1.33, 0.0), 1.0, &mut work).unwrap();
    println!("S1 = {:.6} + {:.6}i", s.re, s.im);
}
```

```text
S1 = 32.026394 + -7.145820i
```

```python
import pyrmathmie as mie

x = mie.size_parameter(0.5, 0.55, 1.0)
s = mie.amplitude_s1(x, 1.33 + 0j, 1.0)
print(f"S1 = {s.real:.6f} + {s.imag:.6f}i")
```

```text
S1 = 32.026394 + -7.145820i
```

The forward amplitude describes the wave scattered along the incoming beam.

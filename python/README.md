# pyrmathmie

Mie scattering by a homogeneous sphere for Python: efficiencies, scattering amplitudes,
Mueller matrix elements and Rayleigh limits. The package binds the `ricemath-mie` C library
with ctypes; the platform wheel holds that library, so no compiler is needed.

```sh
pip install pyrmathmie
```

```python
import pyrmathmie
```

Licence: MIT OR Apache-2.0. Repository: https://github.com/ricemath/ricemath-mie-rust

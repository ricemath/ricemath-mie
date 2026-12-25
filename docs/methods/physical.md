# Methods: physical

Symbols: `r` radius; `lambda` vacuum wavelength; `n_med` real index of the medium; `x` size parameter (no
unit); `m_p` complex index of the particle; `m` relative index; `Q` efficiency (no unit); `C` cross section;
`rho` density. `r` and `lambda` share one length unit; the caller keeps the units consistent. The functions
check their inputs with `check_positive` or `check_non_negative` (finite, and greater than 0 or at least 0);
the error is `InvalidInput` with the name of the input (`radius`, `wavelength`, `n_medium`, `q`, `c`, `x`, `density`), and `NoValue` when the result is not finite.

## `size_parameter`

What: the size parameter of a sphere in a medium.

Definition: `x = 2 pi r n_med / lambda`, the sphere circumference over the wavelength in the medium.

Steps: check `r`, `lambda`, `n_med` greater than 0; evaluate; check that the result is finite.

Source: definition.

## `relative_index`

What: the index of the particle relative to the medium.

Definition: `m = m_p / n_med`, so `m_re = m_p_re / n_med`, `m_im = m_p_im / n_med`.

Steps: check `m_p` with the limits of `m` in `coefficients.md` (name `m`) and `n_med` greater than 0; divide both parts; check finite.

Source: definition.

## `cross_section`

What: the cross section from an efficiency.

Definition: `C = Q pi r^2`, unit: length squared of `r`.

Steps: check `Q` at least 0 and `r` greater than 0; evaluate.

Source: definition.

## `radius_from_size_parameter`

What: the radius for a given size parameter.

Derivation: start with `x = 2 pi r n_med / lambda` (section `size_parameter`) and solve for `r`:
`r = x lambda / (2 pi n_med)`.

Steps: check `x`, `lambda`, `n_med` greater than 0; evaluate.

Source: derived here from the definition of `x`.

## `wavelength_from_size_parameter`

What: the vacuum wavelength for a given size parameter and radius.

Derivation: solve `x = 2 pi r n_med / lambda` for `lambda`: `lambda = 2 pi r n_med / x`.

Steps: check `x`, `r`, `n_med` greater than 0; evaluate.

Source: derived here from the definition of `x`.

## `efficiency_from_cross_section`

What: the efficiency from a cross section.

Derivation: solve `C = Q pi r^2` for `Q`: `Q = C / (pi r^2)`.

Steps: check `C` at least 0 and `r` greater than 0; evaluate.

Source: derived here from the definition of `C`.

## `mass_extinction_coefficient`

What: the extinction cross section per unit mass of the sphere.

Derivation: `C_ext = Q_ext pi r^2` (section `cross_section`). The mass of a sphere of density `rho` is
`M = (4/3) pi r^3 rho`. Then `k = C_ext / M = Q_ext pi r^2 / ((4/3) pi r^3 rho) = 3 Q_ext / (4 rho r)`, the form
the code evaluates. Unit: length squared per mass, as the units of `r` and `rho` give.

Steps: check `Q_ext` at least 0, `r` and `rho` greater than 0; evaluate; check finite.

Source: derived here from the two definitions.

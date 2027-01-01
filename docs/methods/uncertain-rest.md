# Numerical uncertainty forms of the Mie series

These wrappers treat each plain function as a map `f` from real inputs to real output
components. They do not establish new provenance for its Mie formula: see the plain
function's method and source register. Their additional operation is derived below.

For independent zero-mean perturbations `delta_i`, Taylor expansion gives
`f(x + delta) = f(x) + sum_i partial_i(f) delta_i + O(||delta||^2)`.
The variance of the linear term is `sum_i partial_i(f)^2 u_i^2`, since independence
makes each cross term zero. Each output standard deviation is therefore the Euclidean
norm of `partial_i(f) u_i`. Repeated `libm::hypot` avoids squaring large contributions.
Exact inputs skip differentiation. No covariance between complex components is returned.

Slopes are numerical. Symmetric differences have expansions
`D(h) = f'(x) + h^2 f_third(x)/6 + O(h^4)`.
Thus `(4 D(h/2) - D(h))/3` cancels the leading truncation term.
Second-order left and right estimates, two widths, and a rounding allowance must agree.
The initial width is `1e-3 max(|x_i|, u_i)`, quartered up to eight times.
At a domain edge, three inward samples give a one-sided extrapolation.
These consistency checks are not rigorous error bounds or proofs of differentiability.
Detected corners, jumps, infinite slopes and nonfinite deviations are rejected.

The forms take `f64` measured inputs. The value is saved from the plain call before any
slope evaluations, preserving its bits. Caller work is borrowed through `RefCell` for
sequential samples; there is no allocation. Provision it for perturbed sizes too.
A failed perturbed call can make the slope unavailable. A failed call two standard
deviations away produces a near-limit warning naming the input.

Validation: `tests/uncertain_rest.rs` compares each form with fixed-seed shuffled strata
of independent two-point inputs. All sign combinations give the exact input covariance;
nonlinear deviations converge to first-order variance as uncertainties shrink. Relative
differences must be at most `1e-6`. Tests also require nominal bit equality and exact-input
zero deviations. Helper tests check analytic slopes, domain edges and nonsmooth inputs.

## `forward_amplitude_u`

Apply the derivation above to `forward_amplitude`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `back_amplitude_u`

Apply the derivation above to `back_amplitude`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_ext_optical_theorem_u`

Apply the derivation above to `q_ext_optical_theorem`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `amplitude_s1_u`

Apply the derivation above to `amplitude_s1`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `amplitude_s2_u`

Apply the derivation above to `amplitude_s2`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `asymmetry_u`

Apply the derivation above to `asymmetry`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_pr_u`

Apply the derivation above to `q_pr`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_back_u`

Apply the derivation above to `q_back`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `lidar_ratio_u`

Apply the derivation above to `lidar_ratio`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_ext_u`

Apply the derivation above to `q_ext`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_sca_u`

Apply the derivation above to `q_sca`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `q_abs_u`

Apply the derivation above to `q_abs`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `single_scattering_albedo_u`

Apply the derivation above to `single_scattering_albedo`, measuring `x`, `m_re`, `m_im`. The plain function supplies its existing range and errors.

## `mueller_s11_u`

Apply the derivation above to `mueller_s11`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `mueller_s12_u`

Apply the derivation above to `mueller_s12`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `mueller_s33_u`

Apply the derivation above to `mueller_s33`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `mueller_s34_u`

Apply the derivation above to `mueller_s34`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `phase_function_u`

Apply the derivation above to `phase_function`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.

## `linear_polarization_u`

Apply the derivation above to `linear_polarization`, measuring `x`, `m_re`, `m_im`, and `mu`. The plain function supplies its existing range and errors.


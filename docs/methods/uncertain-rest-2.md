# Uncertainty of area-weighted efficiency means

Write `a_i = (w_i / max(w)) x_i^2`, `D = sum_i a_i`, and
`F = sum_i a_i Q(x_i, m) / D`. All inputs are independent; both index
components are shared by all nodes. A first-order Taylor expansion gives
`s_F^2 = sum_j (partial_j F s_j)^2` because cross covariances vanish.

For a node, hold the nominal mean and the weight scale fixed and differentiate
`a_i (Q(x_i, m) - F) / D` with respect to `x_i`. This gives
`partial_x_i F = a_i partial_x_i Q / D + 2 a_i (Q_i - F) / (x_i D)`.
The existing checked numerical slope helper evaluates the equivalent local
expression. It checks both sides and two step widths; see
[the numerical slope derivation](uncertain-rest.md).

The weight derivative is analytic:
`partial_w_i F = (x_i^2 / max(w)) (Q_i - F) / D`.
Holding the scale fixed is valid because the derivative of a common scale
cancels between numerator and denominator. At a zero weight the right-hand
weight derivative is used and nonzero weight uncertainty produces a near-limit warning.
For each shared index component differentiate the whole mean, so responses at
different nodes combine before squaring. Combine independent contributions
with `libm::hypot` to avoid intermediate squares.

Caller scratch stores the plain nodes and weights. The saved value comes from
the existing plain function before slope evaluations, preserving its bits.
The functions allocate no storage. Scratch needs twice the node count; complex
workspace must also fit perturbed nodes. A failed perturbed evaluation may make
a slope unavailable. Zero deviations are not differentiated. Input correlations,
quadrature error and higher-order curvature are outside this first-order model.

Validation: `tests/uncertain_mean.rs` checks bit equality, exact inputs, analytic
weight derivatives (relative tolerance `1e-6`), singleton agreement with scalar
forms, shared index propagation, input errors and zero-weight warnings. A fixed
seed generates 4000 independent samples for each form; observed deviations must
agree within five percent. No new external formula source was read.

## `mean_q_ext_u`

Apply the derivation above with `Q = q_ext` and the
plain [`mean_q_ext`](efficiency.md#mean_q_ext) domain and errors.

## `mean_q_sca_u`

Apply the derivation above with `Q = q_sca` and the
plain [`mean_q_sca`](efficiency.md#mean_q_sca) domain and errors.

## `mean_q_abs_u`

Apply the derivation above with `Q = q_abs` and the
plain [`mean_q_abs`](efficiency.md#mean_q_abs) domain and errors.


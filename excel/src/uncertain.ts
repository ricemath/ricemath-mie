import { call, engine, cellError } from "./engine.ts";
import { MieError, STATUS } from "../../wasm/js/mie.js";
import type { MeasuredInput } from "../../wasm/js/mie.js";

// Each _U function takes the inputs of the plain function, then one standard deviation for each input.
// It returns rows [value, std_dev, note]; an empty standard deviation counts as 0.
interface Outcome {
  value: number;
  stdDev: number;
}
interface Measured extends Outcome {
  warnings: string[];
  unavailable: Record<string, string | null>;
}
interface MeasuredPair {
  re: Outcome;
  im: Outcome;
  warnings: string[];
  unavailable: Record<string, string | null>;
}
function sd(u: unknown): number {
  return typeof u === "number" ? u : 0;
}
function measure(value: number, u: number): MeasuredInput {
  return { value, stdDev: sd(u) };
}
function measureIndex(m: number[][], u: number[][]): { re: MeasuredInput; im: MeasuredInput } {
  const row = m[0];
  if (m.length !== 1 || row?.length !== 2) {
    throw new MieError(STATUS.INVALID_INPUT, "invalid_input", "m", "expected one row: re, im");
  }
  const spread = u[0];
  return {
    re: measure(row[0] ?? 0, sd(spread?.[0])),
    im: measure(row[1] ?? 0, sd(spread?.[1])),
  };
}
function row(
  r: Outcome,
  name: string,
  warnings: string[],
  unavailable: Record<string, string | null>,
): unknown[] {
  if (name in unavailable || !Number.isFinite(r.value) || !Number.isFinite(r.stdDev)) {
    const reason = unavailable[name] ?? "unavailable: the output has no value across a jump";
    return [cellError("#N/A", reason), cellError("#N/A", reason), reason];
  }
  return [r.value, r.stdDev, warnings.join("; ")];
}
function single(r: Measured): number[][] {
  return [row(r, "value", r.warnings, r.unavailable)] as unknown as number[][];
}
function pair(r: MeasuredPair): number[][] {
  return [
    row(r.re, "re", r.warnings, r.unavailable),
    row(r.im, "im", r.warnings, r.unavailable),
  ] as unknown as number[][];
}
/**
 * Anomalous diffraction extinction efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction ANOMALOUS_DIFFRACTION_Q_EXT_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function anomalous_diffraction_q_ext_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.anomalousDiffractionQExt(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Anomalous diffraction absorption efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction ANOMALOUS_DIFFRACTION_Q_ABS_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function anomalous_diffraction_q_abs_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.anomalousDiffractionQAbs(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Henyey-Greenstein phase function, with standard deviations: rows [value, std_dev, note].
 * @param g Dimensionless asymmetry parameter.
 * @param mu Cosine of the scattering angle.
 * @param u_g Standard deviation of g, in the unit of g; empty counts as 0.
 * @param u_mu Standard deviation of mu, in the unit of mu; empty counts as 0.
 * @customfunction HENYEY_GREENSTEIN_PHASE_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function henyey_greenstein_phase_u(
  g: number,
  mu: number,
  u_g: number,
  u_mu: number,
): number[][] {
  return call(() => {
    const r = engine().f64.henyeyGreensteinPhase(measure(g, u_g), measure(mu, u_mu));
    return single(r as Measured);
  });
}
/**
 * Henyey-Greenstein sampled cosine, with standard deviations: rows [value, std_dev, note].
 * @param g Dimensionless asymmetry parameter.
 * @param u Uniform deviate in [0, 1].
 * @param u_g Standard deviation of g, in the unit of g; empty counts as 0.
 * @param u_u Standard deviation of u, in the unit of u; empty counts as 0.
 * @customfunction HENYEY_GREENSTEIN_SAMPLE_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function henyey_greenstein_sample_u(
  g: number,
  u: number,
  u_g: number,
  u_u: number,
): number[][] {
  return call(() => {
    const r = engine().f64.henyeyGreensteinSample(measure(g, u_g), measure(u, u_u));
    return single(r as Measured);
  });
}
/**
 * Rayleigh phase function, with standard deviations: rows [value, std_dev, note].
 * @param mu Cosine of the scattering angle.
 * @param u_mu Standard deviation of mu, in the unit of mu; empty counts as 0.
 * @customfunction RAYLEIGH_PHASE_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_phase_u(mu: number, u_mu: number): number[][] {
  return call(() => {
    const r = engine().f64.rayleighPhase(measure(mu, u_mu));
    return single(r as Measured);
  });
}
/**
 * Rayleigh sampled cosine, with standard deviations: rows [value, std_dev, note].
 * @param u Uniform deviate in [0, 1].
 * @param u_u Standard deviation of u, in the unit of u; empty counts as 0.
 * @customfunction RAYLEIGH_PHASE_SAMPLE_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_phase_sample_u(u: number, u_u: number): number[][] {
  return call(() => {
    const r = engine().f64.rayleighPhaseSample(measure(u, u_u));
    return single(r as Measured);
  });
}
/**
 * Size parameter, with standard deviations: rows [value, std_dev, note].
 * @param radius Radius in length units.
 * @param wavelength Vacuum wavelength in the length units of radius.
 * @param n_medium Dimensionless real index of the medium.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @param u_wavelength Standard deviation of wavelength, in the unit of wavelength; empty counts as 0.
 * @param u_n_medium Standard deviation of n_medium, in the unit of n_medium; empty counts as 0.
 * @customfunction SIZE_PARAMETER_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function size_parameter_u(
  radius: number,
  wavelength: number,
  n_medium: number,
  u_radius: number,
  u_wavelength: number,
  u_n_medium: number,
): number[][] {
  return call(() => {
    const r = engine().f64.sizeParameter(
      measure(radius, u_radius),
      measure(wavelength, u_wavelength),
      measure(n_medium, u_n_medium),
    );
    return single(r as Measured);
  });
}
/**
 * Relative index, with standard deviations: rows [value, std_dev, note].
 * @param m Dimensionless index row [re, im].
 * @param n_medium Dimensionless real index of the medium.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @param u_n_medium Standard deviation of n_medium, in the unit of n_medium; empty counts as 0.
 * @customfunction RELATIVE_INDEX_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function relative_index_u(
  m: number[][],
  n_medium: number,
  u_m: number[][],
  u_n_medium: number,
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.relativeIndex({ re: m_m.re, im: m_m.im }, measure(n_medium, u_n_medium));
    return pair(r as MeasuredPair);
  });
}
/**
 * Cross section, with standard deviations: rows [value, std_dev, note].
 * @param q Dimensionless efficiency.
 * @param radius Radius in length units.
 * @param u_q Standard deviation of q, in the unit of q; empty counts as 0.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @customfunction CROSS_SECTION_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function cross_section_u(
  q: number,
  radius: number,
  u_q: number,
  u_radius: number,
): number[][] {
  return call(() => {
    const r = engine().f64.crossSection(measure(q, u_q), measure(radius, u_radius));
    return single(r as Measured);
  });
}
/**
 * Radius from a size parameter, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param wavelength Vacuum wavelength in length units.
 * @param n_medium Dimensionless real index of the medium.
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_wavelength Standard deviation of wavelength, in the unit of wavelength; empty counts as 0.
 * @param u_n_medium Standard deviation of n_medium, in the unit of n_medium; empty counts as 0.
 * @customfunction RADIUS_FROM_SIZE_PARAMETER_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function radius_from_size_parameter_u(
  x: number,
  wavelength: number,
  n_medium: number,
  u_x: number,
  u_wavelength: number,
  u_n_medium: number,
): number[][] {
  return call(() => {
    const r = engine().f64.radiusFromSizeParameter(
      measure(x, u_x),
      measure(wavelength, u_wavelength),
      measure(n_medium, u_n_medium),
    );
    return single(r as Measured);
  });
}
/**
 * Wavelength from a size parameter, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param radius Radius in length units.
 * @param n_medium Dimensionless real index of the medium.
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @param u_n_medium Standard deviation of n_medium, in the unit of n_medium; empty counts as 0.
 * @customfunction WAVELENGTH_FROM_SIZE_PARAMETER_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function wavelength_from_size_parameter_u(
  x: number,
  radius: number,
  n_medium: number,
  u_x: number,
  u_radius: number,
  u_n_medium: number,
): number[][] {
  return call(() => {
    const r = engine().f64.wavelengthFromSizeParameter(
      measure(x, u_x),
      measure(radius, u_radius),
      measure(n_medium, u_n_medium),
    );
    return single(r as Measured);
  });
}
/**
 * Efficiency from a cross section, with standard deviations: rows [value, std_dev, note].
 * @param c Cross section in squared length units.
 * @param radius Radius in length units.
 * @param u_c Standard deviation of c, in the unit of c; empty counts as 0.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @customfunction EFFICIENCY_FROM_CROSS_SECTION_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function efficiency_from_cross_section_u(
  c: number,
  radius: number,
  u_c: number,
  u_radius: number,
): number[][] {
  return call(() => {
    const r = engine().f64.efficiencyFromCrossSection(measure(c, u_c), measure(radius, u_radius));
    return single(r as Measured);
  });
}
/**
 * Mass extinction coefficient, with standard deviations: rows [value, std_dev, note].
 * @param q_ext Dimensionless extinction efficiency.
 * @param radius Radius in length units.
 * @param density Particle density.
 * @param u_q_ext Standard deviation of q_ext, in the unit of q_ext; empty counts as 0.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @param u_density Standard deviation of density, in the unit of density; empty counts as 0.
 * @customfunction MASS_EXTINCTION_COEFFICIENT_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function mass_extinction_coefficient_u(
  q_ext: number,
  radius: number,
  density: number,
  u_q_ext: number,
  u_radius: number,
  u_density: number,
): number[][] {
  return call(() => {
    const r = engine().f64.massExtinctionCoefficient(
      measure(q_ext, u_q_ext),
      measure(radius, u_radius),
      measure(density, u_density),
    );
    return single(r as Measured);
  });
}
/**
 * Rayleigh scattering efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_SCA_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_sca_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQSca(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Rayleigh absorption efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_ABS_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_abs_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQAbs(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Rayleigh extinction efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_EXT_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_ext_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQExt(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Rayleigh backscatter efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_BACK_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_back_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQBack(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}
/**
 * Rayleigh extinction efficiency with the second order term, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m Dimensionless index row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_EXT_SECOND_ORDER_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_ext_second_order_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQExtSecondOrder(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r as Measured);
  });
}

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
    return single(rv, note].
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
    return single(r);
  });
}
/-Greenstein on, with staions: rows [ev, note].
 imensionlessarameter.
 *osine of theangle.
 * @pndard deviation of g, in the unit of g; empty counts as 0.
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
    return single(r);
  });
}
/**
 * Henyeysampled cosine, with staions: rows [value, std_d* @param g Dimensionlessarameter.
 * @param u Une in [0, 1].
 * @param udeviation of g, in the upty counts as 0.
 * @parard deviation of u, in t; empty counts as 0.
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
    return single(r);
  });
}
/**
 * Rayleigh phase funstandard deviations: rows [value, st.
 * @param mu Cosine of the scatter* @param u_mu Standard deviation of nit of mu; empty counts as 0.
 * @cu RAYLEIGH_PHASE_U
 * @returns Rows [ev, note]; the note is empty or a nening.
 */
export function rayleigh_pumber, u_mu: number): number[][] {
 (() => {
    const r = engine().f64.rayleighPhase(measure(mu, u_mu));
    return single(r);
  });
}
/**
 * Rayleigh sampled cosine, with iations: rows [value, std_dev, note].
 * @param viate in [0, 1].
 * @param u_u Standard deviatiohe unit of u; empty counts as 0.
 * @customfunct_PHASE_SAMPLE_U
 * @returns Rows [value, std_dev note is empty or a near_limit warning.
 */
exporayleigh_phase_sample_u(u: number, u_u: number):{
  return call(() => {
    const r = engine().fhaseSample(measure(u, u_u));
    return single(r**
 * Size parameter, with standard deviations:  std_dev, note].
 * @param radius Radius in length units.
 *length Vacuum wavelength in the length units of radius.
 * @um Dimensionless real index of the medium.
 * @param u_radiueviation of radius, in the unit of radius; empty counts as 0u_wavelength Standard deviation of wavelength, in the unit o; empty counts as 0.
 * @param u_n_medium Standard deviation, in the unit of n_medium; empty counts as 0.
 * @customfuncRAMETER_U
 * @returns Rows [value, std_dev, note]; the note a near_limit warning.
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
    return single(r);
  });
}
/**
 * Relative index, with standard deviations: rows [value,te].
 * @param m Dimensionless index row [re, im].
 * @param n_medium Direal index of the medium.
 * @param u_m Standard deviation of m, row [ree unit of m; empty counts as 0.
 * @param u_n_medium Standard deviation  in the unit of n_medium; empty counts as 0.
 * @customfunction RELATIVE@returns Rows [value, std_dev, note]; the note is empty or a near_limit 
export function relative_index_u(
  m: number[][],
  n_medium: number,
r[][],
  u_n_medium: number,
): number[][] {
  return call(() => {
    ceasureIndex(m, u_m);
    const r = engine().f64.relativeIndex({ re: m_m.im }, measure(n_medium, u_n_medium));
    return pair(r);
  });
}
/**
 * Cross section, with standard deviations: rows [value, std_dev, notDimensionless efficiency.
 * @param radius Radius in length units.
 * @param u_q Staof q, in the unit of q; empty counts as 0.
 * @param u_radius Standard deviation of nit of radius; empty counts as 0.
 * @customfunction CROSS_SECTION_U
 * @returns Rowv, note]; the note is empty or a near_limit warning.
 */
export function cross_sectir,
  radius: number,
  u_q: number,
  u_radius: number,
): number[][] {
  return calnst r = engine().f64.crossSection(measure(q, u_q), measure(radius, u_radius));
    r
  });
}
/**
 * Radius from a size parameter, with standard deviations: rows [value, Dimensionless size parameter.
 * @param wavelength Vacuum wavelength in length unitionless real index of the medium.
 * @param u_x Standard deviation of x, in the unit of x; empty c * @param u_wavelength Standard deviation of wavelength, in the unit of wavelength; empty counts as  u_n_medium Standard deviation of n_medium, in the unit of n_medium; empty counts as 0.
 * @customfuS_FROM_SIZE_PARAMETER_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit wexport function radius_from_size_parameter_u(
  x: number,
  wavelength: number,
  n_medium: number,er,
  u_wavelength: number,
  u_n_medium: number,
): number[][] {
  return call(() => {
    const r 64.radiusFromSizeParameter(
      measure(x, u_x),
      measure(wavelength, u_wavelength),
      meum, u_n_medium),
    );
    return single(r);
  });
}
/**
 * Wavelength from a size parameter, with standard deviations: rows [value, std_dev, note].
 * @psionless size parameter.
 * @param radius Radius in length units.
 * @param n_medium Dimensionless real index of
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_radius Standard deviati, in the unit of radius; empty counts as 0.
 * @param u_n_medium Standard deviation of n_medium, in the unit of pty counts as 0.
 * @customfunction WAVELENGTH_FROM_SIZE_PARAMETER_U
 * @returns Rows [value, std_dev, note]; thpty or a near_limit warning.
 */
export function wavelength_from_size_parameter_u(
  x: number,
  radius: number: number,
  u_x: number,
  u_radius: number,
  u_n_medium: number,
): number[][] {
  return call(() => {
    cone().f64.wavelengthFromSizeParameter(
      measure(x, u_x),
      measure(radius, u_radius),
      measure(n_medium),
    );
    return single(r);
  });
}
/**
 * Efficiency from a cross section, with standard deviations: rowd_dev, note].
 * @param c Cross quared length units.
 * @param radius Radius in length units.
 * @param u_c Standard deviation of c, in the unit of c; empty.
 * @param u_radius Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @customfunction EFFICIENCY_FCTION_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function efficiency_fction_u(
  c: number,
  radius: number,
  u_c: number,
  u_radius: number,
): number[][] {
  return call(() => {
    const rf64.efficiencyFromCrossSection(measure(c, u_c), measure(radius, u_radius));
    return single(r);
  });
}
/**
 * Mass extincient, with standard deviations: rows [value, std_dev, note].
 * @param q_ext Dimensionless extiiency.
 * @param radius Radiuunits.
 * @param density Particle density.
 * @param u_q_ext Standard deviation of q_ext, in thext; empty counts as 0.
 * @ps Standard deviation of radius, in the unit of radius; empty counts as 0.
 * @param u_density Sation of density, in the unit empty counts as 0.
 * @customfunction MASS_EXTINCTION_COEFFICIENT_U
 * @returns Rows [value, s]; the note is empty or a near_limit warning.
 */
export function mass_extinction_coefficient_u(
  q_ext: number,
  radius: number,
  der,
  u_q_ext: number,
  u_radius: number,
  u_density: number,
): number[][] {
  return call(() => {
    const r = engine().f64.massExticient(
      measure(q_ext, u_q_ext),
      measure(radius, u_radius),
      measure(density, u_density),
    );
    return single(r);
 * Rayleigh scattering efficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 imenex row [re, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, , in m; empty counts as 0.
 * @customfunction RAYLEIGH_Q_SCA_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limi*/
export function rayleigh_q_sca_u(
  x: number,
  m: number[][],
  u_x: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    constreIndex(m, u_m);
    const r = engine().f64.rayleighQSca(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return single(r);
  });
}
/**
 * Rayleighefficiency, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size parameter.
 * @param m D index row [re, im].
 * @pndard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the uniy counts as 0.
 * @customfEIGH_Q_ABS_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayle
  x: number,
  m: number[number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engineighQAbs(measure(x, u_x), , im: m_m.im });
    return single(r);
  });
}
/**
 * Rayleigh extinction efficiency, with standard deviations: rows [valunote].
 * @param x Dimensionless size parameter.
 * @param m Dimensionlessre, im].
 * @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
  Standard deviation of m, row [re, im], in the unit of m; empty counts as mfunction RAYLEIGH_Q_EXT_U
 * @returns Rows [value, std_dev, note]; the note is empty mit warning.
 */
export function rayleigh_q_ext_u(
  x: number,
  m: numbe: number,
  u_m: number[][],
): number[][] {
  return call(() => {
    const m_m = mea u_m);
    const r = engine().f64.rayleighQExt(measure(x, u_x), { re: m_m.im });
    return single(r);
  });
}
/**
 * Rayleigh backscatter efficiency, with stanons: rows [value, std_dev, note].
 * @param x Dimensionless size parameterm Dimensionless index row  @param u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; eas 0.
 * @customfunction RCK_U
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_back_u(
  x: number,
  m:   u_x: number,
  u_m: numbumber[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQBack(measure(x, u_x), { re: m_m.re, im
    return single(r);
  }Rayleigh extinction efficiency with the second order term, with standard deviations: rows [value, std_dev, note].
 * @param x Dimensionless size p @param m Dimensionlw [re,ram u_x Standard deviation of x, in the unit of x; empty counts as 0.
 * @param u_m Standard deviation of m, row [re, im], in the unit of m; empty counts as 0.
 * @customfunctionEXT_SE
 * @returns Rows [value, std_dev, note]; the note is empty or a near_limit warning.
 */
export function rayleigh_q_ext_second_order_u(
  x: number,
  m: number[][],
  u_x: numbember[]r[][] {
  return call(() => {
    const m_m = measureIndex(m, u_m);
    const r = engine().f64.rayleighQExtSecondOrder(measure(x, u_x), { re: m_m.re, im: m_m.im });
    return si);
}

import { MieError, STATUS } from "../../wasm/js/mie.js";
import type { Complex } from "../../wasm/js/mie.js";
import { call, engine } from "./engine.ts";

function index(m: number[][]): Complex {
  if (m.length !== 1 || m[0]?.length !== 2) {
    throw new MieError(STATUS.INVALID_INPUT, "invalid_input", "m", "expected one row: re, im");
  }
  const [re, im] = m[0];
  if (re === undefined || im === undefined) {
    throw new MieError(STATUS.INVALID_INPUT, "invalid_input", "m", "missing re or im");
  }
  return { re, im };
}
function rows(a: Complex[], b: Complex[]): number[][] {
  return a.map((z, i): number[] => {
    const other = b[i];
    if (!other) throw new Error("Missing paired coefficient");
    return [z.re, z.im, other.re, other.im];
  });
}
/**
 * Number of Mie series terms.
 * @customfunction TERMS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @returns Dimensionless integer term count.
 */
export function terms(x: number): number {
  return call(() => engine().f64.terms(x));
}
/**
 * Number of complex values required for series workspace.
 * @customfunction WORK_LEN
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @returns Dimensionless integer work length, twice the term count.
 */
export function work_len(x: number): number {
  return call(() => engine().f64.workLen(x));
}
/**
 * External Mie coefficients in increasing order from n = 1.
 * @customfunction COEFFICIENTS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless rows [a.re, a.im, b.re, b.im].
 */
export function coefficients(x: number, m: number[][]): number[][] {
  return call(() => {
    const { a, b } = engine().f64.coefficients(x, index(m));
    return rows(a, b);
  });
}
/**
 * Internal field coefficients in increasing order from n = 1.
 * @customfunction INTERNAL_COEFFICIENTS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless rows [c.re, c.im, d.re, d.im].
 */
export function internal_coefficients(x: number, m: number[][]): number[][] {
  return call(() => {
    const { c, d } = engine().f64.internalCoefficients(x, index(m));
    return rows(c, d);
  });
}
/**
 * Forward scattering amplitude.
 * @customfunction FORWARD_AMPLITUDE
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless row [re, im].
 */
export function forward_amplitude(x: number, m: number[][]): number[][] {
  return call(() => {
    const z = engine().f64.forwardAmplitude(x, index(m));
    return [[z.re, z.im]];
  });
}
/**
 * Backward scattering amplitude.
 * @customfunction BACK_AMPLITUDE
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless row [re, im].
 */
export function back_amplitude(x: number, m: number[][]): number[][] {
  return call(() => {
    const z = engine().f64.backAmplitude(x, index(m));
    return [[z.re, z.im]];
  });
}
/**
 * Extinction efficiency from the optical theorem.
 * @customfunction Q_EXT_OPTICAL_THEOREM
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_ext_optical_theorem(x: number, m: number[][]): number {
  return call(() => engine().f64.qExtOpticalTheorem(x, index(m)));
}
/**
 * Perpendicular scattering amplitude.
 * @customfunction AMPLITUDE_S1
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless row [re, im].
 */
export function amplitude_s1(x: number, m: number[][], mu: number): number[][] {
  return call(() => {
    const z = engine().f64.amplitudeS1(x, index(m), mu);
    return [[z.re, z.im]];
  });
}
/**
 * Parallel scattering amplitude.
 * @customfunction AMPLITUDE_S2
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless row [re, im].
 */
export function amplitude_s2(x: number, m: number[][], mu: number): number[][] {
  return call(() => {
    const z = engine().f64.amplitudeS2(x, index(m), mu);
    return [[z.re, z.im]];
  });
}
/**
 * Mean scattering cosine.
 * @customfunction ASYMMETRY
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function asymmetry(x: number, m: number[][]): number {
  return call(() => engine().f64.asymmetry(x, index(m)));
}
/**
 * Radiation pressure efficiency.
 * @customfunction Q_PR
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_pr(x: number, m: number[][]): number {
  return call(() => engine().f64.qPr(x, index(m)));
}
/**
 * Backscattering efficiency.
 * @customfunction Q_BACK
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_back(x: number, m: number[][]): number {
  return call(() => engine().f64.qBack(x, index(m)));
}
/**
 * Extinction divided by differential backscatter.
 * @customfunction LIDAR_RATIO
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Steradians.
 */
export function lidar_ratio(x: number, m: number[][]): number {
  return call(() => engine().f64.lidarRatio(x, index(m)));
}
/**
 * Extinction efficiency.
 * @customfunction Q_EXT
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_ext(x: number, m: number[][]): number {
  return call(() => engine().f64.qExt(x, index(m)));
}
/**
 * Scattering efficiency.
 * @customfunction Q_SCA
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_sca(x: number, m: number[][]): number {
  return call(() => engine().f64.qSca(x, index(m)));
}
/**
 * Absorption efficiency.
 * @customfunction Q_ABS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function q_abs(x: number, m: number[][]): number {
  return call(() => engine().f64.qAbs(x, index(m)));
}
/**
 * Single scattering albedo bounded to [0, 1].
 * @customfunction SINGLE_SCATTERING_ALBEDO
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function single_scattering_albedo(x: number, m: number[][]): number {
  return call(() => engine().f64.singleScatteringAlbedo(x, index(m)));
}
/**
 * Area weighted extinction efficiency.
 * @customfunction MEAN_Q_EXT
 * @param xs Dimensionless size nodes, nonempty, finite in [2^-20, 1e4].
 * @param weights Dimensionless number weights, finite nonnegative, same length as xs.
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function mean_q_ext(xs: number[][], weights: number[][], m: number[][]): number {
  return call(() => engine().f64.meanQExt(xs.flat(), weights.flat(), index(m)));
}
/**
 * Area weighted scattering efficiency.
 * @customfunction MEAN_Q_SCA
 * @param xs Dimensionless size nodes, nonempty, finite in [2^-20, 1e4].
 * @param weights Dimensionless number weights, finite nonnegative, same length as xs.
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function mean_q_sca(xs: number[][], weights: number[][], m: number[][]): number {
  return call(() => engine().f64.meanQSca(xs.flat(), weights.flat(), index(m)));
}
/**
 * Area weighted absorption efficiency.
 * @customfunction MEAN_Q_ABS
 * @param xs Dimensionless size nodes, nonempty, finite in [2^-20, 1e4].
 * @param weights Dimensionless number weights, finite nonnegative, same length as xs.
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function mean_q_abs(xs: number[][], weights: number[][], m: number[][]): number {
  return call(() => engine().f64.meanQAbs(xs.flat(), weights.flat(), index(m)));
}
/**
 * Extinction in the large soft sphere approximation.
 * @customfunction ANOMALOUS_DIFFRACTION_Q_EXT
 * @param x Dimensionless size parameter, finite greater than 0.
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function anomalous_diffraction_q_ext(x: number, m: number[][]): number {
  return call(() => engine().f64.anomalousDiffractionQExt(x, index(m)));
}
/**
 * Absorption in the large soft sphere approximation.
 * @customfunction ANOMALOUS_DIFFRACTION_Q_ABS
 * @param x Dimensionless size parameter, finite greater than 0.
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function anomalous_diffraction_q_abs(x: number, m: number[][]): number {
  return call(() => engine().f64.anomalousDiffractionQAbs(x, index(m)));
}
/**
 * Mueller intensity element S11.
 * @customfunction MUELLER_S11
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless value.
 */
export function mueller_s11(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.muellerS11(x, index(m), mu));
}
/**
 * Mueller intensity element S12.
 * @customfunction MUELLER_S12
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless value.
 */
export function mueller_s12(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.muellerS12(x, index(m), mu));
}
/**
 * Mueller element S33.
 * @customfunction MUELLER_S33
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless value.
 */
export function mueller_s33(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.muellerS33(x, index(m), mu));
}
/**
 * Mueller element S34.
 * @customfunction MUELLER_S34
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless value.
 */
export function mueller_s34(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.muellerS34(x, index(m), mu));
}
/**
 * Mie phase function.
 * @customfunction PHASE_FUNCTION
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Value per steradian.
 */
export function phase_function(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.phaseFunction(x, index(m), mu));
}
/**
 * Degree of linear polarization.
 * @customfunction LINEAR_POLARIZATION
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Dimensionless value.
 */
export function linear_polarization(x: number, m: number[][], mu: number): number {
  return call(() => engine().f64.linearPolarization(x, index(m), mu));
}
/**
 * Henyey-Greenstein phase function.
 * @customfunction HENYEY_GREENSTEIN_PHASE
 * @param g Dimensionless mean cosine, finite.
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Value per steradian.
 */
export function henyey_greenstein_phase(g: number, mu: number): number {
  return call(() => engine().f64.henyeyGreensteinPhase(g, mu));
}
/**
 * Scattering cosine drawn from the Henyey-Greenstein density.
 * @customfunction HENYEY_GREENSTEIN_SAMPLE
 * @param g Dimensionless mean cosine, finite.
 * @param u Dimensionless uniform variate, finite in [0, 1].
 * @returns Dimensionless cosine.
 */
export function henyey_greenstein_sample(g: number, u: number): number {
  return call(() => engine().f64.henyeyGreensteinSample(g, u));
}
/**
 * Rayleigh phase function.
 * @customfunction RAYLEIGH_PHASE
 * @param mu Dimensionless scattering cosine, finite in [-1, 1].
 * @returns Value per steradian.
 */
export function rayleigh_phase(mu: number): number {
  return call(() => engine().f64.rayleighPhase(mu));
}
/**
 * Scattering cosine drawn from the Rayleigh density.
 * @customfunction RAYLEIGH_PHASE_SAMPLE
 * @param u Dimensionless uniform variate, finite in [0, 1].
 * @returns Dimensionless cosine.
 */
export function rayleigh_phase_sample(u: number): number {
  return call(() => engine().f64.rayleighPhaseSample(u));
}
/**
 * Size parameter of a sphere.
 * @customfunction SIZE_PARAMETER
 * @param radius Radius in length units, finite greater than 0.
 * @param wavelength Vacuum wavelength in the same length units, finite greater than 0.
 * @param n_medium Dimensionless real index of the medium, finite greater than 0.
 * @returns Dimensionless value.
 */
export function size_parameter(radius: number, wavelength: number, n_medium: number): number {
  return call(() => engine().f64.sizeParameter(radius, wavelength, n_medium));
}
/**
 * Index of a particle relative to its medium.
 * @customfunction RELATIVE_INDEX
 * @param m_particle Dimensionless index row [re, im] of the particle.
 * @param n_medium Dimensionless real index of the medium, finite greater than 0.
 * @returns Dimensionless row [re, im].
 */
export function relative_index(m_particle: number[][], n_medium: number): number[][] {
  return call(() => {
    const z = engine().f64.relativeIndex(index(m_particle), n_medium);
    return [[z.re, z.im]];
  });
}
/**
 * Cross section from an efficiency.
 * @customfunction CROSS_SECTION
 * @param q Dimensionless efficiency, finite.
 * @param radius Radius in length units, finite greater than 0.
 * @returns Area in squared length units.
 */
export function cross_section(q: number, radius: number): number {
  return call(() => engine().f64.crossSection(q, radius));
}
/**
 * Radius from a size parameter.
 * @customfunction RADIUS_FROM_SIZE_PARAMETER
 * @param x Dimensionless size parameter, finite greater than 0.
 * @param wavelength Vacuum wavelength in length units, finite greater than 0.
 * @param n_medium Dimensionless real index of the medium, finite greater than 0.
 * @returns Radius in the length units of wavelength.
 */
export function radius_from_size_parameter(
  x: number,
  wavelength: number,
  n_medium: number,
): number {
  return call(() => engine().f64.radiusFromSizeParameter(x, wavelength, n_medium));
}
/**
 * Vacuum wavelength from a size parameter.
 * @customfunction WAVELENGTH_FROM_SIZE_PARAMETER
 * @param x Dimensionless size parameter, finite greater than 0.
 * @param radius Radius in length units, finite greater than 0.
 * @param n_medium Dimensionless real index of the medium, finite greater than 0.
 * @returns Wavelength in the length units of radius.
 */
export function wavelength_from_size_parameter(
  x: number,
  radius: number,
  n_medium: number,
): number {
  return call(() => engine().f64.wavelengthFromSizeParameter(x, radius, n_medium));
}
/**
 * Efficiency from a cross section.
 * @customfunction EFFICIENCY_FROM_CROSS_SECTION
 * @param c Cross section in squared length units, finite.
 * @param radius Radius in length units, finite greater than 0.
 * @returns Dimensionless efficiency.
 */
export function efficiency_from_cross_section(c: number, radius: number): number {
  return call(() => engine().f64.efficiencyFromCrossSection(c, radius));
}
/**
 * Extinction area per unit mass.
 * @customfunction MASS_EXTINCTION_COEFFICIENT
 * @param q_ext Dimensionless extinction efficiency, finite.
 * @param radius Radius in length units, finite greater than 0.
 * @param density Particle density in mass per cubic length unit, finite greater than 0.
 * @returns Area per mass in squared length units per mass unit.
 */
export function mass_extinction_coefficient(
  q_ext: number,
  radius: number,
  density: number,
): number {
  return call(() => engine().f64.massExtinctionCoefficient(q_ext, radius, density));
}
/**
 * Rayleigh scattering efficiency.
 * @customfunction RAYLEIGH_Q_SCA
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function rayleigh_q_sca(x: number, m: number[][]): number {
  return call(() => engine().f64.rayleighQSca(x, index(m)));
}
/**
 * Rayleigh absorption efficiency.
 * @customfunction RAYLEIGH_Q_ABS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function rayleigh_q_abs(x: number, m: number[][]): number {
  return call(() => engine().f64.rayleighQAbs(x, index(m)));
}
/**
 * Rayleigh extinction efficiency.
 * @customfunction RAYLEIGH_Q_EXT
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function rayleigh_q_ext(x: number, m: number[][]): number {
  return call(() => engine().f64.rayleighQExt(x, index(m)));
}
/**
 * Rayleigh backscatter efficiency.
 * @customfunction RAYLEIGH_Q_BACK
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function rayleigh_q_back(x: number, m: number[][]): number {
  return call(() => engine().f64.rayleighQBack(x, index(m)));
}
/**
 * Rayleigh extinction efficiency with the second order term.
 * @customfunction RAYLEIGH_Q_EXT_SECOND_ORDER
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless value.
 */
export function rayleigh_q_ext_second_order(x: number, m: number[][]): number {
  return call(() => engine().f64.rayleighQExtSecondOrder(x, index(m)));
}

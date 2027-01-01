import type { NumberForms } from "./number-forms.js";
export type { Ratio, RatioInput, RatioComplexInput } from "./number-forms.js";
export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export declare class MieError extends Error {
  name: string;
  code: number;
  status: number;
  kindName: string;
  position: number | null;
  field: string;
  reason: string;
  constructor(code: number, kindName: string, field?: string, reason?: string);
}
export interface Complex { readonly re: number; readonly im: number; }
export type ComplexInput = number | Complex;
export interface Coefficients { terms: number; a: Complex[]; b: Complex[]; }
export interface InternalCoefficients { terms: number; c: Complex[]; d: Complex[]; }
/** A measured input: the nominal value and its standard deviation. */
export interface MeasuredInput { readonly value: number; readonly stdDev: number; }
/** A complex index whose parts are numbers or measured inputs. */
export interface MeasuredComplex { readonly re: number | MeasuredInput; readonly im: number | MeasuredInput; }
/** One output with its gradient over all inputs, exact ones included (complex inputs: real part, then imaginary part). */
export interface UncertainOutput { value: number; stdDev: number; gradient: number[]; }
/** Result of a call with measured inputs. */
export interface UncertainResult extends UncertainOutput { warnings: string[]; unavailable: Record<string, string | null>; }
/** Result of relativeIndex with measured inputs. */
export interface RelativeIndexUncertain { re: UncertainOutput; im: UncertainOutput; warnings: string[]; unavailable: Record<string, string | null>; }
export interface Functions extends NumberForms {
  forwardAmplitude(x: number, m: ComplexInput): Complex;
  backAmplitude(x: number, m: ComplexInput): Complex;
  qExtOpticalTheorem(x: number, m: ComplexInput): number;
  lidarRatio(x: number, m: ComplexInput): number;
  singleScatteringAlbedo(x: number, m: ComplexInput): number;
  meanQExt(xs: number[], weights: number[], m: ComplexInput): number;
  meanQSca(xs: number[], weights: number[], m: ComplexInput): number;
  meanQAbs(xs: number[], weights: number[], m: ComplexInput): number;
  anomalousDiffractionQExt(x: number, m: ComplexInput): number;
  anomalousDiffractionQExt(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  anomalousDiffractionQAbs(x: number, m: ComplexInput): number;
  anomalousDiffractionQAbs(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  call(name: string, args: number[]): Float64Array;
  terms(x: number): number;
  workLen(x: number): number;
  sizeParameter(radius: number, wavelength: number, nMedium: number): number;
  sizeParameter(radius: number | MeasuredInput, wavelength: number | MeasuredInput, nMedium: number | MeasuredInput): UncertainResult;
  crossSection(q: number, radius: number): number;
  crossSection(q: number | MeasuredInput, radius: number | MeasuredInput): UncertainResult;
  relativeIndex(m: ComplexInput, nMedium: number): Complex;
  relativeIndex(m: ComplexInput | MeasuredComplex, nMedium: number | MeasuredInput): RelativeIndexUncertain;
  rayleighQSca(x: number, m: ComplexInput): number;
  rayleighQSca(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  rayleighQAbs(x: number, m: ComplexInput): number;
  rayleighQAbs(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  rayleighQExt(x: number, m: ComplexInput): number;
  rayleighQExt(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  qExt(x: number, m: ComplexInput): number;
  qSca(x: number, m: ComplexInput): number;
  qAbs(x: number, m: ComplexInput): number;
  asymmetry(x: number, m: ComplexInput): number;
  qPr(x: number, m: ComplexInput): number;
  qBack(x: number, m: ComplexInput): number;
  amplitudeS1(x: number, m: ComplexInput, mu: number): Complex;
  amplitudeS2(x: number, m: ComplexInput, mu: number): Complex;
  muellerS11(x: number, m: ComplexInput, mu: number): number;
  muellerS12(x: number, m: ComplexInput, mu: number): number;
  muellerS33(x: number, m: ComplexInput, mu: number): number;
  muellerS34(x: number, m: ComplexInput, mu: number): number;
  phaseFunction(x: number, m: ComplexInput, mu: number): number;
  linearPolarization(x: number, m: ComplexInput, mu: number): number;
  rayleighQBack(x: number, m: ComplexInput): number;
  rayleighQBack(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  rayleighQExtSecondOrder(x: number, m: ComplexInput): number;
  rayleighQExtSecondOrder(x: number | MeasuredInput, m: ComplexInput | MeasuredComplex): UncertainResult;
  henyeyGreensteinPhase(g: number, mu: number): number;
  henyeyGreensteinPhase(g: number | MeasuredInput, mu: number | MeasuredInput): UncertainResult;
  henyeyGreensteinSample(g: number, u: number): number;
  henyeyGreensteinSample(g: number | MeasuredInput, u: number | MeasuredInput): UncertainResult;
  rayleighPhase(mu: number): number;
  rayleighPhase(mu: number | MeasuredInput): UncertainResult;
  rayleighPhaseSample(u: number): number;
  rayleighPhaseSample(u: number | MeasuredInput): UncertainResult;
  radiusFromSizeParameter(x: number, wavelength: number, nMedium: number): number;
  radiusFromSizeParameter(x: number | MeasuredInput, wavelength: number | MeasuredInput, nMedium: number | MeasuredInput): UncertainResult;
  wavelengthFromSizeParameter(x: number, radius: number, nMedium: number): number;
  wavelengthFromSizeParameter(x: number | MeasuredInput, radius: number | MeasuredInput, nMedium: number | MeasuredInput): UncertainResult;
  efficiencyFromCrossSection(c: number, radius: number): number;
  efficiencyFromCrossSection(c: number | MeasuredInput, radius: number | MeasuredInput): UncertainResult;
  massExtinctionCoefficient(qExt: number, radius: number, density: number): number;
  massExtinctionCoefficient(qExt: number | MeasuredInput, radius: number | MeasuredInput, density: number | MeasuredInput): UncertainResult;
  internalCoefficients(x: number, m: ComplexInput): InternalCoefficients;
  coefficients(x: number, m: ComplexInput): Coefficients;
}
export interface Mie {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** Instantiate the given module or bytes; with no argument, the mie.wasm file packaged next to mie.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Mie>;

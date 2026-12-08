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
export interface Functions {
  forwardAmplitude(x: number, m: ComplexInput): Complex;
  backAmplitude(x: number, m: ComplexInput): Complex;
  qExtOpticalTheorem(x: number, m: ComplexInput): number;
  lidarRatio(x: number, m: ComplexInput): number;
  singleScatteringAlbedo(x: number, m: ComplexInput): number;
  meanQExt(xs: number[], weights: number[], m: ComplexInput): number;
  meanQSca(xs: number[], weights: number[], m: ComplexInput): number;
  meanQAbs(xs: number[], weights: number[], m: ComplexInput): number;
  anomalousDiffractionQExt(x: number, m: ComplexInput): number;
  anomalousDiffractionQAbs(x: number, m: ComplexInput): number;
  call(name: string, args: number[]): Float64Array;
  terms(x: number): number;
  workLen(x: number): number;
  sizeParameter(radius: number, wavelength: number, nMedium: number): number;
  crossSection(q: number, radius: number): number;
  relativeIndex(m: ComplexInput, nMedium: number): Complex;
  rayleighQSca(x: number, m: ComplexInput): number;
  rayleighQAbs(x: number, m: ComplexInput): number;
  rayleighQExt(x: number, m: ComplexInput): number;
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
  rayleighQExtSecondOrder(x: number, m: ComplexInput): number;
  henyeyGreensteinPhase(g: number, mu: number): number;
  henyeyGreensteinSample(g: number, u: number): number;
  rayleighPhase(mu: number): number;
  rayleighPhaseSample(u: number): number;
  radiusFromSizeParameter(x: number, wavelength: number, nMedium: number): number;
  wavelengthFromSizeParameter(x: number, radius: number, nMedium: number): number;
  efficiencyFromCrossSection(c: number, radius: number): number;
  massExtinctionCoefficient(qExt: number, radius: number, density: number): number;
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

import { installForms } from "./number-forms.js";

/** Status kinds returned by the module. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

/** A module error, including its C argument position and detail text. */
export class MieError extends Error {
  /** @override */
  name = "MieError";

  /**
   * @param {number} code Returned code.
   * @param {string} kindName Module's kind name.
   * @param {string} [field] Core argument name.
   * @param {string} [reason] Explanation.
   */
  constructor(code, kindName, field = "", reason = "") {
    const detail = [field, reason].filter(Boolean).join(": ");
    super(`${kindName} (code ${code})${detail ? `: ${detail}` : ""}`);
    this.code = code;
    this.status = code === STATUS.BAD_CALL ? STATUS.BAD_CALL : code & 255;
    this.kindName = kindName;
    this.position = code >= 256 ? (code >> 8) - 1 : null;
    this.field = field;
    this.reason = reason;
  }
}

/** @typedef {{readonly re: number, readonly im: number}} Complex */
/** @typedef {number | Complex} ComplexInput */
/** @typedef {{terms: number, a: Complex[], b: Complex[]}} Coefficients */
/** @typedef {{terms: number, c: Complex[], d: Complex[]}} InternalCoefficients */
/**
 * @typedef {object} Functions
 * @property {(x: number, m: ComplexInput) => Complex} forwardAmplitude
 * @property {(x: number, m: ComplexInput) => Complex} backAmplitude
 * @property {(x: number, m: ComplexInput) => number} qExtOpticalTheorem
 * @property {(x: number, m: ComplexInput) => number} lidarRatio
 * @property {(x: number, m: ComplexInput) => number} singleScatteringAlbedo
 * @property {(xs: number[], weights: number[], m: ComplexInput) => number} meanQExt
 * @property {(xs: number[], weights: number[], m: ComplexInput) => number} meanQSca
 * @property {(xs: number[], weights: number[], m: ComplexInput) => number} meanQAbs
 * @property {(x: number, m: ComplexInput) => number} anomalousDiffractionQExt
 * @property {(x: number, m: ComplexInput) => number} anomalousDiffractionQAbs
 * @property {(name: string, args: number[]) => Float64Array} call
 * @property {(x: number) => number} terms
 * @property {(x: number) => number} workLen
 * @property {(radius: number, wavelength: number, nMedium: number) => number} sizeParameter
 * @property {(q: number, radius: number) => number} crossSection
 * @property {(m: ComplexInput, nMedium: number) => Complex} relativeIndex
 * @property {(x: number, m: ComplexInput) => number} rayleighQSca
 * @property {(x: number, m: ComplexInput) => number} rayleighQAbs
 * @property {(x: number, m: ComplexInput) => number} rayleighQExt
 * @property {(x: number, m: ComplexInput) => number} qExt
 * @property {(x: number, m: ComplexInput) => number} qSca
 * @property {(x: number, m: ComplexInput) => number} qAbs
 * @property {(x: number, m: ComplexInput) => number} asymmetry
 * @property {(x: number, m: ComplexInput) => number} qPr
 * @property {(x: number, m: ComplexInput) => number} qBack
 * @property {(x: number, m: ComplexInput, mu: number) => Complex} amplitudeS1
 * @property {(x: number, m: ComplexInput, mu: number) => Complex} amplitudeS2
 * @property {(x: number, m: ComplexInput, mu: number) => number} muellerS11
 * @property {(x: number, m: ComplexInput, mu: number) => number} muellerS12
 * @property {(x: number, m: ComplexInput, mu: number) => number} muellerS33
 * @property {(x: number, m: ComplexInput, mu: number) => number} muellerS34
 * @property {(x: number, m: ComplexInput, mu: number) => number} phaseFunction
 * @property {(x: number, m: ComplexInput, mu: number) => number} linearPolarization
 * @property {(x: number, m: ComplexInput) => number} rayleighQBack
 * @property {(x: number, m: ComplexInput) => number} rayleighQExtSecondOrder
 * @property {(g: number, mu: number) => number} henyeyGreensteinPhase
 * @property {(g: number, u: number) => number} henyeyGreensteinSample
 * @property {(mu: number) => number} rayleighPhase
 * @property {(u: number) => number} rayleighPhaseSample
 * @property {(x: number, wavelength: number, nMedium: number) => number} radiusFromSizeParameter
 * @property {(x: number, radius: number, nMedium: number) => number} wavelengthFromSizeParameter
 * @property {(c: number, radius: number) => number} efficiencyFromCrossSection
 * @property {(qExt: number, radius: number, density: number) => number} massExtinctionCoefficient
 * @property {(x: number, m: ComplexInput) => InternalCoefficients} internalCoefficients
 * @property {(x: number, m: ComplexInput) => Coefficients} coefficients
 */
/** @typedef {WebAssembly.Exports & {
 * memory: WebAssembly.Memory,
 * rm_mie_wasm_args: (count: number) => number,
 * rm_mie_wasm_call: (id: number) => number,
 * rm_mie_wasm_call_f32: (id: number) => number,
 * rm_mie_wasm_result_ptr: () => number,
 * rm_mie_wasm_result_len: () => number,
 * rm_mie_wasm_detail_ptr: () => number,
 * rm_mie_wasm_function_count: () => number,
 * rm_mie_wasm_function_name: (id: number) => number,
 * rm_mie_wasm_kind_name: (code: number) => number,
 * rm_mie_wasm_version: () => number,
 * rm_mie_wasm_propagate: (id: number) => number,
 * rm_mie_wasm_propagate_count: () => number,
 * rm_mie_wasm_propagate_name: (id: number) => number
 * }} ModuleExports */

// Member, module name, argument kinds, result kind; no numeric function IDs.
/** @type {Array<[string, string, string[], string]>} */
const members = [
  ["anomalousDiffractionQAbs", "anomalous_diffraction_q_abs", ["n", "c"], "n"],
  ["anomalousDiffractionQExt", "anomalous_diffraction_q_ext", ["n", "c"], "n"],
  ["singleScatteringAlbedo", "single_scattering_albedo", ["n", "c"], "n"],
  ["lidarRatio", "lidar_ratio", ["n", "c"], "n"],
  ["qExtOpticalTheorem", "q_ext_optical_theorem", ["n", "c"], "n"],
  ["backAmplitude", "back_amplitude", ["n", "c"], "c"],
  ["forwardAmplitude", "forward_amplitude", ["n", "c"], "c"],
  ["terms", "terms", ["n"], "n"],
  ["workLen", "work_len", ["n"], "n"],
  ["sizeParameter", "size_parameter", ["n", "n", "n"], "n"],
  ["crossSection", "cross_section", ["n", "n"], "n"],
  ["relativeIndex", "relative_index", ["c", "n"], "c"],
  ["rayleighQSca", "rayleigh_q_sca", ["n", "c"], "n"],
  ["rayleighQAbs", "rayleigh_q_abs", ["n", "c"], "n"],
  ["rayleighQExt", "rayleigh_q_ext", ["n", "c"], "n"],
  ["qExt", "q_ext", ["n", "c"], "n"],
  ["qSca", "q_sca", ["n", "c"], "n"],
  ["qAbs", "q_abs", ["n", "c"], "n"],
  ["asymmetry", "asymmetry", ["n", "c"], "n"],
  ["qPr", "q_pr", ["n", "c"], "n"],
  ["qBack", "q_back", ["n", "c"], "n"],
  ["amplitudeS1", "amplitude_s1", ["n", "c", "n"], "c"],
  ["amplitudeS2", "amplitude_s2", ["n", "c", "n"], "c"],
  ["muellerS11", "mueller_s11", ["n", "c", "n"], "n"],
  ["muellerS12", "mueller_s12", ["n", "c", "n"], "n"],
  ["muellerS33", "mueller_s33", ["n", "c", "n"], "n"],
  ["muellerS34", "mueller_s34", ["n", "c", "n"], "n"],
  ["phaseFunction", "phase_function", ["n", "c", "n"], "n"],
  ["linearPolarization", "linear_polarization", ["n", "c", "n"], "n"],
  ["rayleighQBack", "rayleigh_q_back", ["n", "c"], "n"],
  ["rayleighQExtSecondOrder", "rayleigh_q_ext_second_order", ["n", "c"], "n"],
  ["henyeyGreensteinPhase", "henyey_greenstein_phase", ["n", "n"], "n"],
  ["henyeyGreensteinSample", "henyey_greenstein_sample", ["n", "n"], "n"],
  ["rayleighPhase", "rayleigh_phase", ["n"], "n"],
  ["rayleighPhaseSample", "rayleigh_phase_sample", ["n"], "n"],
  ["radiusFromSizeParameter", "radius_from_size_parameter", ["n", "n", "n"], "n"],
  ["wavelengthFromSizeParameter", "wavelength_from_size_parameter", ["n", "n", "n"], "n"],
  ["efficiencyFromCrossSection", "efficiency_from_cross_section", ["n", "n"], "n"],
  ["massExtinctionCoefficient", "mass_extinction_coefficient", ["n", "n", "n"], "n"],
  ["coefficients", "coefficients", ["n", "c"], "coefficients"],
  ["internalCoefficients", "internal_coefficients", ["n", "c"], "internal"],
];

/** @typedef {{readonly value: number, readonly stdDev: number}} MeasuredInput */
/** @typedef {{value: number, stdDev: number, gradient: number[]}} UncertainOutput */

/** Input names of the uncertain functions; complex inputs split into _re and _im. */
const INPUT_NAMES = {
  anomalous_diffraction_q_abs: ["x", "m_re", "m_im"],
  anomalous_diffraction_q_ext: ["x", "m_re", "m_im"],
  cross_section: ["q", "radius"],
  efficiency_from_cross_section: ["c", "radius"],
  henyey_greenstein_phase: ["g", "mu"],
  henyey_greenstein_sample: ["g", "u"],
  mass_extinction_coefficient: ["q_ext", "radius", "density"],
  radius_from_size_parameter: ["x", "wavelength", "n_medium"],
  rayleigh_phase: ["mu"],
  rayleigh_phase_sample: ["u"],
  rayleigh_q_abs: ["x", "m_re", "m_im"],
  rayleigh_q_back: ["x", "m_re", "m_im"],
  rayleigh_q_ext: ["x", "m_re", "m_im"],
  rayleigh_q_ext_second_order: ["x", "m_re", "m_im"],
  rayleigh_q_sca: ["x", "m_re", "m_im"],
  relative_index: ["m_re", "m_im", "n_medium"],
  size_parameter: ["radius", "wavelength", "n_medium"],
  wavelength_from_size_parameter: ["x", "radius", "n_medium"],
};

/** @param {any} v */
const isObject = (v) => typeof v === "object" && v !== null;
/** @param {any} v */
const isRecord = (v) => isObject(v) && "value" in v && "stdDev" in v;

/** @param {string} reason */
function refuse(reason) {
  return new MieError(STATUS.BAD_CALL, "bad_call", "uncertain", reason);
}

/**
 * Split one argument into [value, stdDev] pairs. `record` is true when a { value, stdDev } is inside.
 * Returns null when the argument is neither a number nor a record (the plain path then decides).
 * @param {any} v @param {string} kind
 * @returns {{pairs: Array<[number, number]>, record: boolean} | null}
 */
function parts(v, kind) {
  if (typeof v === "number") {
    return { pairs: kind === "c" ? [[v, 0], [0, 0]] : [[v, 0]], record: false };
  }
  if (!isObject(v)) return null;
  if (!isRecord(v) && !("re" in v) && (v.constructor?.name === "Uncertain" || "std_dev" in v || "warning" in v)) {
    throw refuse("a RiceMath Uncertain object is not accepted because its correlation with other inputs would be lost; pass { value, stdDev } records and use the gradient for correlated inputs");
  }
  if (isRecord(v)) {
    if (typeof v.value !== "number" || typeof v.stdDev !== "number") {
      throw refuse("a record needs a numeric value and a numeric stdDev");
    }
    return { pairs: kind === "c" ? [[v.value, v.stdDev], [0, 0]] : [[v.value, v.stdDev]], record: true };
  }
  if (kind === "c") {
    const re = parts(v.re, "n"), im = parts(v.im, "n");
    if (re && im) return { pairs: [re.pairs[0], im.pairs[0]], record: re.record || im.record };
  }
  return null;
}

/**
 * Evaluate an uncertain function when an argument holds a record; undefined when none does.
 * @param {(name: string, args: number[]) => Float64Array} propagate
 * @param {string} name @param {string[]} kinds @param {unknown[]} values @param {boolean} wide
 */
function measured(propagate, name, kinds, values, wide) {
  /** @type {Array<[number, number]>} */
  const pairs = [];
  let found = false;
  for (let i = 0; i < values.length; i++) {
    const p = parts(values[i], kinds[i]);
    if (p === null) return undefined;
    found ||= p.record;
    pairs.push(...p.pairs);
  }
  if (!found) return undefined;
  if (!wide) throw refuse("measured inputs need the f64 functions");
  const names = /** @type {Record<string, string[]>} */ (INPUT_NAMES)[name];
  const n = names.length;
  const raw = propagate(name, [...pairs.map((p) => p[0]), ...pairs.map((p) => p[1])]);
  const rows = raw.length / (3 + n);
  /** @type {string[]} */
  const warnings = [];
  for (let r = 0; r < rows; r++) {
    const note = raw[2 * rows + r];
    if ((note & 255) === 1) {
      const at = Math.floor(note / 256);
      warnings.push(at > 0 ? `near_limit: ${names[at - 1]}` : "near_limit");
    }
  }
  for (const w of warnings) globalThis.console?.warn(w);
  /** @param {number} r @returns {UncertainOutput} */
  const out = (r) => ({
    value: raw[r], stdDev: raw[rows + r],
    gradient: Array.from(raw.subarray(3 * rows + r * n, 3 * rows + (r + 1) * n)),
  });
  /** @type {Record<string, string | null>} */
  const unavailable = {};
  return rows === 1
    ? { ...out(0), warnings, unavailable }
    : { re: out(0), im: out(1), warnings, unavailable };
}

/** File name of the module packaged next to this file. */
const PACKAGED_MODULE = "mie.wasm";

/**
 * Read the packaged module: node:fs/promises for a file URL (Node), fetch otherwise (browser).
 * @returns {Promise<BufferSource>} Module bytes.
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_MODULE, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers keep the browser build and the type check free of Node module types.
    const fsName = "node:fs/promises", urlName = "node:url";
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module without imports.
 * With no argument, load the module file packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source] Module or bytes; omitted: the packaged mie.wasm.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports,
 * functionNames: readonly string[], f64: Functions, f32: Functions}>} Both precisions and raw exports.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const exports = /** @type {ModuleExports} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [limit] */
  function textAt(address, limit) {
    const bytes = new Uint8Array(exports.memory.buffer, address, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const version = textAt(exports.rm_mie_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_mie_wasm_function_count() },
    (_, id) => textAt(exports.rm_mie_wasm_function_name(id)),
  ));
  /** @param {number} code @param {boolean} [readDetail] */
  function error(code, readDetail = true) {
    const kindName = textAt(exports.rm_mie_wasm_kind_name(code));
    const address = readDetail ? exports.rm_mie_wasm_detail_ptr() : 0;
    return new MieError(code, kindName,
      readDetail ? textAt(address + 48, 32) : "",
      readDetail ? textAt(address + 80, 128) : "unknown function name");
  }
  /** @param {string} name @param {number[]} args */
  function propagate(name, args) {
    let id = 0;
    for (; id < exports.rm_mie_wasm_propagate_count(); id++) {
      if (textAt(exports.rm_mie_wasm_propagate_name(id)) === name) break;
    }
    const address = exports.rm_mie_wasm_args(args.length);
    new Float64Array(exports.memory.buffer, address, args.length).set(args);
    const code = exports.rm_mie_wasm_propagate(id);
    if (code !== STATUS.OK) throw error(code);
    const length = exports.rm_mie_wasm_result_len();
    return new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_mie_wasm_result_ptr(), length));
  }
  /** @param {(id: number) => number} invoke @param {boolean} wide @returns {Functions} */
  function precision(invoke, wide) {
    /** @param {string} name @param {number[]} args */
    function call(name, args) {
      const id = functionNames.indexOf(name);
      if (id < 0) throw error(STATUS.BAD_CALL, false);
      const address = exports.rm_mie_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const code = invoke(id);
      if (code !== STATUS.OK) throw error(code);
      const length = exports.rm_mie_wasm_result_len();
      const pointer = exports.rm_mie_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /** @type {Record<string, Function>} */
    const functions = { call };
    for (const [member, name, kinds, resultKind] of members) {
      /** @param {...ComplexInput} values */
      functions[member] = (...values) => {
        for (let i = 0; i < values.length; i++) {
          // Records are looked for only after the numeric path meets a value that is not a number.
          if (typeof values[i] !== "number" && name in INPUT_NAMES) {
            const result = measured(propagate, name, kinds, values, wide);
            if (result !== undefined) return result;
            break;
          }
        }
        const args = values.flatMap((value, i) => {
          if (kinds[i] === "c") {
            return typeof value === "number" ? [value, 0] : [value.re, value.im];
          }
          return [/** @type {number} */ (value)];
        });
        const result = call(name, args);
        /** @param {number} offset */
        const complex = (offset) => Object.freeze({ re: result[offset], im: result[offset + 1] });
        if (resultKind === "c") return complex(0);
        if (resultKind === "internal") {
          const terms = result[0];
          return {
            terms,
            c: Array.from({ length: terms }, (_, i) => complex(1 + 2 * i)),
            d: Array.from({ length: terms }, (_, i) => complex(1 + 2 * terms + 2 * i)),
          };
        }
        if (resultKind === "coefficients") {
          const terms = result[0];
          return {
            terms,
            a: Array.from({ length: terms }, (_, i) => complex(1 + 2 * i)),
            b: Array.from({ length: terms }, (_, i) => complex(1 + 2 * terms + 2 * i)),
          };
        }
        return result[0];
      };
    }
    /** @param {number[]} xs @param {number[]} weights @param {ComplexInput} m */
    functions.meanQExt = (xs, weights, m) => {
      const z = typeof m === "number" ? { re: m, im: 0 } : m;
      return call("mean_q_ext", [z.re, z.im, xs.length, ...xs, ...weights])[0];
    };
    /** @param {number[]} xs @param {number[]} weights @param {ComplexInput} m */
    functions.meanQSca = (xs, weights, m) => {
      const z = typeof m === "number" ? { re: m, im: 0 } : m;
      return call("mean_q_sca", [z.re, z.im, xs.length, ...xs, ...weights])[0];
    };
    /** @param {number[]} xs @param {number[]} weights @param {ComplexInput} m */
    functions.meanQAbs = (xs, weights, m) => {
      const z = typeof m === "number" ? { re: m, im: 0 } : m;
      return call("mean_q_abs", [z.re, z.im, xs.length, ...xs, ...weights])[0];
    };
    return /** @type {Functions} */ (/** @type {unknown} */ (functions));
  }
  const f64 = precision(exports.rm_mie_wasm_call, true);
  const f32 = precision(exports.rm_mie_wasm_call_f32, false);
  installForms(/** @type {any} */ (f64), /** @type {any} */ (f32));
  return { version, exports, functionNames, f64, f32 };
}

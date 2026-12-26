import { load } from "../../wasm/js/mie.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const associations = {
  TERMS: functions.terms,
  WORK_LEN: functions.work_len,
  COEFFICIENTS: functions.coefficients,
  INTERNAL_COEFFICIENTS: functions.internal_coefficients,
  FORWARD_AMPLITUDE: functions.forward_amplitude,
  BACK_AMPLITUDE: functions.back_amplitude,
  Q_EXT_OPTICAL_THEOREM: functions.q_ext_optical_theorem,
  AMPLITUDE_S1: functions.amplitude_s1,
  AMPLITUDE_S2: functions.amplitude_s2,
  ASYMMETRY: functions.asymmetry,
  Q_PR: functions.q_pr,
  Q_BACK: functions.q_back,
  LIDAR_RATIO: functions.lidar_ratio,
  Q_EXT: functions.q_ext,
  Q_SCA: functions.q_sca,
  Q_ABS: functions.q_abs,
  SINGLE_SCATTERING_ALBEDO: functions.single_scattering_albedo,
  MEAN_Q_EXT: functions.mean_q_ext,
  MEAN_Q_SCA: functions.mean_q_sca,
  MEAN_Q_ABS: functions.mean_q_abs,
  ANOMALOUS_DIFFRACTION_Q_EXT: functions.anomalous_diffraction_q_ext,
  ANOMALOUS_DIFFRACTION_Q_ABS: functions.anomalous_diffraction_q_abs,
  MUELLER_S11: functions.mueller_s11,
  MUELLER_S12: functions.mueller_s12,
  MUELLER_S33: functions.mueller_s33,
  MUELLER_S34: functions.mueller_s34,
  PHASE_FUNCTION: functions.phase_function,
  LINEAR_POLARIZATION: functions.linear_polarization,
  HENYEY_GREENSTEIN_PHASE: functions.henyey_greenstein_phase,
  HENYEY_GREENSTEIN_SAMPLE: functions.henyey_greenstein_sample,
  RAYLEIGH_PHASE: functions.rayleigh_phase,
  RAYLEIGH_PHASE_SAMPLE: functions.rayleigh_phase_sample,
  SIZE_PARAMETER: functions.size_parameter,
  RELATIVE_INDEX: functions.relative_index,
  CROSS_SECTION: functions.cross_section,
  RADIUS_FROM_SIZE_PARAMETER: functions.radius_from_size_parameter,
  WAVELENGTH_FROM_SIZE_PARAMETER: functions.wavelength_from_size_parameter,
  EFFICIENCY_FROM_CROSS_SECTION: functions.efficiency_from_cross_section,
  MASS_EXTINCTION_COEFFICIENT: functions.mass_extinction_coefficient,
  RAYLEIGH_Q_SCA: functions.rayleigh_q_sca,
  RAYLEIGH_Q_ABS: functions.rayleigh_q_abs,
  RAYLEIGH_Q_EXT: functions.rayleigh_q_ext,
  RAYLEIGH_Q_BACK: functions.rayleigh_q_back,
  RAYLEIGH_Q_EXT_SECOND_ORDER: functions.rayleigh_q_ext_second_order,
  ANOMALOUS_DIFFRACTION_Q_EXT_U: uncertain.anomalous_diffraction_q_ext_u,
  ANOMALOUS_DIFFRACTION_Q_ABS_U: uncertain.anomalous_diffraction_q_abs_u,
  HENYEY_GREENSTEIN_PHASE_U: uncertain.henyey_greenstein_phase_u,
  HENYEY_GREENSTEIN_SAMPLE_U: uncertain.henyey_greenstein_sample_u,
  RAYLEIGH_PHASE_U: uncertain.rayleigh_phase_u,
  RAYLEIGH_PHASE_SAMPLE_U: uncertain.rayleigh_phase_sample_u,
  SIZE_PARAMETER_U: uncertain.size_parameter_u,
  RELATIVE_INDEX_U: uncertain.relative_index_u,
  CROSS_SECTION_U: uncertain.cross_section_u,
  RADIUS_FROM_SIZE_PARAMETER_U: uncertain.radius_from_size_parameter_u,
  WAVELENGTH_FROM_SIZE_PARAMETER_U: uncertain.wavelength_from_size_parameter_u,
  EFFICIENCY_FROM_CROSS_SECTION_U: uncertain.efficiency_from_cross_section_u,
  MASS_EXTINCTION_COEFFICIENT_U: uncertain.mass_extinction_coefficient_u,
  RAYLEIGH_Q_SCA_U: uncertain.rayleigh_q_sca_u,
  RAYLEIGH_Q_ABS_U: uncertain.rayleigh_q_abs_u,
  RAYLEIGH_Q_EXT_U: uncertain.rayleigh_q_ext_u,
  RAYLEIGH_Q_BACK_U: uncertain.rayleigh_q_back_u,
  RAYLEIGH_Q_EXT_SECOND_ORDER_U: uncertain.rayleigh_q_ext_second_order_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_mie_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});

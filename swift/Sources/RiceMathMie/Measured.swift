// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathMie

/// anomalous_diffraction_q_ext: 3 inputs, 1 output.
public func anomalousDiffractionQExtPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_anomalous_diffraction_q_ext_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_anomalous_diffraction_q_ext_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// anomalous_diffraction_q_abs: 3 inputs, 1 output.
public func anomalousDiffractionQAbsPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_anomalous_diffraction_q_abs_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_anomalous_diffraction_q_abs_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_phase: 1 inputs, 1 output.
public func rayleighPhasePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 1)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_phase_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_phase_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// henyey_greenstein_phase: 2 inputs, 1 output.
public func henyeyGreensteinPhasePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 2)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    let code: Int32
    if let correlation {
        let code = rm_mie_henyey_greenstein_phase_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_henyey_greenstein_phase_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// henyey_greenstein_sample: 2 inputs, 1 output.
public func henyeyGreensteinSamplePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 2)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    let code: Int32
    if let correlation {
        let code = rm_mie_henyey_greenstein_sample_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_henyey_greenstein_sample_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_phase_sample: 1 inputs, 1 output.
public func rayleighPhaseSamplePropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 1)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_phase_sample_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_phase_sample_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// size_parameter: 3 inputs, 1 output.
public func sizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_size_parameter_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_size_parameter_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// relative_index: 3 inputs, 2 outputs.
public func relativeIndexPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 2)
    var outStdDevs = [Double](repeating: 0, count: 2)
    var outNotes = [Int32](repeating: 0, count: 2)
    var gradient = [Double](repeating: 0, count: 6)
    let code: Int32
    if let correlation {
        let code = rm_mie_relative_index_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_relative_index_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// cross_section: 2 inputs, 1 output.
public func crossSectionPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 2)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    let code: Int32
    if let correlation {
        let code = rm_mie_cross_section_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_cross_section_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// radius_from_size_parameter: 3 inputs, 1 output.
public func radiusFromSizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_radius_from_size_parameter_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_radius_from_size_parameter_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// wavelength_from_size_parameter: 3 inputs, 1 output.
public func wavelengthFromSizeParameterPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_wavelength_from_size_parameter_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_wavelength_from_size_parameter_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// efficiency_from_cross_section: 2 inputs, 1 output.
public func efficiencyFromCrossSectionPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 2)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    let code: Int32
    if let correlation {
        let code = rm_mie_efficiency_from_cross_section_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_efficiency_from_cross_section_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// mass_extinction_coefficient: 3 inputs, 1 output.
public func massExtinctionCoefficientPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_mass_extinction_coefficient_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_mass_extinction_coefficient_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_q_sca: 3 inputs, 1 output.
public func rayleighQScaPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_q_sca_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_q_sca_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_q_abs: 3 inputs, 1 output.
public func rayleighQAbsPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_q_abs_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_q_abs_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_q_ext: 3 inputs, 1 output.
public func rayleighQExtPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_q_ext_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_q_ext_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_q_back: 3 inputs, 1 output.
public func rayleighQBackPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_q_back_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_q_back_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

/// rayleigh_q_ext_second_order: 3 inputs, 1 output.
public func rayleighQExtSecondOrderPropagate(_ values: [Double], _ stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagate(values, stdDevs, correlation, inputs: 3)
    var detail = rm_mie_error_detail()
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    let code: Int32
    if let correlation {
        let code = rm_mie_rayleigh_q_ext_second_order_propagate(values, stdDevs, correlation, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    } else {
        let code = rm_mie_rayleigh_q_ext_second_order_propagate(values, stdDevs, nil, &outValues, &outStdDevs,
        &outNotes, &gradient, &detail)
    }
    try check(code, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs,
                           notes: outNotes, gradient: gradient)
}

public func anomalousDiffractionQExtU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_anomalous_diffraction_q_ext_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func anomalousDiffractionQExtU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_anomalous_diffraction_q_ext_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func anomalousDiffractionQAbsU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_anomalous_diffraction_q_abs_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func anomalousDiffractionQAbsU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_anomalous_diffraction_q_abs_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func henyeyGreensteinPhaseU(_ g: Measured, _ mu: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_henyey_greenstein_phase_u(g.c, mu.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func henyeyGreensteinPhaseU(_ g: MeasuredF32, _ mu: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_henyey_greenstein_phase_f32_u(g.c, mu.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func henyeyGreensteinSampleU(_ g: Measured, _ u: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_henyey_greenstein_sample_u(g.c, u.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func henyeyGreensteinSampleU(_ g: MeasuredF32, _ u: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_henyey_greenstein_sample_f32_u(g.c, u.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighPhaseU(_ mu: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_phase_u(mu.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighPhaseU(_ mu: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_phase_f32_u(mu.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighPhaseSampleU(_ u: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_phase_sample_u(u.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighPhaseSampleU(_ u: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_phase_sample_f32_u(u.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func sizeParameterU(_ radius: Measured, _ wavelength: Measured, _ nMedium: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_size_parameter_u(radius.c, wavelength.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func sizeParameterU(_ radius: MeasuredF32, _ wavelength: MeasuredF32, _ nMedium: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_size_parameter_f32_u(radius.c, wavelength.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func relativeIndexU(_ m: MeasuredComplex, _ nMedium: Measured) throws -> MeasuredComplexResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_complex_out()
    let code = rm_mie_relative_index_u(m.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredComplexResult(out)
}

public func relativeIndexU(_ m: MeasuredComplexF32, _ nMedium: MeasuredF32) throws -> MeasuredComplexResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_complex_out_f32()
    let code = rm_mie_relative_index_f32_u(m.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredComplexResultF32(out)
}

public func crossSectionU(_ q: Measured, _ radius: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_cross_section_u(q.c, radius.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func crossSectionU(_ q: MeasuredF32, _ radius: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_cross_section_f32_u(q.c, radius.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func radiusFromSizeParameterU(_ x: Measured, _ wavelength: Measured, _ nMedium: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_radius_from_size_parameter_u(x.c, wavelength.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func radiusFromSizeParameterU(_ x: MeasuredF32, _ wavelength: MeasuredF32, _ nMedium: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_radius_from_size_parameter_f32_u(x.c, wavelength.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func wavelengthFromSizeParameterU(_ x: Measured, _ radius: Measured, _ nMedium: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_wavelength_from_size_parameter_u(x.c, radius.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func wavelengthFromSizeParameterU(_ x: MeasuredF32, _ radius: MeasuredF32, _ nMedium: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_wavelength_from_size_parameter_f32_u(x.c, radius.c, nMedium.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func efficiencyFromCrossSectionU(_ c: Measured, _ radius: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_efficiency_from_cross_section_u(c.c, radius.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func efficiencyFromCrossSectionU(_ c: MeasuredF32, _ radius: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_efficiency_from_cross_section_f32_u(c.c, radius.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func massExtinctionCoefficientU(_ qExt: Measured, _ radius: Measured, _ density: Measured) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_mass_extinction_coefficient_u(qExt.c, radius.c, density.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func massExtinctionCoefficientU(_ qExt: MeasuredF32, _ radius: MeasuredF32, _ density: MeasuredF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_mass_extinction_coefficient_f32_u(qExt.c, radius.c, density.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighQScaU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_q_sca_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighQScaU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_q_sca_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighQAbsU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_q_abs_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighQAbsU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_q_abs_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighQExtU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_q_ext_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighQExtU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_q_ext_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighQBackU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_q_back_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighQBackU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_q_back_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

public func rayleighQExtSecondOrderU(_ x: Measured, _ m: MeasuredComplex) throws -> MeasuredResult {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out()
    let code = rm_mie_rayleigh_q_ext_second_order_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

public func rayleighQExtSecondOrderU(_ x: MeasuredF32, _ m: MeasuredComplexF32) throws -> MeasuredResultF32 {
    var detail = rm_mie_error_detail()
    var out = rm_measured_out_f32()
    let code = rm_mie_rayleigh_q_ext_second_order_f32_u(x.c, m.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

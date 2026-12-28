import Foundation
import XCTest
@testable import RiceMathMie

/// Replays the uncertainty reference table that the Java replay test reads, with its tolerances.
final class ReplayTests: XCTestCase {
    private struct Row {
        let name: String
        let values: [Double]
        let index: Int
        let want: Double
    }

    private func readRows() throws -> [Row] {
        var rows: [Row] = []
        for line in try readRepoFile("tests/data/uncertain_reference.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.isEmpty { continue }
            let f = line.split(separator: "\t").map(String.init)
            XCTAssertEqual(f.count, 4, "bad row: \(line)")
            guard f.count == 4, let index = Int(f[2]), let want = Double(f[3]) else { continue }
            rows.append(Row(name: f[0], values: f[1].split(separator: ";").compactMap { Double($0) },
                            index: index, want: want))
        }
        return rows
    }

    /// The value and the standard deviation of each output, from the measured call (Double).
    private func overload(_ name: String, _ v: [Double], _ u: [Double]) throws -> [(Double, Double)] {
        let m = zip(v, u).map { Measured($0, stdDev: $1) }
        func pair(_ r: MeasuredResult) -> (Double, Double) { (r.value, r.stdDev) }
        let c = m.count > 2 ? MeasuredComplex(m[1], m[2]) : MeasuredComplex(m[0])
        switch name {
        case "size_parameter": return [pair(try sizeParameterU(m[0], m[1], m[2]))]
        case "relative_index_re", "relative_index_im":
            let r = try relativeIndexU(MeasuredComplex(m[0], m[1]), m[2])
            return [pair(r.re), pair(r.im)]
        case "rayleigh_phase": return [pair(try rayleighPhaseU(m[0]))]
        case "henyey_greenstein_phase": return [pair(try henyeyGreensteinPhaseU(m[0], m[1]))]
        case "henyey_greenstein_sample": return [pair(try henyeyGreensteinSampleU(m[0], m[1]))]
        case "rayleigh_phase_sample": return [pair(try rayleighPhaseSampleU(m[0]))]
        case "anomalous_diffraction_q_ext": return [pair(try anomalousDiffractionQExtU(m[0], c))]
        case "anomalous_diffraction_q_abs": return [pair(try anomalousDiffractionQAbsU(m[0], c))]
        case "cross_section": return [pair(try crossSectionU(m[0], m[1]))]
        case "radius_from_size_parameter": return [pair(try radiusFromSizeParameterU(m[0], m[1], m[2]))]
        case "wavelength_from_size_parameter":
            return [pair(try wavelengthFromSizeParameterU(m[0], m[1], m[2]))]
        case "efficiency_from_cross_section": return [pair(try efficiencyFromCrossSectionU(m[0], m[1]))]
        case "mass_extinction_coefficient": return [pair(try massExtinctionCoefficientU(m[0], m[1], m[2]))]
        case "rayleigh_q_sca": return [pair(try rayleighQScaU(m[0], c))]
        case "rayleigh_q_abs": return [pair(try rayleighQAbsU(m[0], c))]
        case "rayleigh_q_ext": return [pair(try rayleighQExtU(m[0], c))]
        case "rayleigh_q_back": return [pair(try rayleighQBackU(m[0], c))]
        case "rayleigh_q_ext_second_order": return [pair(try rayleighQExtSecondOrderU(m[0], c))]
        default:
            XCTFail("unknown function \(name)")
            return []
        }
    }

    /// The same call with `Float` numbers.
    private func overloadF32(_ name: String, _ v: [Double], _ u: [Double]) throws -> [(Double, Double)] {
        let m = zip(v, u).map { MeasuredF32(Float($0), stdDev: Float($1)) }
        func pair(_ r: MeasuredResultF32) -> (Double, Double) { (Double(r.value), Double(r.stdDev)) }
        let c = m.count > 2 ? MeasuredComplexF32(m[1], m[2]) : MeasuredComplexF32(m[0])
        switch name {
        case "size_parameter": return [pair(try sizeParameterU(m[0], m[1], m[2]))]
        case "relative_index_re", "relative_index_im":
            let r = try relativeIndexU(MeasuredComplexF32(m[0], m[1]), m[2])
            return [pair(r.re), pair(r.im)]
        case "rayleigh_phase": return [pair(try rayleighPhaseU(m[0]))]
        case "henyey_greenstein_phase": return [pair(try henyeyGreensteinPhaseU(m[0], m[1]))]
        case "henyey_greenstein_sample": return [pair(try henyeyGreensteinSampleU(m[0], m[1]))]
        case "rayleigh_phase_sample": return [pair(try rayleighPhaseSampleU(m[0]))]
        case "anomalous_diffraction_q_ext": return [pair(try anomalousDiffractionQExtU(m[0], c))]
        case "anomalous_diffraction_q_abs": return [pair(try anomalousDiffractionQAbsU(m[0], c))]
        case "cross_section": return [pair(try crossSectionU(m[0], m[1]))]
        case "radius_from_size_parameter": return [pair(try radiusFromSizeParameterU(m[0], m[1], m[2]))]
        case "wavelength_from_size_parameter":
            return [pair(try wavelengthFromSizeParameterU(m[0], m[1], m[2]))]
        case "efficiency_from_cross_section": return [pair(try efficiencyFromCrossSectionU(m[0], m[1]))]
        case "mass_extinction_coefficient": return [pair(try massExtinctionCoefficientU(m[0], m[1], m[2]))]
        case "rayleigh_q_sca": return [pair(try rayleighQScaU(m[0], c))]
        case "rayleigh_q_abs": return [pair(try rayleighQAbsU(m[0], c))]
        case "rayleigh_q_ext": return [pair(try rayleighQExtU(m[0], c))]
        case "rayleigh_q_back": return [pair(try rayleighQBackU(m[0], c))]
        case "rayleigh_q_ext_second_order": return [pair(try rayleighQExtSecondOrderU(m[0], c))]
        default:
            XCTFail("unknown function \(name)")
            return []
        }
    }

    private func propagate(_ name: String, _ v: [Double], _ u: [Double]) throws -> PropagateResult {
        switch name {
        case "size_parameter": return try sizeParameterPropagate(v, u)
        case "relative_index_re", "relative_index_im": return try relativeIndexPropagate(v, u)
        case "rayleigh_phase": return try rayleighPhasePropagate(v, u)
        case "henyey_greenstein_phase": return try henyeyGreensteinPhasePropagate(v, u)
        case "henyey_greenstein_sample": return try henyeyGreensteinSamplePropagate(v, u)
        case "rayleigh_phase_sample": return try rayleighPhaseSamplePropagate(v, u)
        case "anomalous_diffraction_q_ext": return try anomalousDiffractionQExtPropagate(v, u)
        case "anomalous_diffraction_q_abs": return try anomalousDiffractionQAbsPropagate(v, u)
        case "cross_section": return try crossSectionPropagate(v, u)
        case "radius_from_size_parameter": return try radiusFromSizeParameterPropagate(v, u)
        case "wavelength_from_size_parameter": return try wavelengthFromSizeParameterPropagate(v, u)
        case "efficiency_from_cross_section": return try efficiencyFromCrossSectionPropagate(v, u)
        case "mass_extinction_coefficient": return try massExtinctionCoefficientPropagate(v, u)
        case "rayleigh_q_sca": return try rayleighQScaPropagate(v, u)
        case "rayleigh_q_abs": return try rayleighQAbsPropagate(v, u)
        case "rayleigh_q_ext": return try rayleighQExtPropagate(v, u)
        case "rayleigh_q_back": return try rayleighQBackPropagate(v, u)
        case "rayleigh_q_ext_second_order": return try rayleighQExtSecondOrderPropagate(v, u)
        default:
            XCTFail("unknown function \(name)")
            return PropagateResult(values: [], stdDevs: [], notes: [], gradient: [])
        }
    }

    func testUncertaintyReferenceRows() throws {
        let rows = try readRows()
        XCTAssertGreaterThan(rows.count, 40, "rows \(rows.count)")
        // The standard deviation is sqrt(sum of (derivative * std dev)^2) over every input.
        var derivatives: [String: [Int: Double]] = [:]
        for row in rows { derivatives["\(row.name)|\(row.values)", default: [:]][row.index] = row.want }
        var replayed = Set<String>()
        for row in rows {
            let u = row.values.map { 0.01 * abs($0) }
            let grad = derivatives["\(row.name)|\(row.values)"] ?? [:]
            var variance = 0.0
            for (i, d) in grad { variance += d * d * u[i] * u[i] }
            let want = variance.squareRoot()
            let output = row.name == "relative_index_im" ? 1 : 0
            let line = "\(row.name) \(row.values) index \(row.index)"

            let plain = try overload(row.name, row.values, u)[output]
            XCTAssertTrue(plain.0.isFinite, "\(line) value")
            XCTAssertTrue(agrees(plain.1, want, relative: 1e-9, floor: 1e-300), "\(line) stdDev \(plain.1) vs \(want)")

            let result = try propagate(row.name, row.values, u)
            let g = result.gradient[output * row.values.count + row.index]
            XCTAssertTrue(agrees(g, row.want, relative: 1e-9), "\(line) gradient \(g)")
            XCTAssertTrue(agrees(result.stdDevs[output], want, relative: 1e-9, floor: 1e-300), "\(line) propagate stdDev")

            let single = try overloadF32(row.name, row.values, u)[output]
            XCTAssertTrue(single.0.isFinite, "\(line) float value")
            XCTAssertTrue(agrees(single.1, want, relative: 1e-3, floor: 1e-30), "\(line) float stdDev \(single.1) vs \(want)")
            replayed.insert(row.name)
        }
        print("replay: \(rows.count) reference rows agree through the measured calls and Propagate")
        let covered = Set(replayed.map { swiftBaseName("rm_mie_" + $0) } + ["relativeIndex"])
        let bases = Set(try headerFunctions().map { swiftBaseName($0) })
        let without = bases.subtracting(covered).sorted()
        print("replay: no replay data for \(without.joined(separator: ", ")): the reference table "
              + "holds derivatives of the measured calls only")
    }
}

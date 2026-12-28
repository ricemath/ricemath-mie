import Foundation
import RiceMathMie

// Radius and wavelength use micrometres.
let x = try sizeParameter(0.5, 0.55, 1.0)
let q = try qExt(x, Complex(1.33, 0.0))
print(String(format: "x = %.6f", x))
print(String(format: "q_ext = %.6f", q))
print(String(format: "cross_section = %.6f um^2", try crossSection(q, 0.5)))

do {
    _ = try qExt(0.0, Complex(1.33, 0.0))
} catch let error as MieError {
    print("\(error.kind) \(error.field)")
    print(error.reason)
}

let measured = try sizeParameterU(Measured(0.5, stdDev: 0.01), Measured(0.55), Measured(1.0))
print(String(format: "x = %.6f +- %.6f", measured.value, measured.stdDev))
print("note = \(measured.noteText ?? "none")")

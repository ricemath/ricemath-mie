import CRiceMathMie

/// A complex number with `Double` parts.
public struct Complex: Sendable, Equatable {
    public var re: Double
    public var im: Double

    public init(_ re: Double, _ im: Double) {
        self.re = re
        self.im = im
    }

    init(_ c: rm_mie_complex) { self.init(c.re, c.im) }
    var c: rm_mie_complex { rm_mie_complex(re: re, im: im) }
}

/// A complex number with `Float` parts.
public struct ComplexF32: Sendable, Equatable {
    public var re: Float
    public var im: Float

    public init(_ re: Float, _ im: Float) {
        self.re = re
        self.im = im
    }

    init(_ c: rm_mie_complex_f32) { self.init(c.re, c.im) }
    var c: rm_mie_complex_f32 { rm_mie_complex_f32(re: re, im: im) }
}

/// The two series of a Mie calculation, `a_n` and `b_n` (or `c_n` and `d_n`), from order 1.
public struct Coefficients: Sendable, Equatable {
    public var a: [Complex]
    public var b: [Complex]
}

/// The `Float` form of `Coefficients`.
public struct CoefficientsF32: Sendable, Equatable {
    public var a: [ComplexF32]
    public var b: [ComplexF32]
}

/// A number with its standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// The `Float` form of `Measured`.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A complex number whose parts have standard deviations.
public struct MeasuredComplex: Sendable, Equatable {
    public var re: Measured
    public var im: Measured

    public init(_ re: Measured, _ im: Measured = Measured(0)) {
        self.re = re
        self.im = im
    }

    var c: rm_measured_complex { rm_measured_complex(re: re.c, im: im.c) }
}

/// The `Float` form of `MeasuredComplex`.
public struct MeasuredComplexF32: Sendable, Equatable {
    public var re: MeasuredF32
    public var im: MeasuredF32

    public init(_ re: MeasuredF32, _ im: MeasuredF32 = MeasuredF32(0)) {
        self.re = re
        self.im = im
    }

    var c: rm_measured_complex_f32 { rm_measured_complex_f32(re: re.c, im: im.c) }
}

/// The text of a note code, or `nil` when the code is 0 (nothing to report).
public func noteText(_ note: Int32) -> String? {
    guard note != 0, let text = rm_mie_note_text(note) else { return nil }
    return String(cString: text)
}

/// A result with a standard deviation and a note. Always read `note`, also after success.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    /// The note code: 0 for nothing to report.
    public let note: Int32
    /// The text of the note, or `nil` when there is none.
    public var noteText: String? { RiceMathMie.noteText(note) }
    /// True when the note says that the result is unavailable (value and stdDev are NaN).
    public var isUnavailable: Bool { note & 255 == 2 }

    init(_ r: rm_measured_out) {
        value = r.value
        stdDev = r.std_dev
        note = r.note
    }
}

/// The `Float` form of `MeasuredResult`.
public struct MeasuredResultF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    public var noteText: String? { RiceMathMie.noteText(note) }
    public var isUnavailable: Bool { note & 255 == 2 }

    init(_ r: rm_measured_out_f32) {
        value = r.value
        stdDev = r.std_dev
        note = r.note
    }
}

/// A complex result with standard deviations.
public struct MeasuredComplexResult: Sendable, Equatable {
    public let re: MeasuredResult
    public let im: MeasuredResult

    init(_ r: rm_measured_complex_out) {
        re = MeasuredResult(r.re)
        im = MeasuredResult(r.im)
    }
}

/// The `Float` form of `MeasuredComplexResult`.
public struct MeasuredComplexResultF32: Sendable, Equatable {
    public let re: MeasuredResultF32
    public let im: MeasuredResultF32

    init(_ r: rm_measured_complex_out_f32) {
        re = MeasuredResultF32(r.re)
        im = MeasuredResultF32(r.im)
    }
}

/// The result of a `...Propagate` call: one entry for each output.
public struct PropagateResult: Sendable, Equatable {
    public let values: [Double]
    public let stdDevs: [Double]
    public let notes: [Int32]
    /// Row-major: one row for each output, one column for each input.
    public let gradient: [Double]
}

/// The kind of an error. The raw value is the kind number of the C library.
public enum MieErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case badStdDev = 6
    case badCorrelation = 7
    case unavailable = 8
}

/// An error from the C library, or from a check of the arguments before the call.
public struct MieError: Error, Sendable, Equatable, CustomStringConvertible {
    public let code: Int32
    public let kind: MieErrorKind
    public let kindName: String
    public let field: String
    public let reason: String
    /// The zero-based position of the argument, or -1 when the error names none.
    public let position: Int
    /// Bits 1, 2, 4, 8 and 16 mark `expected`, `found`, `index`, `expectedValue`, `foundValue`.
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    public var description: String { "\(kindName): \(field): \(reason)" }

    init(code: Int32, detail: rm_mie_error_detail) {
        self.code = code
        kind = MieErrorKind(rawValue: rm_mie_error_kind(code)) ?? .unknownError
        kindName = String(cString: rm_mie_error_kind_name(code))
        field = MieError.text(detail.field)
        reason = MieError.text(detail.reason)
        position = Int(code >> 8) - 1
        set = detail.set
        expected = detail.expected
        found = detail.found
        index = detail.index
        expectedValue = detail.expected_value
        foundValue = detail.found_value
    }

    init(field: String, reason: String) {
        code = Int32(MieErrorKind.invalidInput.rawValue)
        kind = .invalidInput
        kindName = "invalid_input"
        self.field = field
        self.reason = reason
        position = -1
        set = 0
        expected = 0
        found = 0
        index = 0
        expectedValue = 0
        foundValue = 0
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }
}

/// The version of the C library.
public func version() -> String {
    String(cString: rm_mie_version())
}

func check(_ code: Int32, _ detail: rm_mie_error_detail) throws {
    if code != 0 { throw MieError(code: code, detail: detail) }
}

func checkPropagate(
    _ values: [Double], _ stdDevs: [Double], _ correlation: [Double]?, inputs: Int
) throws {
    if values.count != inputs {
        throw MieError(field: "values", reason: "needs exactly \(inputs) numbers")
    }
    if stdDevs.count != inputs {
        throw MieError(field: "std_devs", reason: "needs exactly \(inputs) numbers")
    }
    if let correlation, correlation.count != inputs * inputs {
        throw MieError(field: "correlation", reason: "needs \(inputs * inputs) numbers")
    }
}

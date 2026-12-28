import XCTest
@testable import RiceMathMie

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheArgument() {
        XCTAssertThrowsError(try qExt(0.0, Complex(1.33, 0.0))) { error in
            guard let error = error as? MieError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.kindName, "invalid_input")
            XCTAssertEqual(error.field, "x")
            XCTAssertEqual(error.reason, "must be finite and between 2^-20 and 1e4")
            XCTAssertEqual(error.position, 0)
        }
    }

    func testFloatFormFailsLikeTheDoubleForm() {
        XCTAssertThrowsError(try terms(Float.nan)) { error in
            XCTAssertEqual((error as? MieError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try terms(1.0e9)) { error in
            XCTAssertEqual((error as? MieError)?.field, "x")
        }
    }

    func testBadStandardDeviation() {
        XCTAssertThrowsError(try rayleighPhaseU(Measured(0.5, stdDev: -1.0))) { error in
            XCTAssertEqual((error as? MieError)?.kind, .badStdDev)
        }
    }

    func testPropagateChecksTheArrayLengths() {
        XCTAssertThrowsError(try sizeParameterPropagate([0.5], [0.1])) { error in
            XCTAssertEqual((error as? MieError)?.field, "values")
        }
        XCTAssertThrowsError(try rayleighPhasePropagate([0.5], [0.1], correlation: [1.0, 0.0])) { error in
            XCTAssertEqual((error as? MieError)?.field, "correlation")
        }
    }

    func testMeanNeedsEqualLengths() {
        XCTAssertThrowsError(try meanQExt([1.0, 2.0], [1.0], Complex(1.33, 0.0))) { error in
            XCTAssertNotNil(error as? MieError)
        }
    }

    func testNoteIsReadAfterSuccess() throws {
        let result = try sizeParameterU(Measured(0.5, stdDev: 0.01), Measured(0.55), Measured(1.0))
        XCTAssertTrue(result.stdDev > 0 && result.value.isFinite)
        XCTAssertEqual(result.note, 0)
        XCTAssertNil(result.noteText)
        XCTAssertFalse(result.isUnavailable)
    }
}

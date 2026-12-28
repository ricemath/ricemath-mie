import XCTest
@testable import RiceMathMie

final class SmokeTests: XCTestCase {
    func testVersionIsNotEmpty() {
        XCTAssertFalse(version().isEmpty)
    }

    func testQuickStartNumbers() throws {
        let x = try sizeParameter(0.5, 0.55, 1.0)
        XCTAssertEqual(x, 5.711987, accuracy: 1e-6)
        let q = try qExt(x, Complex(1.33, 0.0))
        XCTAssertEqual(q, 3.926392, accuracy: 1e-6)
        XCTAssertEqual(try crossSection(q, 0.5), 3.083781, accuracy: 1e-6)
    }

    func testFloatAgreesWithDouble() throws {
        let d = try qExt(5.7, Complex(1.33, 0.01))
        let f = try qExt(Float(5.7), ComplexF32(1.33, 0.01))
        XCTAssertTrue(agrees(Double(f), d, relative: 1e-3))
    }

    func testEfficienciesAddUp() throws {
        let m = Complex(1.5, 0.1)
        let sca = try qSca(3.0, m)
        let absorbed = try qAbs(3.0, m)
        XCTAssertTrue(agrees(try qExt(3.0, m), sca + absorbed, relative: 1e-9))
        XCTAssertTrue(agrees(try singleScatteringAlbedo(3.0, m), sca / (sca + absorbed), relative: 1e-9))
    }

    func testCoefficientsHaveTheCountOfTheSeries() throws {
        let c = try coefficients(2.0, Complex(1.5, 0.0))
        XCTAssertFalse(c.a.isEmpty)
        XCTAssertEqual(c.a.count, c.b.count)
        XCTAssertLessThanOrEqual(c.a.count, try terms(2.0))
        let cf = try coefficients(Float(2.0), ComplexF32(1.5, 0.0))
        XCTAssertEqual(cf.a.count, c.a.count)
        XCTAssertEqual(try internalCoefficients(2.0, Complex(1.5, 0.0)).a.count, c.a.count)
    }

    func testMeanOverOneSizeIsTheSizeValue() throws {
        let m = Complex(1.33, 0.0)
        XCTAssertTrue(agrees(try meanQExt([4.0], [1.0], m), try qExt(4.0, m), relative: 1e-12))
    }

    func testAmplitudeAndPhase() throws {
        let m = Complex(1.33, 0.0)
        let s1 = try amplitudeS1(2.0, m, 0.5)
        XCTAssertTrue(s1.re.isFinite && s1.im.isFinite)
        XCTAssertTrue(try phaseFunction(2.0, m, 0.5) > 0)
        XCTAssertTrue(agrees(try henyeyGreensteinPhase(0.0, 0.3), 1.0 / (4.0 * Double.pi), relative: 1e-12))
    }

    func testMeasuredValueMatchesThePlainValue() throws {
        let plain = try sizeParameter(0.5, 0.55, 1.0)
        let measured = try sizeParameterU(Measured(0.5, stdDev: 0.01), Measured(0.55), Measured(1.0))
        XCTAssertEqual(measured.value, plain)
    }
}

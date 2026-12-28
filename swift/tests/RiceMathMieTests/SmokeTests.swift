import XCTest
@testable import RiceMathMie

final class SmokeTests: XCTestCase {
    func testVersion() { XCTAssertFalse(version().isEmpty) }
}

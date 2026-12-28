import Foundation
import XCTest
@testable import RiceMathMie

/// Collects the results of the threads.
private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [Int: [Double]] = [:]
    private var failures = 0

    func add(_ id: Int, _ values: [Double]) {
        lock.lock()
        stored[id] = values
        lock.unlock()
    }

    func fail() {
        lock.lock()
        failures += 1
        lock.unlock()
    }

    var snapshot: ([Int: [Double]], Int) {
        lock.lock()
        defer { lock.unlock() }
        return (stored, failures)
    }
}

final class ThreadTests: XCTestCase {
    private static func series(_ seed: Int) throws -> [Double] {
        (0..<100).map { step in
            let x = 1.0 + Double(seed) + Double(step) * 0.05
            return (try? qExt(x, Complex(1.33 + 0.01 * Double(seed), 0.001))) ?? .nan
        }
    }

    func testFourThreadsGiveTheSerialResults() throws {
        let serial = try (0..<4).map { try ThreadTests.series($0) }
        let results = Results()
        let group = DispatchGroup()
        for id in 0..<4 {
            group.enter()
            let thread = Thread {
                do { results.add(id, try ThreadTests.series(id)) } catch { results.fail() }
                group.leave()
            }
            thread.start()
        }
        group.wait()
        let (stored, failures) = results.snapshot
        XCTAssertEqual(failures, 0)
        XCTAssertEqual(stored.count, 4)
        for id in 0..<4 {
            XCTAssertEqual(stored[id], serial[id], "thread \(id)")
            XCTAssertFalse(serial[id].contains { $0.isNaN })
        }
    }
}

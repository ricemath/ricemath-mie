import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    private func wrapperSource() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathMie")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source files")
        return try files.map { try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    /// Function names with a reason, from `swift/not-in-this-package.tsv`.
    private func reasons() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try readRepoFile("swift/not-in-this-package.tsv").split(separator: "\n").dropFirst() {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            XCTAssertFalse(cells.count == 2 && cells[1].isEmpty, "no reason for \(line)")
            if cells.count == 2 { result[String(cells[0])] = String(cells[1]) }
        }
        return result
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "found no function in the C headers")
        let source = try wrapperSource()
        let reasons = try reasons()
        let missing = names.filter { !source.contains("\($0)(") && reasons[$0] == nil }
        XCTAssertTrue(
            missing.isEmpty,
            "no Swift call and no line in not-in-this-package.tsv for: \(missing.joined(separator: ", "))")
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names an unknown function \(name)")
        }
        print("coverage: \(names.count - reasons.count) C functions are called by the wrapper")
    }

    func testEveryHeaderFunctionHasALineOnThePage() throws {
        let page = try readRepoFile("swift/README.md")
        let reasons = try reasons()
        for name in try headerFunctions() where reasons[name] == nil {
            if name == "rm_mie_error_kind" || name == "rm_mie_error_kind_name" { continue }
            let swift = swiftBaseName(name)
            XCTAssertTrue(page.contains("| `\(swift)` |"), "the table of swift/README.md has no line for \(swift)")
        }
    }
}

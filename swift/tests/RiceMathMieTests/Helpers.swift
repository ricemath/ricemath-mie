import Foundation
import XCTest

/// The root of the repository, found from the path of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure, never a skip.
func readRepoFile(_ path: String, file: StaticString = #filePath, line: UInt = #line) throws -> String {
    let url = repoRoot.appendingPathComponent(path)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(url.path)", file: file, line: line)
        throw CocoaError(.fileReadNoSuchFile)
    }
    return text
}

/// The C function names of both headers, read when the test runs.
func headerFunctions() throws -> [String] {
    var names: [String] = []
    for header in ["capi/include/ricemath_mie.h", "capi/include/ricemath_mie_uncertain.h"] {
        for line in try readRepoFile(header).split(separator: "\n") {
            guard line.hasPrefix("int32_t rm_mie_") || line.hasPrefix("const char *rm_mie_") else {
                continue
            }
            if let open = line.firstIndex(of: "("),
               let start = line[..<open].range(of: "rm_mie_")?.lowerBound {
                names.append(String(line[start..<open]))
            }
        }
    }
    return names
}

/// The Swift name of a C function: the base name in lower camel case.
func swiftBaseName(_ cName: String) -> String {
    var base = String(cName.dropFirst("rm_mie_".count))
    for suffix in ["_f32_u", "_propagate", "_f32", "_u"] where base.hasSuffix(suffix) {
        base = String(base.dropLast(suffix.count))
        break
    }
    let parts = base.split(separator: "_").map(String.init)
    return parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
}

/// Whether two numbers agree to a relative tolerance, with a floor for numbers near 0.
func agrees(_ got: Double, _ want: Double, relative: Double, floor: Double = 1e-12) -> Bool {
    abs(got - want) <= relative * max(abs(want), floor)
}

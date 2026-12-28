import Foundation
import XCTest

/// The root of the repository: this file is at swift/tests/RiceMathTeos10Tests/.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Reads a text file of the repository. A missing file is a failure, never a skip.
func readRepoFile(_ path: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(path), encoding: .utf8)
}

func number(_ text: String) -> Double {
    Double(text.lowercased()) ?? Double.nan
}

let headerFiles = [
    "capi/include/ricemath_teos10.h",
    "capi/include/ricemath_teos10_bulk.h",
    "capi/include/ricemath_teos10_measured.h",
    "capi/include/ricemath_teos10_propagate.h",
    "capi/include/ricemath_teos10_uncertain.h",
]

/// The names of the functions that the C headers declare, read when the test runs.
func headerFunctionNames() throws -> [String] {
    var names: [String] = []
    let pattern = try NSRegularExpression(
        pattern: #"^(?:const char \*|int32_t |int64_t |size_t |void )\s*(rm_teos10_\w+)\("#,
        options: [.anchorsMatchLines])
    for file in headerFiles {
        let text = try readRepoFile(file)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}

/// The tab-separated lines of a data file, without comment lines.
func dataRows(_ path: String) throws -> [[String]] {
    try readRepoFile(path).split(separator: "\n", omittingEmptySubsequences: true)
        .filter { !$0.hasPrefix("#") }
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

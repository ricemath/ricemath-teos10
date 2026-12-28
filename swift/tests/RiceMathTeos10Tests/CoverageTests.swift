import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    private func wrapperSource() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathTeos10")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
        XCTAssertFalse(files.isEmpty, "no Swift source file in swift/Sources/RiceMathTeos10")
        return try files.map { try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    private func reasons() throws -> [String: String] {
        var found: [String: String] = [:]
        for row in try dataRows("swift/not-in-this-package.tsv") {
            XCTAssertEqual(row.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason")
            if row.count == 2 {
                XCTAssertFalse(row[1].isEmpty, "\(row[0]) has no reason")
                found[row[0]] = row[1]
            }
        }
        return found
    }

    func testEachHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "the headers gave no function name")
        let source = try wrapperSource()
        let reasons = try reasons()
        var missing: [String] = []
        for name in names where !source.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing.joined(separator: ", "))")
        for (name, reason) in reasons {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which no header declares")
            XCTAssertFalse(source.contains("\(name)("), "\(name) has a call and a reason (\(reason)): remove one")
        }
        print("COVERAGE: \(names.count - reasons.count) functions called, \(reasons.count) with a reason")
    }
}

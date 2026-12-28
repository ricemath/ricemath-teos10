import RiceMathTeos10
import XCTest

/// Replays the data files that the Java tests replay, with the same tolerances.
final class ReplayTests: XCTestCase {
    /// Functions that take arrays: the data files hold one number for each argument.
    private static let arrayFunctions: Set<String> = [
        "n_squared_profile", "turner_profile", "geo_strf_dyn_height_trapz",
        "geo_strf_montgomery_trapz",
    ]

    private func call(_ name: String, f32: Bool, orders: [UInt32], args: [Double]) throws -> [Double]? {
        f32 ? try replayPlainF32(name, orders: orders, args: args)
            : try replayPlain(name, orders: orders, args: args)
    }

    /// Replays one values file; returns the number of rows and adds the names to `seen`.
    private func replayValues(_ file: String, f32: Bool, seen: inout Set<String>) throws -> Int {
        let eps = f32 ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var column: [String: Int] = [:]
        var rows = 0
        var failures: [String] = []
        for c in try dataRows("tests/fixtures/" + file) {
            if c[0] == "function" {
                for (i, name) in c.enumerated() { column[name] = i }
                continue
            }
            rows += 1
            let fn = c[0]
            seen.insert(fn)
            let variant = c[column["variant"]!]
            let orders = variant == "-" ? [] : variant.split(separator: ",").map { UInt32($0)! }
            var args: [Double] = []
            for i in 1...7 where c[column["a\(i)"]!] != "-" { args.append(number(c[column["a\(i)"]!])) }
            let at = "\(file) \(fn) \(variant) \(args)"
            var result: [Double]?
            var thrown: Teos10Error?
            do {
                result = try call(fn, f32: f32, orders: orders, args: args)
            } catch let e as Teos10Error {
                thrown = e
            }
            if result == nil && thrown == nil {
                failures.append("\(at): no Swift call")
                continue
            }
            let error = c[column["error"]!]
            if error != "-" {
                let want: Teos10ErrorKind = error == "NoValue" ? .noValue : .invalidInput
                if thrown?.kind != want { failures.append("\(at): expected \(error)") }
                continue
            }
            if let thrown { failures.append("\(at): unexpected \(thrown)"); continue }
            guard let values = result, values.count == 1 else { failures.append("\(at): not one result"); continue }
            let y = values[0]
            let o = number(c[column["o"]!])
            let bound = number(c[column["k"]!]) * eps * number(c[column["scale"]!])
            if !(abs(y - o) <= bound) { failures.append("\(at): y=\(y) o=\(o) bound=\(bound)") }
            let xs = c[column["x"]!]
            if xs != "-" {
                let x = number(xs)
                if !(abs(y - x) <= bound + abs(x - o)) { failures.append("\(at): y=\(y) x=\(x) (route X)") }
            }
        }
        XCTAssertTrue(failures.isEmpty, "\(failures.count) failures, first: \(failures.prefix(10))")
        XCTAssertGreaterThan(rows, 0, "no row in \(file)")
        return rows
    }

    private func replayAir(f32: Bool) throws -> Int {
        let eps = f32 ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var rows = 0
        for c in try dataRows("tests/data/" + (f32 ? "freezing_air_f32.tsv" : "freezing_air.tsv"))
        where c[0] != "function" {
            rows += 1
            let args = [number(c[1]), number(c[2]), number(c[3])]
            do {
                let r = try call(c[0], f32: f32, orders: [], args: args)
                let y = try XCTUnwrap(r?.first)
                XCTAssertEqual(c[4], "-", "\(c) gave \(y)")
                XCTAssertLessThanOrEqual(abs(y - number(c[5])), number(c[7]) * eps * number(c[6]), "\(c)")
            } catch let e as Teos10Error {
                XCTAssertEqual(c[4], "InvalidInput:" + e.field, "\(c)")
                XCTAssertEqual(e.kind, .invalidInput, "\(c)")
            }
        }
        XCTAssertEqual(rows, 110, "rows of the freezing air file")
        return rows
    }

    func testReplayOfTheValueFilesAndTheAirFiles() throws {
        var seen = Set<String>()
        let d = try replayValues("values.tsv", f32: false, seen: &seen)
        let f = try replayValues("values_f32.tsv", f32: true, seen: &seen)
        let a = try replayAir(f32: false) + replayAir(f32: true)
        print("REPLAY: \(d) double rows, \(f) float rows, \(a) freezing air rows")
        let all = try headerFunctionNames()
            .filter { !$0.hasSuffix("_f32") && !$0.hasSuffix("_u") && !$0.contains("_propagate")
                && !$0.contains("_bulk_") }
            .map { String($0.dropFirst("rm_teos10_".count)) }
            .filter { !["error_kind", "error_kind_name", "version"].contains($0) }
        for name in all.sorted() where !seen.contains(name) && !name.hasSuffix("freezing_air") {
            let why = Self.arrayFunctions.contains(name)
                ? "it takes arrays, and the data files hold one number for each argument"
                : "the value files have no row for it"
            print("NO-REPLAY-DATA \(name): \(why)")
        }
    }

    func testReplayOfTheUncertainReference() throws {
        let spread = 0.01
        let rows = try dataRows("tests/data/uncertain_reference.tsv").dropFirst()
        var count = 0
        for f in rows {
            var fn = f[0]
            let sw = fn.hasPrefix("sw:")
            var orders: [UInt32] = []
            if sw {
                fn.removeFirst(3)
            } else if fn.hasPrefix("gibbs_ice_") {
                orders = fn.dropFirst(10).split(separator: "_").map { UInt32($0)! }
                fn = "gibbs_ice"
            }
            let nIn = sw || fn == "pt_from_t_ice" ? 3 : 2
            let want = (0..<nIn).map { Double(f[5 + $0])! }
            let scale = want.map(abs).max()!
            let wantValue = Double(f[4])!
            let values = (0..<nIn).map { Double(f[1 + $0])! }
            let r = try XCTUnwrap(
                try replayPropagate(fn, orders: orders, value: values,
                                    stdDev: [Double](repeating: spread, count: nIn)),
                "no Swift propagate call for \(f[0])")
            let gradient = try XCTUnwrap(r.gradient, "no gradient for \(f[0])")
            var variance = 0.0
            for i in 0..<nIn {
                XCTAssertLessThanOrEqual(abs(gradient[i] - want[i]), 1e-9 * abs(want[i]) + 1e-11 * scale,
                                         "\(f[0]) gradient \(i)")
                variance += want[i] * want[i] * spread * spread
            }
            XCTAssertLessThanOrEqual(abs(r.values[0] - wantValue), 1e-9 * abs(wantValue) + 1e-12,
                                     "\(f[0]) value")
            let wantStd = variance.squareRoot()
            XCTAssertLessThanOrEqual(abs(r.stdDevs[0] - wantStd), 1e-9 * wantStd + 1e-11 * scale * spread,
                                     "\(f[0]) stdDev")
            count += 1
        }
        XCTAssertEqual(count, 14 * 5 + 6 * 5 + 5 + 10 + 14 * 5)
        print("UNCERTAIN REPLAY: \(count) rows")
    }
}

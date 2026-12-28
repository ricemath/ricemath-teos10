import RiceMathTeos10
import XCTest

final class BulkTests: XCTestCase {
    func testBulkRowsEqualPlainCalls() throws {
        let sa = [35.0, 35.0, -1.0, 35.0]
        let ct = [10.0, -5.0, 10.0, 20.0]
        let p = [0.0, 1000.0, 0.0, 4000.0]
        let r = try Bulk.call("rho", inputs: [sa, ct, p])
        XCTAssertEqual(r.outputs.count, 1)
        for i in 0..<4 {
            if i == 2 {
                XCTAssertNotEqual(r.status[i], 0)
                XCTAssertTrue(r.outputs[0][i].isNaN)
                continue
            }
            XCTAssertEqual(r.status[i], 0)
            XCTAssertEqual(r.outputs[0][i].bitPattern, try Teos10.rho(sa[i], ct[i], p[i]).bitPattern)
        }
    }

    func testConstantColumnAndErrors() throws {
        let r = try Bulk.call("rho", inputs: [[35.0], [1.0, 5.0, 9.0], [0.0]])
        XCTAssertEqual(r.outputs[0].count, 3)
        XCTAssertThrowsError(try Bulk.call("no_such_function", inputs: [[1.0]]))
        XCTAssertThrowsError(try Bulk.call("rho", inputs: [[1.0], [1.0]]))
    }

    func testStatisticsAndMerge() throws {
        let sa = [35.0, 35.0, 35.0, 35.0]
        let ct = [1.0, 5.0, 9.0, 13.0]
        let (r, s) = try Bulk.callStats("rho", inputs: [sa, ct, [0.0]], limits: [1026.0],
                                        histogram: (low: 1020.0, high: 1030.0, bins: 5))
        XCTAssertEqual(s.summary.count, 4)
        XCTAssertEqual(s.summary.failed, 0)
        XCTAssertEqual(s.summary.maxValue, r.outputs[0].max())
        XCTAssertEqual(s.limits.count, 1)
        XCTAssertEqual(s.limits[0].below + s.limits[0].atOrAbove, 4)
        XCTAssertEqual(s.histogram?.reduce(0, +) ?? 0 + s.histogramBelow + s.histogramAbove, 4)
        let both = try s.summary.merged(with: s.summary)
        XCTAssertEqual(both.count, 8)
    }
}

import RiceMathTeos10
import XCTest

final class MeasuredTests: XCTestCase {
    func testMeasuredAgreesWithPropagate() throws {
        let sa = Measured(value: 35.0, stdDev: 0.01)
        let ct = Measured(value: 10.0, stdDev: 0.02)
        let p = Measured(value: 1000.0, stdDev: 1.0)
        let m: MeasuredOut<Double> = try Teos10.rhoT(sa, ct, p)
        let q = try Teos10.rhoTPropagate(value: [35.0, 10.0, 1000.0], stdDev: [0.01, 0.02, 1.0])
        XCTAssertEqual(m.value, try Teos10.rhoT(35.0, 10.0, 1000.0))
        XCTAssertEqual(m.stdDev, q.stdDevs[0], accuracy: 1e-12)
        XCTAssertNil(m.note)
        XCTAssertNil(q.gradient)
    }

    func testFloatMeasuredAndPair() throws {
        let m = try Teos10.rhoT(Measured<Float>.exact(35), Measured<Float>.exact(10), Measured<Float>.exact(1000))
        XCTAssertEqual(m.stdDev, 0)
        let pair = try Teos10.ctFirstDerivatives(35.0, 10.0)
        XCTAssertTrue(pair.first.isFinite && pair.second.isFinite)
    }

    func testBadStdDevThrows() {
        XCTAssertThrowsError(try Teos10.rhoT(Measured(value: 35.0, stdDev: -1.0),
                                             Measured(value: 10.0, stdDev: 0.0),
                                             Measured(value: 0.0, stdDev: 0.0)))
    }
}

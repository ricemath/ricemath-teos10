import RiceMathTeos10
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try Teos10.rhoT(-1.0, 10.0, 0.0)) { error in
            guard let e = error as? Teos10Error else { return XCTFail("wrong error type \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "sa")
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertFalse(e.kindName.isEmpty)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try Teos10.rhoT(Float(-1), Float(10), Float(0))) { error in
            XCTAssertEqual((error as? Teos10Error)?.kind, .invalidInput)
        }
    }

    func testPropagateChecksTheLengths() {
        XCTAssertThrowsError(try Teos10.rhoTPropagate(value: [35.0], stdDev: [0.1])) { error in
            XCTAssertEqual((error as? Teos10Error)?.kind, .invalidInput)
        }
    }

    func testProfileChecksTheLengths() {
        XCTAssertThrowsError(try Teos10.turnerProfile([35.0, 35.0], [10.0], [0.0, 10.0]))
    }

    func testVersion() {
        XCTAssertFalse(Teos10.version().isEmpty)
    }
}

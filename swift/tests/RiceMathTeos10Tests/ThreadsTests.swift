import Dispatch
import RiceMathTeos10
import XCTest

final class ThreadsTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let want = try Teos10.rhoT(35.0, 10.0, 1000.0)
        let results = UnsafeMutablePointer<Double>.allocate(capacity: 4)
        results.initialize(repeating: 0, count: 4)
        defer { results.deallocate() }
        let slots = results
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            var last = 0.0
            for _ in 0..<2000 {
                last = (try? Teos10.rhoT(35.0, 10.0, 1000.0)) ?? Double.nan
            }
            slots[index] = last
        }
        for i in 0..<4 {
            XCTAssertEqual(results[i].bitPattern, want.bitPattern, "thread \(i)")
        }
    }
}

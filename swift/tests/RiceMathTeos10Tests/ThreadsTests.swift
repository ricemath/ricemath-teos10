import Dispatch
import Foundation
import RiceMathTeos10
import XCTest

/// A list of results that four threads write; the lock makes it safe.
private final class Slots: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Double](repeating: 0, count: 4)

    func set(_ index: Int, _ value: Double) {
        lock.lock()
        defer { lock.unlock() }
        values[index] = value
    }

    func all() -> [Double] {
        lock.lock()
        defer { lock.unlock() }
        return values
    }
}

final class ThreadsTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let want = try Teos10.rhoT(35.0, 10.0, 1000.0)
        let slots = Slots()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            var last = 0.0
            for _ in 0..<2000 {
                last = (try? Teos10.rhoT(35.0, 10.0, 1000.0)) ?? Double.nan
            }
            slots.set(index, last)
        }
        for (i, value) in slots.all().enumerated() {
            XCTAssertEqual(value.bitPattern, want.bitPattern, "thread \(i)")
        }
    }
}

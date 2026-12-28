import Dispatch
import Foundation
import XCTest
@testable import RiceMathNbody

final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Int: [Double]] = [:]

    func set(_ index: Int, _ value: [Double]) {
        lock.lock()
        values[index] = value
        lock.unlock()
    }

    func get(_ index: Int) -> [Double]? {
        lock.lock()
        defer { lock.unlock() }
        return values[index]
    }
}

final class ThreadTests: XCTestCase {
    static func run(_ seed: Int) -> [Double] {
        let mu: [Double] = [1.0, 0.001, 0.0005 * Double(seed + 1)]
        var pos: [Double] = [0, 0, 0, 1, 0, 0, 0, 2, 0]
        var vel: [Double] = [0, 0, 0, 0, 1, 0, 1, 0, 0]
        for _ in 0..<200 {
            do {
                try leapfrogKdk(mu: mu, pos: &pos, vel: &vel, softening: 0.01, dt: 0.001, steps: 50)
            } catch {
                return []
            }
        }
        return pos + vel
    }

    /// Given four threads with separate arrays, when they run together, then each result equals the serial one.
    func testFourThreads() {
        let serial = (0..<4).map { ThreadTests.run($0) }
        let results = Results()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            results.set(index, ThreadTests.run(index))
        }
        for index in 0..<4 {
            XCTAssertFalse(serial[index].isEmpty)
            XCTAssertEqual(results.get(index), serial[index], "thread \(index)")
        }
    }
}

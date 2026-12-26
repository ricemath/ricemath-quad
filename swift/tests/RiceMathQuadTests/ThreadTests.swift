import Foundation
import XCTest
import RiceMathQuad

final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Double] = []
    func add(_ v: Double) { lock.lock(); values.append(v); lock.unlock() }
    var all: [Double] { lock.lock(); defer { lock.unlock() }; return values }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsSolveAtTheSameTime() {
        let collector = Collector()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            for _ in 0..<200 {
                let power = Double(index + 1)
                let result = try? Quad.qags({ (x: Double) in pow(x, power) }, 0, 1)
                let single = try? Quad.qags({ (x: Float) in x * x }, 0, 1)
                collector.add((result?.value ?? .nan) - 1 / (power + 1))
                collector.add(Double((single?.value ?? .nan) - 1.0 / 3.0))
            }
        }
        XCTAssertEqual(collector.all.count, 1600)
        XCTAssertTrue(collector.all.allSatisfy { abs($0) < 1e-5 }, "a result of a thread is wrong")
    }
}

import XCTest
import RiceMathQuad

struct MyError: Error, Equatable { let tag: Int }

final class ErrorTests: XCTestCase {
    func testWrongPairGivesKindAndField() {
        XCTAssertThrowsError(try Quad.qag({ (x: Double) in x }, 0, 1, pair: 0)) { error in
            guard let e = error as? QuadError else { return XCTFail("not a QuadError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "pair")
            XCTAssertEqual(e.code & 255, 3)
            XCTAssertGreaterThan(e.code, 255)
            XCTAssertNotNil(e.position)
        }
    }

    func testWrongLimitInFloat() {
        XCTAssertThrowsError(try Quad.qags({ (x: Float) in x }, 0, 1, limit: 7)) { error in
            let e = error as? QuadError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "limit")
        }
    }

    func testNonFiniteValueNamesF() {
        XCTAssertThrowsError(try Quad.qags({ (_: Double) in Double.nan }, 0, 1)) { error in
            let e = error as? QuadError
            XCTAssertEqual(e?.kind, .nonFiniteValue)
            XCTAssertEqual(e?.field, "f")
        }
    }

    func testEmptyInput() {
        XCTAssertThrowsError(try Quad.trapezoid([Double](), 0.5)) { error in
            XCTAssertEqual((error as? QuadError)?.kind, .invalidInput)
        }
    }

    func testArrayLengthMismatchIsAnError() {
        XCTAssertThrowsError(try Quad.trapezoidX([0, 1, 2] as [Double], [0, 1] as [Double])) { error in
            let e = error as? QuadError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "y")
        }
    }

    func testClosureErrorIsKeptAndThrownAfterTheSolveStops() {
        var calls = 0
        XCTAssertThrowsError(try Quad.qags({ (x: Double) throws -> Double in
            calls += 1
            if calls == 3 { throw MyError(tag: 42) }
            return x
        }, 0, 1)) { error in
            XCTAssertEqual(error as? MyError, MyError(tag: 42))
        }
        XCTAssertEqual(calls, 3, "the closure is not called after its error")
    }

    func testClosureErrorInFloatAndInManyVariables() {
        XCTAssertThrowsError(try Quad.romberg({ (_: Float) throws -> Float in throw MyError(tag: 1) }, 0, 1)) { error in
            XCTAssertEqual(error as? MyError, MyError(tag: 1))
        }
        XCTAssertThrowsError(try Quad.cubature({ (_: [Double]) throws -> Double in throw MyError(tag: 2) }, [0, 0], [1, 1])) { error in
            XCTAssertEqual(error as? MyError, MyError(tag: 2))
        }
    }

    func testProcessGoesOnAfterAnError() throws {
        _ = try? Quad.qag({ (x: Double) in x }, 0, 1, pair: 0)
        XCTAssertEqual(try Quad.qags({ (x: Double) in x }, 0, 1).value, 0.5, accuracy: 1e-12)
    }
}

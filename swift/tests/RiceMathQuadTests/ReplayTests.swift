import Foundation
import XCTest
import RiceMathQuad

// Replays the data of the Java replay test (catalog_results.tsv) with the same tolerance:
// the exact bits of each result, in both precisions.

private typealias CatalogD = @convention(c) (Double, UnsafeMutableRawPointer?) -> Double
private typealias CatalogF = @convention(c) (Float, UnsafeMutableRawPointer?) -> Float

private func symbol(_ name: String) throws -> UnsafeMutableRawPointer {
    guard let handle = dlopen(nil, RTLD_NOW), let sym = dlsym(handle, name) else {
        throw ReplayError.missing("symbol \(name) (build the C library with --features catalog)")
    }
    return sym
}

private enum ReplayError: Error { case missing(String), bad(String) }

private func double(_ bits: String) -> Double { Double(bitPattern: UInt64(bits, radix: 16)!) }
private func float(_ bits: String) -> Float { Float(bitPattern: UInt32(bits, radix: 16)!) }
private func hex(_ v: Double) -> String { let s = String(v.bitPattern, radix: 16); return String(repeating: "0", count: 16 - s.count) + s }
private func hex(_ v: Float) -> String { let s = String(v.bitPattern, radix: 16); return String(repeating: "0", count: 8 - s.count) + s }
private func doubles(_ text: String) -> [Double] { text == "-" ? [] : text.split(separator: ",").map { double(String($0)) } }
private func floats(_ text: String) -> [Float] { text == "-" ? [] : text.split(separator: ",").map { float(String($0)) } }

private func fields(_ r: Integral<Double>) -> [String] { [hex(r.value), hex(r.abserr), String(r.evaluations), String(r.steps), String(r.status.rawValue)] }
private func fields(_ r: Integral<Float>) -> [String] { [hex(r.value), hex(r.abserr), String(r.evaluations), String(r.steps), String(r.status.rawValue)] }

final class ReplayTests: XCTestCase {
    func testReplayOfTheCatalog() throws {
        let path = ProcessInfo.processInfo.environment["RICEMATH_QUAD_REPLAY"]
            ?? repoRoot.appendingPathComponent("target/swift/catalog_results.tsv").path
        let text = try String(contentsOfFile: path, encoding: .utf8)
        let catalogD = unsafeBitCast(try symbol("rm_quad_catalog_f"), to: CatalogD.self)
        let catalogF = unsafeBitCast(try symbol("rm_quad_catalog_f_f32"), to: CatalogF.self)
        let problem = UnsafeMutablePointer<UInt32>.allocate(capacity: 1)
        defer { problem.deallocate() }
        let ctx = UnsafeMutableRawPointer(problem)
        let fD: (Double) -> Double = { catalogD($0, ctx) }
        let fF: (Float) -> Float = { catalogF($0, ctx) }

        var problems: [String: [String]] = [:]
        var routines = Set<String>()
        var count = 0
        var expected = -1
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
            XCTAssertLessThan(expected, 0, "data after END")
            let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if row[0] == "P" { problems[row[1]] = row; continue }
            if row[0] == "END" { expected = Int(row[1])!; continue }
            let single = row[1] == "f32"
            var name = ""
            var codeIndex = 0
            var run: () throws -> [String] = { [] }
            if row[0] == "C" {
                name = row[3]
                let p = try XCTUnwrap(problems[row[2]])
                problem.pointee = UInt32(row[2])!
                let a = double(p[4]), b = double(p[5])
                let pair: UInt32 = 2, limit: UInt32 = 50
                codeIndex = 7
                if single {
                    let o = Options<Float>(epsabs: float(row[4]), epsrel: float(row[5]), maxEvaluations: UInt32(row[6])!)
                    let (fa, fb) = (Float(a), Float(b))
                    run = {
                        switch name {
                        case "qag": return fields(try Quad.qag(fF, fa, fb, pair: pair, limit: limit, options: o))
                        case "qags": return fields(try Quad.qags(fF, fa, fb, limit: limit, options: o))
                        case "qagi": return fields(try Quad.qagi(fF, fa, fb, limit: limit, options: o))
                        case "tanh_sinh": return fields(try Quad.tanhSinh(fF, fa, fb, options: o))
                        case "exp_sinh": return fields(try Quad.expSinh(fF, fa, fb, options: o))
                        case "sinh_sinh": return fields(try Quad.sinhSinh(fF, options: o))
                        case "romberg": return fields(try Quad.romberg(fF, fa, fb, options: o))
                        case "adaptive_simpson": return fields(try Quad.adaptiveSimpson(fF, fa, fb, options: o))
                        default: throw ReplayError.bad("routine \(name)")
                        }
                    }
                } else {
                    let o = Options<Double>(epsabs: double(row[4]), epsrel: double(row[5]), maxEvaluations: UInt32(row[6])!)
                    run = {
                        switch name {
                        case "qag": return fields(try Quad.qag(fD, a, b, pair: pair, limit: limit, options: o))
                        case "qags": return fields(try Quad.qags(fD, a, b, limit: limit, options: o))
                        case "qagi": return fields(try Quad.qagi(fD, a, b, limit: limit, options: o))
                        case "tanh_sinh": return fields(try Quad.tanhSinh(fD, a, b, options: o))
                        case "exp_sinh": return fields(try Quad.expSinh(fD, a, b, options: o))
                        case "sinh_sinh": return fields(try Quad.sinhSinh(fD, options: o))
                        case "romberg": return fields(try Quad.romberg(fD, a, b, options: o))
                        case "adaptive_simpson": return fields(try Quad.adaptiveSimpson(fD, a, b, options: o))
                        default: throw ReplayError.bad("routine \(name)")
                        }
                    }
                }
            } else if row[0] == "S" {
                name = row[2]
                codeIndex = 6
                if single {
                    let dx = row[3] == "-" ? 0 : float(row[3]), x = floats(row[4]), y = floats(row[5])
                    run = {
                        switch name {
                        case "trapezoid": return [hex(try Quad.trapezoid(y, dx))]
                        case "trapezoid_x": return [hex(try Quad.trapezoidX(x, y))]
                        case "simpson": return [hex(try Quad.simpson(y, dx))]
                        default: throw ReplayError.bad("routine \(name)")
                        }
                    }
                } else {
                    let dx = row[3] == "-" ? 0 : double(row[3]), x = doubles(row[4]), y = doubles(row[5])
                    run = {
                        switch name {
                        case "trapezoid": return [hex(try Quad.trapezoid(y, dx))]
                        case "trapezoid_x": return [hex(try Quad.trapezoidX(x, y))]
                        case "simpson": return [hex(try Quad.simpson(y, dx))]
                        default: throw ReplayError.bad("routine \(name)")
                        }
                    }
                }
            } else if row[0] == "Q" {
                name = "epsilon_limit"
                codeIndex = 3
                if single {
                    let t = floats(row[2])
                    run = { let r = try Quad.epsilonLimit(t); return [hex(r.value), hex(r.abserr)] }
                } else {
                    let t = doubles(row[2])
                    run = { let r = try Quad.epsilonLimit(t); return [hex(r.value), hex(r.abserr)] }
                }
            } else {
                XCTFail("unknown row type \(row[0])")
                continue
            }
            routines.insert(name + row[1])
            var code = 0
            var actual: [String] = []
            do { actual = try run() } catch let e as QuadError { code = Int(e.kind.rawValue) }
            XCTAssertEqual(code, Int(row[codeIndex])!, "code of \(line)")
            if code == 0 { XCTAssertEqual(actual, Array(row[(codeIndex + 1)...]), "result of \(line)") }
            count += 1
        }
        XCTAssertGreaterThan(count, 0, "no result was compared")
        XCTAssertEqual(count, expected, "incomplete replay: \(count) compared, END says \(expected)")
        XCTAssertGreaterThan(routines.count, 0)
        print("Swift replay: \(count) compared results, \(routines.count) routine and precision pairs, exact bits")
    }
}

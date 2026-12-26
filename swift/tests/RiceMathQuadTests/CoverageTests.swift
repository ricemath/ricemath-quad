import XCTest
import RiceMathQuad

final class CoverageTests: XCTestCase {
    static let xD: [Double] = [0, 1, 2.5, 3, 4, 5, 6, 7]
    static let yD: [Double] = [1, 2, 1.5, 3, 2, 4, 3.5, 1]
    static let uD = [Double](repeating: 0.1, count: 8)
    static let covD: [Double] = (0..<64).map { $0 % 9 == 0 ? 0.01 : 0 }
    static let termsD: [Double] = [1.0, 0.5, 0.8333333333333333, 0.5833333333333333, 0.7833333333333333, 0.6166666666666666, 0.7595238095238095]
    static let triD: [Double] = [0, 0, 1, 0, 0, 1]
    static let tetD: [Double] = [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1]

    /// One Swift call for each base name of the C functions; the Bool selects the Float form.
    func makeCalls() -> [String: (Bool) throws -> Double] {
        let x = Self.xD, y = Self.yD, u = Self.uD, cov = Self.covD, terms = Self.termsD, tri = Self.triD, tet = Self.tetD
        let xF = x.map(Float.init), yF = y.map(Float.init), uF = u.map(Float.init), covF = cov.map(Float.init)
        let termsF = terms.map(Float.init), triF = tri.map(Float.init), tetF = tet.map(Float.init)
        let sq: (Double) -> Double = { $0 * $0 }, sqF: (Float) -> Float = { $0 * $0 }
        let dec: (Double) -> Double = { exp(-$0) }, decF: (Float) -> Float = { exp(-$0) }
        let gau: (Double) -> Double = { exp(-$0 * $0) }, gauF: (Float) -> Float = { exp(-$0 * $0) }
        let one: (Double) -> Double = { _ in 1 }, oneF: (Float) -> Float = { _ in 1 }
        let ovr: (Double) -> Double = { 1 / (1 + $0) }, ovrF: (Float) -> Float = { 1 / (1 + $0) }
        let xy: ([Double]) -> Double = { $0[0] * $0[1] }, xyF: ([Float]) -> Float = { $0[0] * $0[1] }
        let sum: ([Double]) -> Double = { $0[0] + $0[1] + $0[2] }, sumF: ([Float]) -> Float = { $0[0] + $0[1] + $0[2] }
        func d(_ v: Float) -> Double { Double(v) }
        return [
            "gauss_legendre": { s in try s ? d(Quad.gaussLegendre(sqF, 0, 1, 5)) : Quad.gaussLegendre(sq, 0, 1, 5) },
            "gauss_kronrod": { s in try s ? d(Quad.gaussKronrod(sqF, 0, 1).result) : Quad.gaussKronrod(sq, 0, 1).result },
            "qag": { s in try s ? d(Quad.qag(sqF, 0, 1).value) : Quad.qag(sq, 0, 1).value },
            "qags": { s in try s ? d(Quad.qags(sqF, 0, 1).value) : Quad.qags(sq, 0, 1).value },
            "qagi": { s in try s ? d(Quad.qagi(decF, 0, .infinity).value) : Quad.qagi(dec, 0, .infinity).value },
            "cauchy_pv": { s in try s ? d(Quad.cauchyPv(oneF, -1, 2, 0.5).value) : Quad.cauchyPv(one, -1, 2, 0.5).value },
            "cauchy_pv_infinite": { s in try s ? d(Quad.cauchyPvInfinite(gauF, 0).value) : Quad.cauchyPvInfinite(gau, 0).value },
            "qagp": { s in try s ? d(Quad.qagp(sqF, 0, 1, [0.3, 0.6]).value) : Quad.qagp(sq, 0, 1, [0.3, 0.6]).value },
            "tanh_sinh": { s in try s ? d(Quad.tanhSinh(sqF, 0, 1).value) : Quad.tanhSinh(sq, 0, 1).value },
            "exp_sinh": { s in try s ? d(Quad.expSinh(decF, 0, .infinity).value) : Quad.expSinh(dec, 0, .infinity).value },
            "sinh_sinh": { s in try s ? d(Quad.sinhSinh(gauF).value) : Quad.sinhSinh(gau).value },
            "romberg": { s in try s ? d(Quad.romberg(sqF, 0, 1).value) : Quad.romberg(sq, 0, 1).value },
            "adaptive_simpson": { s in try s ? d(Quad.adaptiveSimpson(sqF, 0, 1).value) : Quad.adaptiveSimpson(sq, 0, 1).value },
            "ooura_sin": { s in try s ? d(Quad.oouraSin(ovrF, 1).value) : Quad.oouraSin(ovr, 1).value },
            "ooura_cos": { s in try s ? d(Quad.oouraCos(ovrF, 1).value) : Quad.oouraCos(ovr, 1).value },
            "filon_sin": { s in try s ? d(Quad.filonSin(sqF, 0, 1, 10).value) : Quad.filonSin(sq, 0, 1, 10).value },
            "filon_cos": { s in try s ? d(Quad.filonCos(sqF, 0, 1, 10).value) : Quad.filonCos(sq, 0, 1, 10).value },
            "cubature": { s in try s ? d(Quad.cubature(xyF, [0, 0], [1, 1]).value) : Quad.cubature(xy, [0, 0], [1, 1]).value },
            "triangle_sym2": { s in try s ? d(Quad.triangleSym2(xyF, triF)) : Quad.triangleSym2(xy, tri) },
            "tetrahedron_sym2": { s in try s ? d(Quad.tetrahedronSym2(sumF, tetF)) : Quad.tetrahedronSym2(sum, tet) },
            "triangle_gauss": { s in try s ? d(Quad.triangleGauss(xyF, triF, order: 3)) : Quad.triangleGauss(xy, tri, order: 3) },
            "tetrahedron_gauss": { s in try s ? d(Quad.tetrahedronGauss(sumF, tetF, order: 3)) : Quad.tetrahedronGauss(sum, tet, order: 3) },
            "trapezoid": { s in try s ? d(Quad.trapezoid(yF, 0.5)) : Quad.trapezoid(y, 0.5) },
            "trapezoid_x": { s in try s ? d(Quad.trapezoidX(xF, yF)) : Quad.trapezoidX(x, y) },
            "simpson": { s in try s ? d(Quad.simpson(yF, 0.5)) : Quad.simpson(y, 0.5) },
            "simpson_x": { s in try s ? d(Quad.simpsonX(xF, yF)) : Quad.simpsonX(x, y) },
            "weights_trapezoid_x": { s in try s ? d(Quad.weightsTrapezoidX(xF).reduce(0, +)) : Quad.weightsTrapezoidX(x).reduce(0, +) },
            "cumulative_trapezoid_x": { s in try s ? d(Quad.cumulativeTrapezoidX(xF, yF).last!) : Quad.cumulativeTrapezoidX(x, y).last! },
            "cumulative_trapezoid": { s in try s ? d(Quad.cumulativeTrapezoid(yF, 0.5).last!) : Quad.cumulativeTrapezoid(y, 0.5).last! },
            "weights_simpson_x": { s in try s ? d(Quad.weightsSimpsonX(xF).reduce(0, +)) : Quad.weightsSimpsonX(x).reduce(0, +) },
            "cumulative_simpson_x": { s in try s ? d(Quad.cumulativeSimpsonX(xF, yF).last!) : Quad.cumulativeSimpsonX(x, y).last! },
            "weights_between": { s in try s ? d(Quad.weightsBetween(xF, 0.5, 5.5).reduce(0, +)) : Quad.weightsBetween(x, 0.5, 5.5).reduce(0, +) },
            "trapezoid_x_u": { s in try s ? d(Quad.trapezoidXU(xF, yF, uF).value) : Quad.trapezoidXU(x, y, u).value },
            "simpson_x_u": { s in try s ? d(Quad.simpsonXU(xF, yF, uF).value) : Quad.simpsonXU(x, y, u).value },
            "integral_u_cov": { s in try s ? d(Quad.integralUCov(xF, yF, covF).value) : Quad.integralUCov(x, y, cov).value },
            "integral_u_with_common": { s in try s ? d(Quad.integralUWithCommon(xF, yF, uF, uCommon: 0.05).value) : Quad.integralUWithCommon(x, y, u, uCommon: 0.05).value },
            "trapezoid_xy_u": { s in try s ? d(Quad.trapezoidXyU(xF, uF, yF, uF).value) : Quad.trapezoidXyU(x, u, y, u).value },
            "peak_area_with_baseline": { s in try s ? d(Quad.peakAreaWithBaseline(xF, yF, uF, iStart: 2, iEnd: 5, nBase: 2).value) : Quad.peakAreaWithBaseline(x, y, u, iStart: 2, iEnd: 5, nBase: 2).value },
            "epsilon_limit": { s in try s ? d(Quad.epsilonLimit(termsF).value) : Quad.epsilonLimit(terms).value },
            "options_default": { s in s ? d(Options<Float>.standard.epsrel) : Options<Double>.standard.epsrel },
            "gauss_legendre_order_count": { _ in Double(Quad.gaussLegendreOrderCount) },
            "gauss_legendre_order": { _ in Double(Quad.gaussLegendreOrder(0)) },
            "pair_points": { _ in Double(Quad.pairPoints(2)) },
            "code_name": { _ in Quad.codeName(3).isEmpty ? .nan : 1 },
            "error_kind": { _ in Double(ErrorKind(code: 3 + 256).rawValue) },
            "error_kind_name": { _ in Quad.errorKindName(3).isEmpty ? .nan : 1 },
            "status_name": { _ in Quad.statusName(0).isEmpty ? .nan : 1 },
            "version": { _ in Quad.version.isEmpty ? .nan : 1 },
        ]
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let excused = try excusedFunctions()
        let calls = makeCalls()
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty)
        XCTAssertEqual(names.count, Set(names).count, "a function name is twice in the header")
        var called = 0
        for name in names {
            let (base, single) = splitName(name)
            if let call = calls[base] {
                let value = try call(single)
                XCTAssertTrue(value.isFinite, "\(name): call gave \(value)")
                called += 1
            } else {
                XCTAssertNotNil(excused[name], "\(name) has no Swift call and no line in docs/language-coverage.md")
            }
        }
        XCTAssertGreaterThan(called, 0, "no Swift call was made")
        print("Swift coverage: \(names.count) header functions, \(called) called, \(names.count - called) with a named reason")
    }
}

import CRiceMathQuad

/// The kind of an error of the library (the low byte of the return code of the C library).
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case nonFiniteValue = 2
    case invalidInput = 3
    case nullPointer = 5
    case panic = 6
    case unknown = 7

    /// The kind of a return code.
    public init(code: Int32) {
        self = ErrorKind(rawValue: rm_quad_error_kind(code)) ?? .unknown
    }

    /// The static name that the C library gives to the kind.
    public var name: String { String(cString: rm_quad_error_kind_name(rawValue)) }
}

/// How an adaptive solve ended (the status of a result).
public enum Status: Int32, Sendable {
    case converged = 0
    case subdivisionLimit = 1
    case roundoff = 2
    case badIntegrand = 3
    case noConvergence = 4
    case divergent = 5
    case evaluationLimit = 6
    case unknown = 7

    init(code: Int32) { self = Status(rawValue: code) ?? .unknown }
}

/// An error of the library. A Swift error thrown by your closure is thrown as it is, not as this type.
public struct QuadError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    /// The return code: kind + 256 * (position + 1).
    public let code: Int32
    /// Zero-based position of the argument that the library rejected, or nil.
    public let position: Int?
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    init(code: Int32, detail: rm_quad_error_detail) {
        var detail = detail
        self.code = code
        kind = ErrorKind(code: code)
        position = code >= 256 ? Int(code / 256) - 1 : nil
        field = withUnsafePointer(to: &detail.field) {
            $0.withMemoryRebound(to: CChar.self, capacity: 32) { String(cString: $0) }
        }
        reason = withUnsafePointer(to: &detail.reason) {
            $0.withMemoryRebound(to: CChar.self, capacity: 128) { String(cString: $0) }
        }
        let set = detail.set
        expected = set & 1 != 0 ? detail.expected : nil
        found = set & 2 != 0 ? detail.found : nil
        index = set & 4 != 0 ? detail.index : nil
        expectedValue = set & 8 != 0 ? detail.expected_value : nil
        foundValue = set & 16 != 0 ? detail.found_value : nil
    }

    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        code = kind.rawValue
        position = nil
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    /// An input that the Swift layer rejects before the C call (for example arrays of different length).
    static func invalid(_ field: String, _ reason: String) -> QuadError {
        QuadError(kind: .invalidInput, field: field, reason: reason)
    }

    public var description: String {
        "\(kind.name) (code \(code))" + (field.isEmpty ? "" : ", argument \(field)") + (reason.isEmpty ? "" : ": \(reason)")
    }
}

/// Tolerances and the evaluation budget of an adaptive solve.
public struct Options<T: BinaryFloatingPoint & Sendable>: Sendable {
    public var epsabs: T
    public var epsrel: T
    public var maxEvaluations: UInt32

    public init(epsabs: T, epsrel: T, maxEvaluations: UInt32) {
        self.epsabs = epsabs
        self.epsrel = epsrel
        self.maxEvaluations = maxEvaluations
    }
}

extension Options where T == Double {
    /// The default tolerances and budget of the C library.
    public static var standard: Options<Double> {
        var c = rm_quad_options()
        _ = rm_quad_options_default(&c)
        return Options(epsabs: c.epsabs, epsrel: c.epsrel, maxEvaluations: c.max_evaluations)
    }
}

extension Options where T == Float {
    /// The default tolerances and budget of the C library.
    public static var standard: Options<Float> {
        var c = rm_quad_options_f32()
        _ = rm_quad_options_default_f32(&c)
        return Options(epsabs: c.epsabs, epsrel: c.epsrel, maxEvaluations: c.max_evaluations)
    }
}

/// Result of an adaptive solve.
public struct Integral<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let value: T
    public let abserr: T
    public let evaluations: UInt32
    public let steps: UInt32
    public let status: Status
}

/// Result of one Gauss-Kronrod rule.
public struct Rule<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let result: T
    public let abserr: T
    public let resabs: T
    public let resasc: T
    public let evaluations: UInt32
}

/// Result of the epsilon extrapolation.
public struct Extrapolation<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let value: T
    public let abserr: T
}

/// A value with its standard uncertainty.
public struct Uncertain<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let value: T
    public let uncertainty: T
}

extension Integral {
    init(_ c: rm_quad_integral) where T == Double {
        self.init(value: c.value, abserr: c.abserr, evaluations: c.evaluations, steps: c.steps, status: Status(code: c.status))
    }
    init(_ c: rm_quad_integral_f32) where T == Float {
        self.init(value: c.value, abserr: c.abserr, evaluations: c.evaluations, steps: c.steps, status: Status(code: c.status))
    }
}

extension Rule {
    init(_ c: rm_quad_rule) where T == Double {
        self.init(result: c.result, abserr: c.abserr, resabs: c.resabs, resasc: c.resasc, evaluations: c.evaluations)
    }
    init(_ c: rm_quad_rule_f32) where T == Float {
        self.init(result: c.result, abserr: c.abserr, resabs: c.resabs, resasc: c.resasc, evaluations: c.evaluations)
    }
}

extension Extrapolation {
    init(_ c: rm_quad_extrapolation) where T == Double { self.init(value: c.value, abserr: c.abserr) }
    init(_ c: rm_quad_extrapolation_f32) where T == Float { self.init(value: c.value, abserr: c.abserr) }
}

extension Uncertain {
    init(_ c: rm_quad_uncertain) where T == Double { self.init(value: c.value, uncertainty: c.uncertainty) }
    init(_ c: rm_quad_uncertain_f32) where T == Float { self.init(value: c.value, uncertainty: c.uncertainty) }
}

/// The functions of the library. Each function has a `Double` and a `Float` form.
public enum Quad {
    /// Version of the core library.
    public static var version: String { String(cString: rm_quad_version()) }
    /// Number of Gauss-Legendre orders.
    public static var gaussLegendreOrderCount: UInt32 { rm_quad_gauss_legendre_order_count() }
    /// The Gauss-Legendre order at an index; zero for an invalid index.
    public static func gaussLegendreOrder(_ index: UInt32) -> UInt32 { rm_quad_gauss_legendre_order(index) }
    /// Number of points of a Kronrod pair (1 to 6); zero for an invalid pair.
    public static func pairPoints(_ pair: UInt32) -> UInt32 { rm_quad_pair_points(pair) }
    /// Static name of a return code.
    public static func codeName(_ code: Int32) -> String { String(cString: rm_quad_code_name(code)) }
    /// Static name of the kind of a return code.
    public static func errorKindName(_ code: Int32) -> String { String(cString: rm_quad_error_kind_name(code)) }
    /// Static name of an integral status.
    public static func statusName(_ status: Int32) -> String { String(cString: rm_quad_status_name(status)) }
}

// ---- internal: callbacks and options ----

/// State of one call: the first error of the closure is kept here and thrown after the C call returns.
class CallbackState {
    var error: (any Error)?
}

final class Box<T>: CallbackState {
    let f: (T) throws -> T
    init(_ f: @escaping (T) throws -> T) { self.f = f }
}

final class BoxN<T>: CallbackState {
    let f: ([T]) throws -> T
    init(_ f: @escaping ([T]) throws -> T) { self.f = f }
}

func callbackD(_ x: Double, _ ctx: UnsafeMutableRawPointer?) -> Double {
    guard let ctx else { return .nan }
    let box = Unmanaged<Box<Double>>.fromOpaque(ctx).takeUnretainedValue()
    if box.error != nil { return .nan }
    do { return try box.f(x) } catch { box.error = error; return .nan }
}

func callbackF(_ x: Float, _ ctx: UnsafeMutableRawPointer?) -> Float {
    guard let ctx else { return .nan }
    let box = Unmanaged<Box<Float>>.fromOpaque(ctx).takeUnretainedValue()
    if box.error != nil { return .nan }
    do { return try box.f(x) } catch { box.error = error; return .nan }
}

func callbackND(_ x: UnsafePointer<Double>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) -> Double {
    guard let ctx, let x else { return .nan }
    let box = Unmanaged<BoxN<Double>>.fromOpaque(ctx).takeUnretainedValue()
    if box.error != nil { return .nan }
    do { return try box.f(Array(UnsafeBufferPointer(start: x, count: n))) } catch { box.error = error; return .nan }
}

func callbackNF(_ x: UnsafePointer<Float>?, _ n: Int, _ ctx: UnsafeMutableRawPointer?) -> Float {
    guard let ctx, let x else { return .nan }
    let box = Unmanaged<BoxN<Float>>.fromOpaque(ctx).takeUnretainedValue()
    if box.error != nil { return .nan }
    do { return try box.f(Array(UnsafeBufferPointer(start: x, count: n))) } catch { box.error = error; return .nan }
}

func cOptions(_ o: Options<Double>?) -> rm_quad_options {
    var c = rm_quad_options()
    if let o {
        c.epsabs = o.epsabs
        c.epsrel = o.epsrel
        c.max_evaluations = o.maxEvaluations
    } else {
        _ = rm_quad_options_default(&c)
    }
    return c
}

func cOptions(_ o: Options<Float>?) -> rm_quad_options_f32 {
    var c = rm_quad_options_f32()
    if let o {
        c.epsabs = o.epsabs
        c.epsrel = o.epsrel
        c.max_evaluations = o.maxEvaluations
    } else {
        _ = rm_quad_options_default_f32(&c)
    }
    return c
}

/// The error of a closure comes first; then an error code of the library.
func finish(_ code: Int32, _ detail: rm_quad_error_detail, _ state: CallbackState?) throws {
    if let error = state?.error { throw error }
    if code != 0 { throw QuadError(code: code, detail: detail) }
}

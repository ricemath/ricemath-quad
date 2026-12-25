// Made by tools/gen_swift.py from capi/include/ricemath_quad.h. Do not edit by hand.

import CRiceMathQuad

extension Quad {
    public static func gaussLegendre(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, _ n: UInt32) throws -> Double {
        return try withoutActuallyEscaping(f) { (fe) throws -> Double in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Double = 0
            let code = rm_quad_gauss_legendre(callbackD, ctx, a, b, n, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func gaussLegendre(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, _ n: UInt32) throws -> Float {
        return try withoutActuallyEscaping(f) { (fe) throws -> Float in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Float = 0
            let code = rm_quad_gauss_legendre_f32(callbackF, ctx, a, b, n, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func gaussKronrod(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, pair: UInt32 = 2) throws -> Rule<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Rule<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out = rm_quad_rule()
            let code = rm_quad_gauss_kronrod(callbackD, ctx, a, b, pair, &out, &detail)
            try finish(code, detail, box)
            return Rule<Double>(out)
        }
    }

    public static func gaussKronrod(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, pair: UInt32 = 2) throws -> Rule<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Rule<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out = rm_quad_rule_f32()
            let code = rm_quad_gauss_kronrod_f32(callbackF, ctx, a, b, pair, &out, &detail)
            try finish(code, detail, box)
            return Rule<Float>(out)
        }
    }

    public static func qag(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, pair: UInt32 = 2, limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_qag(callbackD, ctx, a, b, pair, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func qag(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, pair: UInt32 = 2, limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_qag_f32(callbackF, ctx, a, b, pair, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func qags(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_qags(callbackD, ctx, a, b, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func qags(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_qags_f32(callbackF, ctx, a, b, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func qagi(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_qagi(callbackD, ctx, a, b, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func qagi(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_qagi_f32(callbackF, ctx, a, b, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func cauchyPv(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, _ c: Double, limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_cauchy_pv(callbackD, ctx, a, b, c, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func cauchyPv(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, _ c: Float, limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_cauchy_pv_f32(callbackF, ctx, a, b, c, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func cauchyPvInfinite(_ f: (Double) throws -> Double, _ c: Double, limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_cauchy_pv_infinite(callbackD, ctx, c, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func cauchyPvInfinite(_ f: (Float) throws -> Float, _ c: Float, limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_cauchy_pv_infinite_f32(callbackF, ctx, c, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func qagp(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, _ points: [Double], limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_qagp(callbackD, ctx, a, b, points, points.count, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func qagp(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, _ points: [Float], limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_qagp_f32(callbackF, ctx, a, b, points, points.count, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func tanhSinh(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_tanh_sinh(callbackD, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func tanhSinh(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_tanh_sinh_f32(callbackF, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func expSinh(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_exp_sinh(callbackD, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func expSinh(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_exp_sinh_f32(callbackF, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func sinhSinh(_ f: (Double) throws -> Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_sinh_sinh(callbackD, ctx, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func sinhSinh(_ f: (Float) throws -> Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_sinh_sinh_f32(callbackF, ctx, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func romberg(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_romberg(callbackD, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func romberg(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_romberg_f32(callbackF, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func adaptiveSimpson(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_adaptive_simpson(callbackD, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func adaptiveSimpson(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_adaptive_simpson_f32(callbackF, ctx, a, b, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func trapezoid(_ y: [Double], _ dx: Double) throws -> Double {
        var detail = rm_quad_error_detail()
        var out: Double = 0
        let code = rm_quad_trapezoid(y, y.count, dx, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func trapezoid(_ y: [Float], _ dx: Float) throws -> Float {
        var detail = rm_quad_error_detail()
        var out: Float = 0
        let code = rm_quad_trapezoid_f32(y, y.count, dx, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func trapezoidX(_ x: [Double], _ y: [Double]) throws -> Double {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out: Double = 0
        let code = rm_quad_trapezoid_x(x, y, x.count, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func trapezoidX(_ x: [Float], _ y: [Float]) throws -> Float {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out: Float = 0
        let code = rm_quad_trapezoid_x_f32(x, y, x.count, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func simpson(_ y: [Double], _ dx: Double) throws -> Double {
        var detail = rm_quad_error_detail()
        var out: Double = 0
        let code = rm_quad_simpson(y, y.count, dx, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func simpson(_ y: [Float], _ dx: Float) throws -> Float {
        var detail = rm_quad_error_detail()
        var out: Float = 0
        let code = rm_quad_simpson_f32(y, y.count, dx, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func weightsTrapezoidX(_ x: [Double]) throws -> [Double] {
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: x.count)
        let code = rm_quad_weights_trapezoid_x(x, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func weightsTrapezoidX(_ x: [Float]) throws -> [Float] {
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: x.count)
        let code = rm_quad_weights_trapezoid_x_f32(x, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeTrapezoidX(_ x: [Double], _ y: [Double]) throws -> [Double] {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: x.count)
        let code = rm_quad_cumulative_trapezoid_x(x, y, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeTrapezoidX(_ x: [Float], _ y: [Float]) throws -> [Float] {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: x.count)
        let code = rm_quad_cumulative_trapezoid_x_f32(x, y, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeTrapezoid(_ y: [Double], _ dx: Double) throws -> [Double] {
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: y.count)
        let code = rm_quad_cumulative_trapezoid(y, y.count, dx, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeTrapezoid(_ y: [Float], _ dx: Float) throws -> [Float] {
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: y.count)
        let code = rm_quad_cumulative_trapezoid_f32(y, y.count, dx, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func weightsSimpsonX(_ x: [Double]) throws -> [Double] {
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: x.count)
        let code = rm_quad_weights_simpson_x(x, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func weightsSimpsonX(_ x: [Float]) throws -> [Float] {
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: x.count)
        let code = rm_quad_weights_simpson_x_f32(x, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeSimpsonX(_ x: [Double], _ y: [Double]) throws -> [Double] {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: x.count)
        let code = rm_quad_cumulative_simpson_x(x, y, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func cumulativeSimpsonX(_ x: [Float], _ y: [Float]) throws -> [Float] {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: x.count)
        let code = rm_quad_cumulative_simpson_x_f32(x, y, x.count, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func weightsBetween(_ x: [Double], _ a: Double, _ b: Double) throws -> [Double] {
        var detail = rm_quad_error_detail()
        var buf = [Double](repeating: 0, count: x.count)
        let code = rm_quad_weights_between(x, x.count, a, b, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func weightsBetween(_ x: [Float], _ a: Float, _ b: Float) throws -> [Float] {
        var detail = rm_quad_error_detail()
        var buf = [Float](repeating: 0, count: x.count)
        let code = rm_quad_weights_between_f32(x, x.count, a, b, &buf, &detail)
        try finish(code, detail, nil)
        return buf
    }

    public static func simpsonX(_ x: [Double], _ y: [Double]) throws -> Double {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out: Double = 0
        let code = rm_quad_simpson_x(x, y, x.count, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func simpsonX(_ x: [Float], _ y: [Float]) throws -> Float {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out: Float = 0
        let code = rm_quad_simpson_x_f32(x, y, x.count, &out, &detail)
        try finish(code, detail, nil)
        return out
    }

    public static func trapezoidXU(_ x: [Double], _ y: [Double], _ uY: [Double]) throws -> Uncertain<Double> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain()
        let code = rm_quad_trapezoid_x_u(x, y, uY, x.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func trapezoidXU(_ x: [Float], _ y: [Float], _ uY: [Float]) throws -> Uncertain<Float> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_trapezoid_x_u_f32(x, y, uY, x.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func simpsonXU(_ x: [Double], _ y: [Double], _ uY: [Double]) throws -> Uncertain<Double> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var work = [Double](repeating: 0, count: x.count)
        var out = rm_quad_uncertain()
        let code = rm_quad_simpson_x_u(x, y, uY, x.count, &work, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func simpsonXU(_ x: [Float], _ y: [Float], _ uY: [Float]) throws -> Uncertain<Float> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var work = [Float](repeating: 0, count: x.count)
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_simpson_x_u_f32(x, y, uY, x.count, &work, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func integralUCov(_ weights: [Double], _ y: [Double], _ cov: [Double]) throws -> Uncertain<Double> {
        guard y.count == weights.count else { throw QuadError.invalid("y", "length differs from weights") }
        guard cov.count == weights.count * weights.count else { throw QuadError.invalid("cov", "length is not n * n") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain()
        let code = rm_quad_integral_u_cov(weights, y, cov, weights.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func integralUCov(_ weights: [Float], _ y: [Float], _ cov: [Float]) throws -> Uncertain<Float> {
        guard y.count == weights.count else { throw QuadError.invalid("y", "length differs from weights") }
        guard cov.count == weights.count * weights.count else { throw QuadError.invalid("cov", "length is not n * n") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_integral_u_cov_f32(weights, y, cov, weights.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func integralUWithCommon(_ weights: [Double], _ y: [Double], _ uY: [Double], _ uCommon: Double) throws -> Uncertain<Double> {
        guard y.count == weights.count else { throw QuadError.invalid("y", "length differs from weights") }
        guard uY.count == weights.count else { throw QuadError.invalid("uY", "length differs from weights") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain()
        let code = rm_quad_integral_u_with_common(weights, y, uY, weights.count, uCommon, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func integralUWithCommon(_ weights: [Float], _ y: [Float], _ uY: [Float], _ uCommon: Float) throws -> Uncertain<Float> {
        guard y.count == weights.count else { throw QuadError.invalid("y", "length differs from weights") }
        guard uY.count == weights.count else { throw QuadError.invalid("uY", "length differs from weights") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_integral_u_with_common_f32(weights, y, uY, weights.count, uCommon, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func trapezoidXyU(_ x: [Double], _ uX: [Double], _ y: [Double], _ uY: [Double]) throws -> Uncertain<Double> {
        guard uX.count == x.count else { throw QuadError.invalid("uX", "length differs from x") }
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain()
        let code = rm_quad_trapezoid_xy_u(x, uX, y, uY, x.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func trapezoidXyU(_ x: [Float], _ uX: [Float], _ y: [Float], _ uY: [Float]) throws -> Uncertain<Float> {
        guard uX.count == x.count else { throw QuadError.invalid("uX", "length differs from x") }
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_trapezoid_xy_u_f32(x, uX, y, uY, x.count, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func peakAreaWithBaseline(_ x: [Double], _ y: [Double], _ uY: [Double], _ iStart: Int, _ iEnd: Int, _ nBase: Int) throws -> Uncertain<Double> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain()
        let code = rm_quad_peak_area_with_baseline(x, y, uY, x.count, iStart, iEnd, nBase, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Double>(out)
    }

    public static func peakAreaWithBaseline(_ x: [Float], _ y: [Float], _ uY: [Float], _ iStart: Int, _ iEnd: Int, _ nBase: Int) throws -> Uncertain<Float> {
        guard y.count == x.count else { throw QuadError.invalid("y", "length differs from x") }
        guard uY.count == x.count else { throw QuadError.invalid("uY", "length differs from x") }
        var detail = rm_quad_error_detail()
        var out = rm_quad_uncertain_f32()
        let code = rm_quad_peak_area_with_baseline_f32(x, y, uY, x.count, iStart, iEnd, nBase, &out, &detail)
        try finish(code, detail, nil)
        return Uncertain<Float>(out)
    }

    public static func epsilonLimit(_ terms: [Double]) throws -> Extrapolation<Double> {
        var detail = rm_quad_error_detail()
        var out = rm_quad_extrapolation()
        let code = rm_quad_epsilon_limit(terms, terms.count, &out, &detail)
        try finish(code, detail, nil)
        return Extrapolation<Double>(out)
    }

    public static func epsilonLimit(_ terms: [Float]) throws -> Extrapolation<Float> {
        var detail = rm_quad_error_detail()
        var out = rm_quad_extrapolation_f32()
        let code = rm_quad_epsilon_limit_f32(terms, terms.count, &out, &detail)
        try finish(code, detail, nil)
        return Extrapolation<Float>(out)
    }

    public static func oouraSin(_ f: (Double) throws -> Double, _ omega: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_ooura_sin(callbackD, ctx, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func oouraSin(_ f: (Float) throws -> Float, _ omega: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_ooura_sin_f32(callbackF, ctx, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func oouraCos(_ f: (Double) throws -> Double, _ omega: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_ooura_cos(callbackD, ctx, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func oouraCos(_ f: (Float) throws -> Float, _ omega: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_ooura_cos_f32(callbackF, ctx, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func filonSin(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, _ omega: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_filon_sin(callbackD, ctx, a, b, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func filonSin(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, _ omega: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_filon_sin_f32(callbackF, ctx, a, b, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func filonCos(_ f: (Double) throws -> Double, _ a: Double, _ b: Double, _ omega: Double, options: Options<Double>? = nil) throws -> Integral<Double> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = Box<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_filon_cos(callbackD, ctx, a, b, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func filonCos(_ f: (Float) throws -> Float, _ a: Float, _ b: Float, _ omega: Float, options: Options<Float>? = nil) throws -> Integral<Float> {
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = Box<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_filon_cos_f32(callbackF, ctx, a, b, omega, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func cubature(_ f: ([Double]) throws -> Double, _ lower: [Double], _ upper: [Double], limit: UInt32 = 50, options: Options<Double>? = nil) throws -> Integral<Double> {
        guard upper.count == lower.count else { throw QuadError.invalid("upper", "length differs from lower") }
        guard upper.count == lower.count else { throw QuadError.invalid("upper", "length differs from lower") }
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Double> in
            let box = BoxN<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral()
            let code = rm_quad_cubature(callbackND, ctx, UInt32(truncatingIfNeeded: lower.count), lower, upper, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Double>(out)
        }
    }

    public static func cubature(_ f: ([Float]) throws -> Float, _ lower: [Float], _ upper: [Float], limit: UInt32 = 50, options: Options<Float>? = nil) throws -> Integral<Float> {
        guard upper.count == lower.count else { throw QuadError.invalid("upper", "length differs from lower") }
        guard upper.count == lower.count else { throw QuadError.invalid("upper", "length differs from lower") }
        return try withoutActuallyEscaping(f) { (fe) throws -> Integral<Float> in
            let box = BoxN<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var opt = cOptions(options)
            var out = rm_quad_integral_f32()
            let code = rm_quad_cubature_f32(callbackNF, ctx, UInt32(truncatingIfNeeded: lower.count), lower, upper, limit, &opt, &out, &detail)
            try finish(code, detail, box)
            return Integral<Float>(out)
        }
    }

    public static func triangleSym2(_ f: ([Double]) throws -> Double, _ vertices: [Double]) throws -> Double {
        return try withoutActuallyEscaping(f) { (fe) throws -> Double in
            let box = BoxN<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Double = 0
            let code = rm_quad_triangle_sym2(callbackND, ctx, vertices, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func triangleSym2(_ f: ([Float]) throws -> Float, _ vertices: [Float]) throws -> Float {
        return try withoutActuallyEscaping(f) { (fe) throws -> Float in
            let box = BoxN<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Float = 0
            let code = rm_quad_triangle_sym2_f32(callbackNF, ctx, vertices, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func tetrahedronSym2(_ f: ([Double]) throws -> Double, _ vertices: [Double]) throws -> Double {
        return try withoutActuallyEscaping(f) { (fe) throws -> Double in
            let box = BoxN<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Double = 0
            let code = rm_quad_tetrahedron_sym2(callbackND, ctx, vertices, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func tetrahedronSym2(_ f: ([Float]) throws -> Float, _ vertices: [Float]) throws -> Float {
        return try withoutActuallyEscaping(f) { (fe) throws -> Float in
            let box = BoxN<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Float = 0
            let code = rm_quad_tetrahedron_sym2_f32(callbackNF, ctx, vertices, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func triangleGauss(_ f: ([Double]) throws -> Double, _ vertices: [Double], _ order: UInt32) throws -> Double {
        return try withoutActuallyEscaping(f) { (fe) throws -> Double in
            let box = BoxN<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Double = 0
            let code = rm_quad_triangle_gauss(callbackND, ctx, vertices, order, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func triangleGauss(_ f: ([Float]) throws -> Float, _ vertices: [Float], _ order: UInt32) throws -> Float {
        return try withoutActuallyEscaping(f) { (fe) throws -> Float in
            let box = BoxN<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Float = 0
            let code = rm_quad_triangle_gauss_f32(callbackNF, ctx, vertices, order, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func tetrahedronGauss(_ f: ([Double]) throws -> Double, _ vertices: [Double], _ order: UInt32) throws -> Double {
        return try withoutActuallyEscaping(f) { (fe) throws -> Double in
            let box = BoxN<Double>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Double = 0
            let code = rm_quad_tetrahedron_gauss(callbackND, ctx, vertices, order, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

    public static func tetrahedronGauss(_ f: ([Float]) throws -> Float, _ vertices: [Float], _ order: UInt32) throws -> Float {
        return try withoutActuallyEscaping(f) { (fe) throws -> Float in
            let box = BoxN<Float>(fe)
            let ctx = Unmanaged.passUnretained(box).toOpaque()
            var detail = rm_quad_error_detail()
            var out: Float = 0
            let code = rm_quad_tetrahedron_gauss_f32(callbackNF, ctx, vertices, order, &out, &detail)
            try finish(code, detail, box)
            return out
        }
    }

}

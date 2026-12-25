package com.ricemath.quad.kotlin

import com.ricemath.quad.Quad as J

// A thin layer over the Java classes. It does no calculation and makes no native call.

/** Reason that a solve stopped. */
typealias Status = J.Status

/** Kind of an error of the C library. */
typealias ErrorKind = J.ErrorKind

/** Error of the C library with the fields `kind`, `field`, `reason`, `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. */
typealias QuadException = com.ricemath.quad.QuadException

/**
 * Tolerances of a solve.
 * @property epsabs absolute tolerance, in the units of the integral
 * @property epsrel relative tolerance, no unit
 * @property maxEvaluations budget of callback calls
 */
data class Options(val epsabs: Double, val epsrel: Double, val maxEvaluations: Int) {
    internal fun j(): J.Options = J.Options(epsabs, epsrel, maxEvaluations)

    companion object {
        /** The defaults of the C library. */
        fun default(): Options = J.optionsDefault().let { Options(it.epsabs(), it.epsrel(), it.maxEvaluations()) }
    }
}

/**
 * Tolerances of a solve in float precision.
 * @property epsabs absolute tolerance, in the units of the integral
 * @property epsrel relative tolerance, no unit
 * @property maxEvaluations budget of callback calls
 */
data class OptionsF32(val epsabs: Float, val epsrel: Float, val maxEvaluations: Int) {
    internal fun j(): J.OptionsF32 = J.OptionsF32(epsabs, epsrel, maxEvaluations)

    companion object {
        /** The float defaults of the C library. */
        fun default(): OptionsF32 = J.optionsDefaultF32().let { OptionsF32(it.epsabs(), it.epsrel(), it.maxEvaluations()) }
    }
}


/**
 * Result of an integration in double precision.
 * @property value the estimate, in X times Y units
 * @property abserr the error estimate, in the same units
 * @property evaluations number of callback calls
 * @property steps number of subdivisions
 * @property status why the solve stopped
 */
data class Integral(val value: Double, val abserr: Double, val evaluations: Long, val steps: Long, val status: Status)

/**
 * Result of one Gauss-Kronrod rule in double precision.
 * @property result the estimate, in X times Y units
 * @property abserr the error estimate
 * @property resabs the integral of the absolute value
 * @property resasc the integral of the deviation from the mean
 * @property evaluations number of callback calls
 */
data class Rule(val result: Double, val abserr: Double, val resabs: Double, val resasc: Double, val evaluations: Long)

/**
 * Limit of a sequence in double precision.
 * @property value the limit estimate
 * @property abserr the error estimate
 */
data class Extrapolation(val value: Double, val abserr: Double)

/**
 * A value with its standard uncertainty in double precision.
 * @property value the value, in X times Y units
 * @property uncertainty the standard uncertainty, in the same units
 */
data class Uncertain(val value: Double, val uncertainty: Double)

private fun J.Integral.kt() = Integral(value(), abserr(), evaluations(), steps(), status())
private fun J.Rule.kt() = Rule(result(), abserr(), resabs(), resasc(), evaluations())
private fun J.Extrapolation.kt() = Extrapolation(value(), abserr())
private fun J.Uncertain.kt() = Uncertain(value(), uncertainty())


/**
 * Result of an integration in float precision.
 * @property value the estimate, in X times Y units
 * @property abserr the error estimate, in the same units
 * @property evaluations number of callback calls
 * @property steps number of subdivisions
 * @property status why the solve stopped
 */
data class IntegralF32(val value: Float, val abserr: Float, val evaluations: Long, val steps: Long, val status: Status)

/**
 * Result of one Gauss-Kronrod rule in float precision.
 * @property result the estimate, in X times Y units
 * @property abserr the error estimate
 * @property resabs the integral of the absolute value
 * @property resasc the integral of the deviation from the mean
 * @property evaluations number of callback calls
 */
data class RuleF32(val result: Float, val abserr: Float, val resabs: Float, val resasc: Float, val evaluations: Long)

/**
 * Limit of a sequence in float precision.
 * @property value the limit estimate
 * @property abserr the error estimate
 */
data class ExtrapolationF32(val value: Float, val abserr: Float)

/**
 * A value with its standard uncertainty in float precision.
 * @property value the value, in X times Y units
 * @property uncertainty the standard uncertainty, in the same units
 */
data class UncertainF32(val value: Float, val uncertainty: Float)

private fun J.IntegralF32.kt() = IntegralF32(value(), abserr(), evaluations(), steps(), status())
private fun J.RuleF32.kt() = RuleF32(result(), abserr(), resabs(), resasc(), evaluations())
private fun J.ExtrapolationF32.kt() = ExtrapolationF32(value(), abserr())
private fun J.UncertainF32.kt() = UncertainF32(value(), uncertainty())


// ---- Double precision ----

/**
 * Adds up the area under a smooth curve with a fixed number of points.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param n see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun gaussLegendre(f: (Double) -> Double, a: Double, b: Double, n: Int): Double =
    J.gaussLegendre(J.Function { f(it) }, a, b, n)

/**
 * Applies one Gauss-Kronrod rule and estimates its error.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param pair see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun gaussKronrod(f: (Double) -> Double, a: Double, b: Double, pair: Int = 2): Rule =
    J.gaussKronrod(J.Function { f(it) }, a, b, pair).kt()

/**
 * Adaptive integration with a rule of your choice.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param pair see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qag(f: (Double) -> Double, a: Double, b: Double, pair: Int = 2, limit: Int = 50, options: Options = Options.default()): Integral =
    J.qag(J.Function { f(it) }, a, b, pair, limit, options.j()).kt()

/**
 * Adaptive integration for curves with a jump or a blow-up at an end.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qags(f: (Double) -> Double, a: Double, b: Double, limit: Int = 50, options: Options = Options.default()): Integral =
    J.qags(J.Function { f(it) }, a, b, limit, options.j()).kt()

/**
 * Adaptive integration over an infinite range.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qagi(f: (Double) -> Double, a: Double, b: Double, limit: Int = 50, options: Options = Options.default()): Integral =
    J.qagi(J.Function { f(it) }, a, b, limit, options.j()).kt()

/**
 * Cauchy principal value of f(x)/(x-c) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param c see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cauchyPv(f: (Double) -> Double, a: Double, b: Double, c: Double, limit: Int = 50, options: Options = Options.default()): Integral =
    J.cauchyPv(J.Function { f(it) }, a, b, c, limit, options.j()).kt()

/**
 * Cauchy principal value over the whole line.
 * @param f see the C library page of this function
 * @param c see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cauchyPvInfinite(f: (Double) -> Double, c: Double, limit: Int = 50, options: Options = Options.default()): Integral =
    J.cauchyPvInfinite(J.Function { f(it) }, c, limit, options.j()).kt()

/**
 * Adaptive integration with known break points.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param points see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qagp(f: (Double) -> Double, a: Double, b: Double, points: DoubleArray, limit: Int = 50, options: Options = Options.default()): Integral =
    J.qagp(J.Function { f(it) }, a, b, points, limit, options.j()).kt()

/**
 * Tanh-sinh integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tanhSinh(f: (Double) -> Double, a: Double, b: Double, options: Options = Options.default()): Integral =
    J.tanhSinh(J.Function { f(it) }, a, b, options.j()).kt()

/**
 * Exp-sinh integration on a half line.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun expSinh(f: (Double) -> Double, a: Double, b: Double, options: Options = Options.default()): Integral =
    J.expSinh(J.Function { f(it) }, a, b, options.j()).kt()

/**
 * Sinh-sinh integration on the whole line.
 * @param f see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun sinhSinh(f: (Double) -> Double, options: Options = Options.default()): Integral =
    J.sinhSinh(J.Function { f(it) }, options.j()).kt()

/**
 * Romberg integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun romberg(f: (Double) -> Double, a: Double, b: Double, options: Options = Options.default()): Integral =
    J.romberg(J.Function { f(it) }, a, b, options.j()).kt()

/**
 * Adaptive Simpson integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun adaptiveSimpson(f: (Double) -> Double, a: Double, b: Double, options: Options = Options.default()): Integral =
    J.adaptiveSimpson(J.Function { f(it) }, a, b, options.j()).kt()

/**
 * Trapezoid rule over equally spaced samples.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoid(y: DoubleArray, dx: Double): Double =
    J.trapezoid(y, dx)

/**
 * Trapezoid rule over unequally spaced samples.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidX(x: DoubleArray, y: DoubleArray): Double =
    J.trapezoidX(x, y)

/**
 * Simpson rule over equally spaced samples.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpson(y: DoubleArray, dx: Double): Double =
    J.simpson(y, dx)

/**
 * Estimates the limit of a sequence.
 * @param terms see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun epsilonLimit(terms: DoubleArray): Extrapolation =
    J.epsilonLimit(terms).kt()

/**
 * Integral of f(x) sin(omega x) from zero to infinity.
 * @param f see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun oouraSin(f: (Double) -> Double, omega: Double, options: Options = Options.default()): Integral =
    J.oouraSin(J.Function { f(it) }, omega, options.j()).kt()

/**
 * Integral of f(x) cos(omega x) from zero to infinity.
 * @param f see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun oouraCos(f: (Double) -> Double, omega: Double, options: Options = Options.default()): Integral =
    J.oouraCos(J.Function { f(it) }, omega, options.j()).kt()

/**
 * Integral of f(x) sin(omega x) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun filonSin(f: (Double) -> Double, a: Double, b: Double, omega: Double, options: Options = Options.default()): Integral =
    J.filonSin(J.Function { f(it) }, a, b, omega, options.j()).kt()

/**
 * Integral of f(x) cos(omega x) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun filonCos(f: (Double) -> Double, a: Double, b: Double, omega: Double, options: Options = Options.default()): Integral =
    J.filonCos(J.Function { f(it) }, a, b, omega, options.j()).kt()

/**
 * Adaptive integration over a box.
 * @param f see the C library page of this function
 * @param lower see the C library page of this function
 * @param upper see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cubature(f: (DoubleArray) -> Double, lower: DoubleArray, upper: DoubleArray, limit: Int = 1000, options: Options = Options.default()): Integral =
    J.cubature(J.FunctionN { f(it) }, lower, upper, limit, options.j()).kt()

/**
 * Degree 2 rule on a triangle.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun triangleSym2(f: (DoubleArray) -> Double, vertices: DoubleArray): Double =
    J.triangleSym2(J.FunctionN { f(it) }, vertices)

/**
 * Degree 2 rule on a tetrahedron.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tetrahedronSym2(f: (DoubleArray) -> Double, vertices: DoubleArray): Double =
    J.tetrahedronSym2(J.FunctionN { f(it) }, vertices)

/**
 * Gauss rule on a triangle.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @param order see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun triangleGauss(f: (DoubleArray) -> Double, vertices: DoubleArray, order: Int): Double =
    J.triangleGauss(J.FunctionN { f(it) }, vertices, order)

/**
 * Gauss rule on a tetrahedron.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @param order see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tetrahedronGauss(f: (DoubleArray) -> Double, vertices: DoubleArray, order: Int): Double =
    J.tetrahedronGauss(J.FunctionN { f(it) }, vertices, order)

/**
 * Trapezoid weights for the sample positions.
 * @param x see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsTrapezoidX(x: DoubleArray): DoubleArray =
    J.weightsTrapezoidX(x)

/**
 * Running trapezoid integral over unequal spacing.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeTrapezoidX(x: DoubleArray, y: DoubleArray): DoubleArray =
    J.cumulativeTrapezoidX(x, y)

/**
 * Running trapezoid integral over equal spacing.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeTrapezoid(y: DoubleArray, dx: Double): DoubleArray =
    J.cumulativeTrapezoid(y, dx)

/**
 * Simpson weights for the sample positions.
 * @param x see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsSimpsonX(x: DoubleArray): DoubleArray =
    J.weightsSimpsonX(x)

/**
 * Running Simpson integral.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeSimpsonX(x: DoubleArray, y: DoubleArray): DoubleArray =
    J.cumulativeSimpsonX(x, y)

/**
 * Trapezoid weights between two limits.
 * @param x see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsBetween(x: DoubleArray, a: Double, b: Double): DoubleArray =
    J.weightsBetween(x, a, b)

/**
 * Simpson rule over unequally spaced samples.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpsonX(x: DoubleArray, y: DoubleArray): Double =
    J.simpsonX(x, y)

/**
 * Trapezoid integral with the uncertainty of y.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidXU(x: DoubleArray, y: DoubleArray, uY: DoubleArray): Uncertain =
    J.trapezoidXU(x, y, uY).kt()

/**
 * Simpson integral with the uncertainty of y.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpsonXU(x: DoubleArray, y: DoubleArray, uY: DoubleArray): Uncertain =
    J.simpsonXU(x, y, uY).kt()

/**
 * Weighted sum with a covariance matrix of y.
 * @param weights see the C library page of this function
 * @param y see the C library page of this function
 * @param cov see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun integralUCov(weights: DoubleArray, y: DoubleArray, cov: DoubleArray): Uncertain =
    J.integralUCov(weights, y, cov).kt()

/**
 * Weighted sum with an uncertainty common to all samples.
 * @param weights see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @param uCommon see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun integralUWithCommon(weights: DoubleArray, y: DoubleArray, uY: DoubleArray, uCommon: Double): Uncertain =
    J.integralUWithCommon(weights, y, uY, uCommon).kt()

/**
 * Trapezoid integral with uncertainty in x and y.
 * @param x see the C library page of this function
 * @param uX see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidXyU(x: DoubleArray, uX: DoubleArray, y: DoubleArray, uY: DoubleArray): Uncertain =
    J.trapezoidXyU(x, uX, y, uY).kt()

/**
 * Peak area above a straight baseline.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @param iStart see the C library page of this function
 * @param iEnd see the C library page of this function
 * @param nBase see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun peakAreaWithBaseline(x: DoubleArray, y: DoubleArray, uY: DoubleArray, iStart: Int, iEnd: Int, nBase: Int): Uncertain =
    J.peakAreaWithBaseline(x, y, uY, iStart, iEnd, nBase).kt()


// ---- Float precision ----

/**
 * Adds up the area under a smooth curve with a fixed number of points.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param n see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun gaussLegendre(f: (Float) -> Float, a: Float, b: Float, n: Int): Float =
    J.gaussLegendre(J.FunctionF32 { x: Float -> f(x) }, a, b, n)

/**
 * Applies one Gauss-Kronrod rule and estimates its error.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param pair see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun gaussKronrod(f: (Float) -> Float, a: Float, b: Float, pair: Int = 2): RuleF32 =
    J.gaussKronrod(J.FunctionF32 { x: Float -> f(x) }, a, b, pair).kt()

/**
 * Adaptive integration with a rule of your choice.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param pair see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qag(f: (Float) -> Float, a: Float, b: Float, pair: Int = 2, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.qag(J.FunctionF32 { x: Float -> f(x) }, a, b, pair, limit, options.j()).kt()

/**
 * Adaptive integration for curves with a jump or a blow-up at an end.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qags(f: (Float) -> Float, a: Float, b: Float, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.qags(J.FunctionF32 { x: Float -> f(x) }, a, b, limit, options.j()).kt()

/**
 * Adaptive integration over an infinite range.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qagi(f: (Float) -> Float, a: Float, b: Float, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.qagi(J.FunctionF32 { x: Float -> f(x) }, a, b, limit, options.j()).kt()

/**
 * Cauchy principal value of f(x)/(x-c) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param c see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cauchyPv(f: (Float) -> Float, a: Float, b: Float, c: Float, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.cauchyPv(J.FunctionF32 { x: Float -> f(x) }, a, b, c, limit, options.j()).kt()

/**
 * Cauchy principal value over the whole line.
 * @param f see the C library page of this function
 * @param c see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cauchyPvInfinite(f: (Float) -> Float, c: Float, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.cauchyPvInfinite(J.FunctionF32 { x: Float -> f(x) }, c, limit, options.j()).kt()

/**
 * Adaptive integration with known break points.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param points see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun qagp(f: (Float) -> Float, a: Float, b: Float, points: FloatArray, limit: Int = 50, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.qagp(J.FunctionF32 { x: Float -> f(x) }, a, b, points, limit, options.j()).kt()

/**
 * Tanh-sinh integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tanhSinh(f: (Float) -> Float, a: Float, b: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.tanhSinh(J.FunctionF32 { x: Float -> f(x) }, a, b, options.j()).kt()

/**
 * Exp-sinh integration on a half line.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun expSinh(f: (Float) -> Float, a: Float, b: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.expSinh(J.FunctionF32 { x: Float -> f(x) }, a, b, options.j()).kt()

/**
 * Sinh-sinh integration on the whole line.
 * @param f see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun sinhSinh(f: (Float) -> Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.sinhSinh(J.FunctionF32 { x: Float -> f(x) }, options.j()).kt()

/**
 * Romberg integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun romberg(f: (Float) -> Float, a: Float, b: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.romberg(J.FunctionF32 { x: Float -> f(x) }, a, b, options.j()).kt()

/**
 * Adaptive Simpson integration.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun adaptiveSimpson(f: (Float) -> Float, a: Float, b: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.adaptiveSimpson(J.FunctionF32 { x: Float -> f(x) }, a, b, options.j()).kt()

/**
 * Trapezoid rule over equally spaced samples.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoid(y: FloatArray, dx: Float): Float =
    J.trapezoid(y, dx)

/**
 * Trapezoid rule over unequally spaced samples.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidX(x: FloatArray, y: FloatArray): Float =
    J.trapezoidX(x, y)

/**
 * Simpson rule over equally spaced samples.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpson(y: FloatArray, dx: Float): Float =
    J.simpson(y, dx)

/**
 * Estimates the limit of a sequence.
 * @param terms see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun epsilonLimit(terms: FloatArray): ExtrapolationF32 =
    J.epsilonLimit(terms).kt()

/**
 * Integral of f(x) sin(omega x) from zero to infinity.
 * @param f see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun oouraSin(f: (Float) -> Float, omega: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.oouraSin(J.FunctionF32 { x: Float -> f(x) }, omega, options.j()).kt()

/**
 * Integral of f(x) cos(omega x) from zero to infinity.
 * @param f see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun oouraCos(f: (Float) -> Float, omega: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.oouraCos(J.FunctionF32 { x: Float -> f(x) }, omega, options.j()).kt()

/**
 * Integral of f(x) sin(omega x) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun filonSin(f: (Float) -> Float, a: Float, b: Float, omega: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.filonSin(J.FunctionF32 { x: Float -> f(x) }, a, b, omega, options.j()).kt()

/**
 * Integral of f(x) cos(omega x) between a and b.
 * @param f see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @param omega see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun filonCos(f: (Float) -> Float, a: Float, b: Float, omega: Float, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.filonCos(J.FunctionF32 { x: Float -> f(x) }, a, b, omega, options.j()).kt()

/**
 * Adaptive integration over a box.
 * @param f see the C library page of this function
 * @param lower see the C library page of this function
 * @param upper see the C library page of this function
 * @param limit see the C library page of this function
 * @param options see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cubature(f: (FloatArray) -> Float, lower: FloatArray, upper: FloatArray, limit: Int = 1000, options: OptionsF32 = OptionsF32.default()): IntegralF32 =
    J.cubature(J.FunctionNF32 { x: FloatArray -> f(x) }, lower, upper, limit, options.j()).kt()

/**
 * Degree 2 rule on a triangle.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun triangleSym2(f: (FloatArray) -> Float, vertices: FloatArray): Float =
    J.triangleSym2(J.FunctionNF32 { x: FloatArray -> f(x) }, vertices)

/**
 * Degree 2 rule on a tetrahedron.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tetrahedronSym2(f: (FloatArray) -> Float, vertices: FloatArray): Float =
    J.tetrahedronSym2(J.FunctionNF32 { x: FloatArray -> f(x) }, vertices)

/**
 * Gauss rule on a triangle.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @param order see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun triangleGauss(f: (FloatArray) -> Float, vertices: FloatArray, order: Int): Float =
    J.triangleGauss(J.FunctionNF32 { x: FloatArray -> f(x) }, vertices, order)

/**
 * Gauss rule on a tetrahedron.
 * @param f see the C library page of this function
 * @param vertices see the C library page of this function
 * @param order see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun tetrahedronGauss(f: (FloatArray) -> Float, vertices: FloatArray, order: Int): Float =
    J.tetrahedronGauss(J.FunctionNF32 { x: FloatArray -> f(x) }, vertices, order)

/**
 * Trapezoid weights for the sample positions.
 * @param x see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsTrapezoidX(x: FloatArray): FloatArray =
    J.weightsTrapezoidX(x)

/**
 * Running trapezoid integral over unequal spacing.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeTrapezoidX(x: FloatArray, y: FloatArray): FloatArray =
    J.cumulativeTrapezoidX(x, y)

/**
 * Running trapezoid integral over equal spacing.
 * @param y see the C library page of this function
 * @param dx see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeTrapezoid(y: FloatArray, dx: Float): FloatArray =
    J.cumulativeTrapezoid(y, dx)

/**
 * Simpson weights for the sample positions.
 * @param x see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsSimpsonX(x: FloatArray): FloatArray =
    J.weightsSimpsonX(x)

/**
 * Running Simpson integral.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun cumulativeSimpsonX(x: FloatArray, y: FloatArray): FloatArray =
    J.cumulativeSimpsonX(x, y)

/**
 * Trapezoid weights between two limits.
 * @param x see the C library page of this function
 * @param a see the C library page of this function
 * @param b see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun weightsBetween(x: FloatArray, a: Float, b: Float): FloatArray =
    J.weightsBetween(x, a, b)

/**
 * Simpson rule over unequally spaced samples.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpsonX(x: FloatArray, y: FloatArray): Float =
    J.simpsonX(x, y)

/**
 * Trapezoid integral with the uncertainty of y.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidXU(x: FloatArray, y: FloatArray, uY: FloatArray): UncertainF32 =
    J.trapezoidXU(x, y, uY).kt()

/**
 * Simpson integral with the uncertainty of y.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun simpsonXU(x: FloatArray, y: FloatArray, uY: FloatArray): UncertainF32 =
    J.simpsonXU(x, y, uY).kt()

/**
 * Weighted sum with a covariance matrix of y.
 * @param weights see the C library page of this function
 * @param y see the C library page of this function
 * @param cov see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun integralUCov(weights: FloatArray, y: FloatArray, cov: FloatArray): UncertainF32 =
    J.integralUCov(weights, y, cov).kt()

/**
 * Weighted sum with an uncertainty common to all samples.
 * @param weights see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @param uCommon see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun integralUWithCommon(weights: FloatArray, y: FloatArray, uY: FloatArray, uCommon: Float): UncertainF32 =
    J.integralUWithCommon(weights, y, uY, uCommon).kt()

/**
 * Trapezoid integral with uncertainty in x and y.
 * @param x see the C library page of this function
 * @param uX see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun trapezoidXyU(x: FloatArray, uX: FloatArray, y: FloatArray, uY: FloatArray): UncertainF32 =
    J.trapezoidXyU(x, uX, y, uY).kt()

/**
 * Peak area above a straight baseline.
 * @param x see the C library page of this function
 * @param y see the C library page of this function
 * @param uY see the C library page of this function
 * @param iStart see the C library page of this function
 * @param iEnd see the C library page of this function
 * @param nBase see the C library page of this function
 * @return the result, with its fields named
 * @throws QuadException when the library rejects an input
 */
fun peakAreaWithBaseline(x: FloatArray, y: FloatArray, uY: FloatArray, iStart: Int, iEnd: Int, nBase: Int): UncertainF32 =
    J.peakAreaWithBaseline(x, y, uY, iStart, iEnd, nBase).kt()


/** Count of supported Gauss-Legendre orders. */
fun gaussLegendreOrderCount(): Long = J.gaussLegendreOrderCount()

/**
 * One supported Gauss-Legendre order.
 * @param index position in the list of orders
 */
fun gaussLegendreOrder(index: Int): Long = J.gaussLegendreOrder(index)

/**
 * Number of points of a Gauss-Kronrod pair.
 * @param pair rule key, 1 to 6
 */
fun pairPoints(pair: Int): Long = J.pairPoints(pair)

/** Version of the C library. */
fun version(): String = J.version()

/**
 * Name of an encoded error.
 * @param code encoded error
 */
fun codeName(code: Int): String = J.codeName(code)

/**
 * Kind of an encoded error.
 * @param code encoded error
 */
fun errorKind(code: Int): ErrorKind = J.errorKind(code)

/**
 * Name of the kind of an encoded error.
 * @param code encoded error
 */
fun errorKindName(code: Int): String = J.errorKindName(code)

/**
 * Name of a status.
 * @param status the status
 */
fun statusName(status: Status): String = J.statusName(status)

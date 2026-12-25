using System.Runtime.InteropServices;

namespace RiceMath.Quad;

/// <summary>Numerical integration: the functions of the RiceMath quad C library.</summary>
public static class Quad
{
    static Quad() => Loader.Install();

    private delegate int Run<T>(nint f, nint c, out T r, ref NativeDetail d);

    private static T Go<T>(Integrand f, Run<T> call)
    {
        ArgumentNullException.ThrowIfNull(f);
        using var cb = new Callback(f);
        var d = default(NativeDetail);
        int code = call(cb.Function, cb.Context, out T r, ref d);
        cb.Finish(code, ref d);
        return r;
    }

    private static T Go<T>(IntegrandF32 f, Run<T> call)
    {
        ArgumentNullException.ThrowIfNull(f);
        using var cb = new CallbackF32(f);
        var d = default(NativeDetail);
        int code = call(cb.Function, cb.Context, out T r, ref d);
        cb.Finish(code, ref d);
        return r;
    }

    private static T Go<T>(IntegrandN f, Run<T> call)
    {
        ArgumentNullException.ThrowIfNull(f);
        using var cb = new CallbackN(f);
        var d = default(NativeDetail);
        int code = call(cb.Function, cb.Context, out T r, ref d);
        cb.Finish(code, ref d);
        return r;
    }

    private static T Go<T>(IntegrandNF32 f, Run<T> call)
    {
        ArgumentNullException.ThrowIfNull(f);
        using var cb = new CallbackNF32(f);
        var d = default(NativeDetail);
        int code = call(cb.Function, cb.Context, out T r, ref d);
        cb.Finish(code, ref d);
        return r;
    }

    private static void Check(int code, ref NativeDetail d)
    {
        if (code != 0) throw new QuadException(code, ref d);
    }

    /// <summary>The version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? "";

    /// <summary>The default tolerances and budget.</summary>
    /// <returns>The options.</returns>
    public static Options OptionsDefault()
    {
        var d = default(NativeDetail);
        Check(Native.OptionsDefault(out Options o), ref d);
        return o;
    }

    /// <summary>The default tolerances and budget, float form.</summary>
    /// <returns>The options.</returns>
    public static OptionsF32 OptionsDefaultF32()
    {
        var d = default(NativeDetail);
        Check(Native.OptionsDefaultF32(out OptionsF32 o), ref d);
        return o;
    }

    /// <summary>How many Gauss-Legendre orders the library supports.</summary>
    /// <returns>The count.</returns>
    public static uint GaussLegendreOrderCount() => Native.GaussLegendreOrderCount();

    /// <summary>The Gauss-Legendre order at an index.</summary>
    /// <param name="index">Zero-based index.</param>
    /// <returns>The order, or zero when the index is not valid.</returns>
    public static uint GaussLegendreOrder(uint index) => Native.GaussLegendreOrder(index);

    /// <summary>The number of points of a Gauss-Kronrod pair.</summary>
    /// <param name="pair">The pair.</param>
    /// <returns>The count, or zero when the pair is not valid.</returns>
    public static uint PairPoints(Pair pair) => Native.PairPoints((uint)pair);

    /// <summary>Gauss-Legendre rule of n points.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="n">Order.</param>
    /// <returns>The integral.</returns>
    public static double GaussLegendre(Integrand f, double a, double b, uint n) =>
        Go<double>(f, (nint fn, nint c, out double r, ref NativeDetail d) => Native.GaussLegendre(fn, c, a, b, n, out r, ref d));

    /// <summary>Gauss-Legendre rule of n points, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="n">Order.</param>
    /// <returns>The integral.</returns>
    public static float GaussLegendre(IntegrandF32 f, float a, float b, uint n) =>
        Go<float>(f, (nint fn, nint c, out float r, ref NativeDetail d) => Native.GaussLegendreF32(fn, c, a, b, n, out r, ref d));

    /// <summary>One Gauss-Kronrod rule.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="pair">The pair.</param>
    /// <returns>The rule result.</returns>
    public static Rule GaussKronrod(Integrand f, double a, double b, Pair pair) =>
        Go<Rule>(f, (nint fn, nint c, out Rule r, ref NativeDetail d) => Native.GaussKronrod(fn, c, a, b, (uint)pair, out r, ref d));

    /// <summary>One Gauss-Kronrod rule, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="pair">The pair.</param>
    /// <returns>The rule result.</returns>
    public static RuleF32 GaussKronrod(IntegrandF32 f, float a, float b, Pair pair) =>
        Go<RuleF32>(f, (nint fn, nint c, out RuleF32 r, ref NativeDetail d) => Native.GaussKronrodF32(fn, c, a, b, (uint)pair, out r, ref d));

    /// <summary>QAG adaptive bisection.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="pair">The pair.</param> <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Qag(Integrand f, double a, double b, Pair pair, uint limit, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.Qag(fn, c, a, b, (uint)pair, limit, in options, out r, ref d));

    /// <summary>QAG adaptive bisection, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="pair">The pair.</param> <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Qag(IntegrandF32 f, float a, float b, Pair pair, uint limit, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.QagF32(fn, c, a, b, (uint)pair, limit, in options, out r, ref d));

    /// <summary>QAGS adaptive solve with extrapolation.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Qags(Integrand f, double a, double b, uint limit, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.Qags(fn, c, a, b, limit, in options, out r, ref d));

    /// <summary>QAGS adaptive solve with extrapolation, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Qags(IntegrandF32 f, float a, float b, uint limit, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.QagsF32(fn, c, a, b, limit, in options, out r, ref d));

    /// <summary>Cauchy principal value of f(x) / (x - c) from a to b; c is inside the range and f leaves out the factor 1 / (x - c).</summary>
    /// <param name="f">The function without the factor.</param> <param name="a">Lower limit.</param> <param name="b">Upper limit.</param> <param name="c">Pole, in the same units as x.</param> <param name="limit">Workspace size: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The value, with units of f times units of x.</returns>
    public static Integral CauchyPv(Integrand f, double a, double b, double c, uint limit, Options options) =>
        Go<Integral>(f, (nint fn, nint cx, out Integral r, ref NativeDetail d) => Native.CauchyPv(fn, cx, a, b, c, limit, in options, out r, ref d));

    /// <summary>Cauchy principal value of f(x) / (x - c) over the whole line.</summary>
    /// <param name="f">The function without the factor.</param> <param name="c">Pole.</param> <param name="limit">Workspace size: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The value, with units of f times units of x.</returns>
    public static Integral CauchyPvInfinite(Integrand f, double c, uint limit, Options options) =>
        Go<Integral>(f, (nint fn, nint cx, out Integral r, ref NativeDetail d) => Native.CauchyPvInfinite(fn, cx, c, limit, in options, out r, ref d));

    /// <summary>QAGI solve over an infinite range.</summary>
    /// <param name="f">The function.</param> <param name="a">First end.</param> <param name="b">Second end.</param>
    /// <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Qagi(Integrand f, double a, double b, uint limit, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.Qagi(fn, c, a, b, limit, in options, out r, ref d));

    /// <summary>Cauchy principal value of f(x) / (x - c) from a to b; c is inside the range and f leaves out the factor 1 / (x - c).</summary>
    /// <param name="f">The function without the factor.</param> <param name="a">Lower limit.</param> <param name="b">Upper limit.</param> <param name="c">Pole, in the same units as x.</param> <param name="limit">Workspace size: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The value, with units of f times units of x.</returns>
    public static IntegralF32 CauchyPv(IntegrandF32 f, float a, float b, float c, uint limit, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint cx, out IntegralF32 r, ref NativeDetail d) => Native.CauchyPvF32(fn, cx, a, b, c, limit, in options, out r, ref d));

    /// <summary>Cauchy principal value of f(x) / (x - c) over the whole line.</summary>
    /// <param name="f">The function without the factor.</param> <param name="c">Pole.</param> <param name="limit">Workspace size: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The value, with units of f times units of x.</returns>
    public static IntegralF32 CauchyPvInfinite(IntegrandF32 f, float c, uint limit, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint cx, out IntegralF32 r, ref NativeDetail d) => Native.CauchyPvInfiniteF32(fn, cx, c, limit, in options, out r, ref d));

    /// <summary>QAGI solve over an infinite range, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">First end.</param> <param name="b">Second end.</param>
    /// <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Qagi(IntegrandF32 f, float a, float b, uint limit, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.QagiF32(fn, c, a, b, limit, in options, out r, ref d));

    /// <summary>QAGP solve with break points.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="points">Break points.</param> <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Qagp(Integrand f, double a, double b, ReadOnlySpan<double> points, uint limit, Options options)
    {
        double[] p = points.ToArray();
        return Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) =>
            Native.Qagp(fn, c, a, b, in MemoryMarshal.GetReference(p.AsSpan()), (nuint)p.Length, limit, in options, out r, ref d));
    }

    /// <summary>QAGP solve with break points, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param>
    /// <param name="points">Break points.</param> <param name="limit">Workspace limit: 50, 200 or 1000.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Qagp(IntegrandF32 f, float a, float b, ReadOnlySpan<float> points, uint limit, OptionsF32 options)
    {
        float[] p = points.ToArray();
        return Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) =>
            Native.QagpF32(fn, c, a, b, in MemoryMarshal.GetReference(p.AsSpan()), (nuint)p.Length, limit, in options, out r, ref d));
    }

    /// <summary>Tanh-sinh rule over a finite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral TanhSinh(Integrand f, double a, double b, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.TanhSinh(fn, c, a, b, in options, out r, ref d));

    /// <summary>Tanh-sinh rule over a finite range, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 TanhSinh(IntegrandF32 f, float a, float b, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.TanhSinhF32(fn, c, a, b, in options, out r, ref d));

    /// <summary>Exp-sinh rule over a half-infinite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Finite end.</param> <param name="b">Infinite end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral ExpSinh(Integrand f, double a, double b, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.ExpSinh(fn, c, a, b, in options, out r, ref d));

    /// <summary>Exp-sinh rule over a half-infinite range, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Finite end.</param> <param name="b">Infinite end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 ExpSinh(IntegrandF32 f, float a, float b, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.ExpSinhF32(fn, c, a, b, in options, out r, ref d));

    /// <summary>Sinh-sinh rule over the whole line.</summary>
    /// <param name="f">The function.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral SinhSinh(Integrand f, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.SinhSinh(fn, c, in options, out r, ref d));

    /// <summary>Sinh-sinh rule over the whole line, float form.</summary>
    /// <param name="f">The function.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 SinhSinh(IntegrandF32 f, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.SinhSinhF32(fn, c, in options, out r, ref d));

    /// <summary>Romberg extrapolation of the trapezoid rule.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Romberg(Integrand f, double a, double b, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.Romberg(fn, c, a, b, in options, out r, ref d));

    /// <summary>Romberg extrapolation of the trapezoid rule, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Romberg(IntegrandF32 f, float a, float b, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.RombergF32(fn, c, a, b, in options, out r, ref d));

    /// <summary>Adaptive Simpson rule.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral AdaptiveSimpson(Integrand f, double a, double b, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.AdaptiveSimpson(fn, c, a, b, in options, out r, ref d));

    /// <summary>Adaptive Simpson rule, float form.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 AdaptiveSimpson(IntegrandF32 f, float a, float b, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.AdaptiveSimpsonF32(fn, c, a, b, in options, out r, ref d));

    /// <summary>Trapezoid rule for equally spaced samples.</summary>
    /// <param name="y">The samples.</param> <param name="dx">The spacing.</param>
    /// <returns>The integral.</returns>
    public static double Trapezoid(ReadOnlySpan<double> y, double dx)
    {
        var d = default(NativeDetail);
        Check(Native.Trapezoid(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, out double r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid rule for equally spaced samples, float form.</summary>
    /// <param name="y">The samples.</param> <param name="dx">The spacing.</param>
    /// <returns>The integral.</returns>
    public static float Trapezoid(ReadOnlySpan<float> y, float dx)
    {
        var d = default(NativeDetail);
        Check(Native.TrapezoidF32(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, out float r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid rule with coordinates.</summary>
    /// <param name="x">The coordinates.</param> <param name="y">The samples.</param>
    /// <returns>The integral.</returns>
    public static double TrapezoidX(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        var d = default(NativeDetail);
        nuint n = (nuint)Math.Max(x.Length, y.Length);
        if (x.Length != y.Length) throw LengthError(x.Length, y.Length);
        Check(Native.TrapezoidX(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), n, out double r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid rule with coordinates, float form.</summary>
    /// <param name="x">The coordinates.</param> <param name="y">The samples.</param>
    /// <returns>The integral.</returns>
    public static float TrapezoidX(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        var d = default(NativeDetail);
        nuint n = (nuint)Math.Max(x.Length, y.Length);
        if (x.Length != y.Length) throw LengthError(x.Length, y.Length);
        Check(Native.TrapezoidXF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), n, out float r, ref d), ref d);
        return r;
    }

    private static ArgumentException LengthError(int x, int y) =>
        new($"x has {x} values and y has {y} values; they must have the same length.");

    /// <summary>Simpson rule for equally spaced samples.</summary>
    /// <param name="y">The samples.</param> <param name="dx">The spacing.</param>
    /// <returns>The integral.</returns>
    public static double Simpson(ReadOnlySpan<double> y, double dx)
    {
        var d = default(NativeDetail);
        Check(Native.Simpson(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, out double r, ref d), ref d);
        return r;
    }

    /// <summary>Simpson rule for equally spaced samples, float form.</summary>
    /// <param name="y">The samples.</param> <param name="dx">The spacing.</param>
    /// <returns>The integral.</returns>
    public static float Simpson(ReadOnlySpan<float> y, float dx)
    {
        var d = default(NativeDetail);
        Check(Native.SimpsonF32(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, out float r, ref d), ref d);
        return r;
    }

    /// <summary>Wynn epsilon extrapolation of a sequence.</summary>
    /// <param name="terms">The terms of the sequence.</param>
    /// <returns>The limit and its error estimate.</returns>
    public static Extrapolation EpsilonLimit(ReadOnlySpan<double> terms)
    {
        var d = default(NativeDetail);
        Check(Native.EpsilonLimit(in MemoryMarshal.GetReference(terms), (nuint)terms.Length, out Extrapolation r, ref d), ref d);
        return r;
    }

    /// <summary>Wynn epsilon extrapolation of a sequence, float form.</summary>
    /// <param name="terms">The terms of the sequence.</param>
    /// <returns>The limit and its error estimate.</returns>
    public static ExtrapolationF32 EpsilonLimit(ReadOnlySpan<float> terms)
    {
        var d = default(NativeDetail);
        Check(Native.EpsilonLimitF32(in MemoryMarshal.GetReference(terms), (nuint)terms.Length, out ExtrapolationF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Integral of f(x) sin(omega x) from 0 to infinity; omega is above 0.</summary>
    /// <param name="f">The function.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral OouraSin(Integrand f, double omega, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.OouraSin(fn, c, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) cos(omega x) from 0 to infinity; omega is above 0.</summary>
    /// <param name="f">The function.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral OouraCos(Integrand f, double omega, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.OouraCos(fn, c, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) sin(omega x) over a finite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral FilonSin(Integrand f, double a, double b, double omega, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.FilonSin(fn, c, a, b, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) cos(omega x) over a finite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral FilonCos(Integrand f, double a, double b, double omega, Options options) =>
        Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) => Native.FilonCos(fn, c, a, b, omega, in options, out r, ref d));

    /// <summary>Adaptive cubature on a box of 2 to 8 dimensions.</summary>
    /// <param name="f">The function of the point.</param> <param name="lower">Lower limits.</param> <param name="upper">Upper limits.</param>
    /// <param name="limit">Box list size: 25, 50 or 100.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static Integral Cubature(IntegrandN f, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper, uint limit, Options options)
    {
        double[] lo = lower.ToArray();
        double[] hi = upper.ToArray();
        return Go<Integral>(f, (nint fn, nint c, out Integral r, ref NativeDetail d) =>
            Native.Cubature(fn, c, (uint)lo.Length, in MemoryMarshal.GetReference(lo.AsSpan()), in MemoryMarshal.GetReference(hi.AsSpan()), limit, in options, out r, ref d));
    }

    /// <summary>Degree 2 rule on a triangle: 3 corners of 2 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> 
    /// <returns>The integral over the shape.</returns>
    public static double TriangleSym2(IntegrandN f, ReadOnlySpan<double> vertices)
    {
        double[] v = vertices.ToArray();
        return Go<double>(f, (nint fn, nint c, out double r, ref NativeDetail d) =>
            Native.TriangleSym2(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), out r, ref d));
    }

    /// <summary>Degree 2 rule on a tetrahedron: 4 corners of 3 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> 
    /// <returns>The integral over the shape.</returns>
    public static double TetrahedronSym2(IntegrandN f, ReadOnlySpan<double> vertices)
    {
        double[] v = vertices.ToArray();
        return Go<double>(f, (nint fn, nint c, out double r, ref NativeDetail d) =>
            Native.TetrahedronSym2(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), out r, ref d));
    }

    /// <summary>Gauss rule on a triangle: 3 corners of 2 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> <param name="order">Gauss order.</param> 
    /// <returns>The integral over the shape.</returns>
    public static double TriangleGauss(IntegrandN f, ReadOnlySpan<double> vertices, uint order)
    {
        double[] v = vertices.ToArray();
        return Go<double>(f, (nint fn, nint c, out double r, ref NativeDetail d) =>
            Native.TriangleGauss(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), order, out r, ref d));
    }

    /// <summary>Gauss rule on a tetrahedron: 4 corners of 3 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> <param name="order">Gauss order.</param> 
    /// <returns>The integral over the shape.</returns>
    public static double TetrahedronGauss(IntegrandN f, ReadOnlySpan<double> vertices, uint order)
    {
        double[] v = vertices.ToArray();
        return Go<double>(f, (nint fn, nint c, out double r, ref NativeDetail d) =>
            Native.TetrahedronGauss(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), order, out r, ref d));
    }

    /// <summary>Integral of f(x) sin(omega x) from 0 to infinity; omega is above 0.</summary>
    /// <param name="f">The function.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 OouraSin(IntegrandF32 f, float omega, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.OouraSinF32(fn, c, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) cos(omega x) from 0 to infinity; omega is above 0.</summary>
    /// <param name="f">The function.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 OouraCos(IntegrandF32 f, float omega, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.OouraCosF32(fn, c, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) sin(omega x) over a finite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 FilonSin(IntegrandF32 f, float a, float b, float omega, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.FilonSinF32(fn, c, a, b, omega, in options, out r, ref d));

    /// <summary>Integral of f(x) cos(omega x) over a finite range.</summary>
    /// <param name="f">The function.</param> <param name="a">Lower end.</param> <param name="b">Upper end.</param> <param name="omega">Angular frequency.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 FilonCos(IntegrandF32 f, float a, float b, float omega, OptionsF32 options) =>
        Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) => Native.FilonCosF32(fn, c, a, b, omega, in options, out r, ref d));

    /// <summary>Adaptive cubature on a box of 2 to 8 dimensions.</summary>
    /// <param name="f">The function of the point.</param> <param name="lower">Lower limits.</param> <param name="upper">Upper limits.</param>
    /// <param name="limit">Box list size: 25, 50 or 100.</param> <param name="options">Tolerances.</param>
    /// <returns>The integral.</returns>
    public static IntegralF32 Cubature(IntegrandNF32 f, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper, uint limit, OptionsF32 options)
    {
        float[] lo = lower.ToArray();
        float[] hi = upper.ToArray();
        return Go<IntegralF32>(f, (nint fn, nint c, out IntegralF32 r, ref NativeDetail d) =>
            Native.CubatureF32(fn, c, (uint)lo.Length, in MemoryMarshal.GetReference(lo.AsSpan()), in MemoryMarshal.GetReference(hi.AsSpan()), limit, in options, out r, ref d));
    }

    /// <summary>Degree 2 rule on a triangle: 3 corners of 2 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> 
    /// <returns>The integral over the shape.</returns>
    public static float TriangleSym2(IntegrandNF32 f, ReadOnlySpan<float> vertices)
    {
        float[] v = vertices.ToArray();
        return Go<float>(f, (nint fn, nint c, out float r, ref NativeDetail d) =>
            Native.TriangleSym2F32(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), out r, ref d));
    }

    /// <summary>Degree 2 rule on a tetrahedron: 4 corners of 3 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> 
    /// <returns>The integral over the shape.</returns>
    public static float TetrahedronSym2(IntegrandNF32 f, ReadOnlySpan<float> vertices)
    {
        float[] v = vertices.ToArray();
        return Go<float>(f, (nint fn, nint c, out float r, ref NativeDetail d) =>
            Native.TetrahedronSym2F32(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), out r, ref d));
    }

    /// <summary>Gauss rule on a triangle: 3 corners of 2 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> <param name="order">Gauss order.</param> 
    /// <returns>The integral over the shape.</returns>
    public static float TriangleGauss(IntegrandNF32 f, ReadOnlySpan<float> vertices, uint order)
    {
        float[] v = vertices.ToArray();
        return Go<float>(f, (nint fn, nint c, out float r, ref NativeDetail d) =>
            Native.TriangleGaussF32(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), order, out r, ref d));
    }

    /// <summary>Gauss rule on a tetrahedron: 4 corners of 3 values.</summary>
    /// <param name="f">The function of the point.</param> <param name="vertices">The corners, row by row.</param> <param name="order">Gauss order.</param> 
    /// <returns>The integral over the shape.</returns>
    public static float TetrahedronGauss(IntegrandNF32 f, ReadOnlySpan<float> vertices, uint order)
    {
        float[] v = vertices.ToArray();
        return Go<float>(f, (nint fn, nint c, out float r, ref NativeDetail d) =>
            Native.TetrahedronGaussF32(fn, c, in MemoryMarshal.GetReference(v.AsSpan()), order, out r, ref d));
    }

    /// <summary>Trapezoid weights for the coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static double[] WeightsTrapezoidX(ReadOnlySpan<double> x)
    {
        var d = default(NativeDetail);
        var buf = new double[x.Length];
        Check(Native.WeightsTrapezoidX(in MemoryMarshal.GetReference(x), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running trapezoid integral at each coordinate.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static double[] CumulativeTrapezoidX(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var buf = new double[x.Length];
        Check(Native.CumulativeTrapezoidX(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running trapezoid integral for equal spacing.</summary>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="dx">Scalar input.</param>
    /// <returns>The result.</returns>
    public static double[] CumulativeTrapezoid(ReadOnlySpan<double> y, double dx)
    {
        var d = default(NativeDetail);
        var buf = new double[y.Length];
        Check(Native.CumulativeTrapezoid(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Simpson weights for the coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static double[] WeightsSimpsonX(ReadOnlySpan<double> x)
    {
        var d = default(NativeDetail);
        var buf = new double[x.Length];
        Check(Native.WeightsSimpsonX(in MemoryMarshal.GetReference(x), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running Simpson integral at each coordinate.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static double[] CumulativeSimpsonX(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var buf = new double[x.Length];
        Check(Native.CumulativeSimpsonX(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Weights for the area between the limits a and b.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="a">Scalar input.</param>
    /// <param name="b">Scalar input.</param>
    /// <returns>The result.</returns>
    public static double[] WeightsBetween(ReadOnlySpan<double> x, double a, double b)
    {
        var d = default(NativeDetail);
        var buf = new double[x.Length];
        Check(Native.WeightsBetween(in MemoryMarshal.GetReference(x), (nuint)x.Length, a, b, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Simpson rule with coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static double SimpsonX(ReadOnlySpan<double> x, ReadOnlySpan<double> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.SimpsonX(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, out double r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid integral and its standard uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static Uncertain TrapezoidXU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.TrapezoidXU(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Simpson integral and its standard uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static Uncertain SimpsonXU(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var work = new double[x.Length];
        Check(Native.SimpsonXU(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, ref MemoryMarshal.GetReference(work.AsSpan()), out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Weighted integral and its uncertainty for a covariance matrix (n * n values, row by row).</summary>
    /// <param name="weights">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="cov">Covariance matrix, row by row.</param>
    /// <returns>The result.</returns>
    public static Uncertain IntegralUCov(ReadOnlySpan<double> weights, ReadOnlySpan<double> y, ReadOnlySpan<double> cov)
    {
        var d = default(NativeDetail);
        if (y.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        if ((long)weights.Length * weights.Length != cov.Length) throw new ArgumentException("cov must hold n * n values.");
        Check(Native.IntegralUCov(in MemoryMarshal.GetReference(weights), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(cov), (nuint)weights.Length, out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Weighted integral and its uncertainty with a common uncertainty.</summary>
    /// <param name="weights">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <param name="uCommon">Scalar input.</param>
    /// <returns>The result.</returns>
    public static Uncertain IntegralUWithCommon(ReadOnlySpan<double> weights, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, double uCommon)
    {
        var d = default(NativeDetail);
        if (y.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.IntegralUWithCommon(in MemoryMarshal.GetReference(weights), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)weights.Length, uCommon, out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid integral and its uncertainty when x and y are uncertain.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="uX">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static Uncertain TrapezoidXyU(ReadOnlySpan<double> x, ReadOnlySpan<double> uX, ReadOnlySpan<double> y, ReadOnlySpan<double> uY)
    {
        var d = default(NativeDetail);
        if (uX.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.TrapezoidXyU(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(uX), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Peak area over a straight baseline and its uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <param name="iStart">First peak index.</param>
    /// <param name="iEnd">Last peak index.</param>
    /// <param name="nBase">Samples in each baseline window.</param>
    /// <returns>The result.</returns>
    public static Uncertain PeakAreaWithBaseline(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> uY, int iStart, int iEnd, int nBase)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.PeakAreaWithBaseline(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, (nuint)iStart, (nuint)iEnd, (nuint)nBase, out Uncertain r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid weights for the coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static float[] WeightsTrapezoidX(ReadOnlySpan<float> x)
    {
        var d = default(NativeDetail);
        var buf = new float[x.Length];
        Check(Native.WeightsTrapezoidXF32(in MemoryMarshal.GetReference(x), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running trapezoid integral at each coordinate.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static float[] CumulativeTrapezoidX(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var buf = new float[x.Length];
        Check(Native.CumulativeTrapezoidXF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running trapezoid integral for equal spacing.</summary>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="dx">Scalar input.</param>
    /// <returns>The result.</returns>
    public static float[] CumulativeTrapezoid(ReadOnlySpan<float> y, float dx)
    {
        var d = default(NativeDetail);
        var buf = new float[y.Length];
        Check(Native.CumulativeTrapezoidF32(in MemoryMarshal.GetReference(y), (nuint)y.Length, dx, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Simpson weights for the coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static float[] WeightsSimpsonX(ReadOnlySpan<float> x)
    {
        var d = default(NativeDetail);
        var buf = new float[x.Length];
        Check(Native.WeightsSimpsonXF32(in MemoryMarshal.GetReference(x), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Running Simpson integral at each coordinate.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static float[] CumulativeSimpsonX(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var buf = new float[x.Length];
        Check(Native.CumulativeSimpsonXF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Weights for the area between the limits a and b.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="a">Scalar input.</param>
    /// <param name="b">Scalar input.</param>
    /// <returns>The result.</returns>
    public static float[] WeightsBetween(ReadOnlySpan<float> x, float a, float b)
    {
        var d = default(NativeDetail);
        var buf = new float[x.Length];
        Check(Native.WeightsBetweenF32(in MemoryMarshal.GetReference(x), (nuint)x.Length, a, b, ref MemoryMarshal.GetReference(buf.AsSpan()), ref d), ref d);
        return buf;
    }

    /// <summary>Simpson rule with coordinates.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static float SimpsonX(ReadOnlySpan<float> x, ReadOnlySpan<float> y)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.SimpsonXF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), (nuint)x.Length, out float r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid integral and its standard uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 TrapezoidXU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.TrapezoidXUF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, out UncertainF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Simpson integral and its standard uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 SimpsonXU(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        var work = new float[x.Length];
        Check(Native.SimpsonXUF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, ref MemoryMarshal.GetReference(work.AsSpan()), out UncertainF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Weighted integral and its uncertainty for a covariance matrix (n * n values, row by row).</summary>
    /// <param name="weights">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="cov">Covariance matrix, row by row.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 IntegralUCov(ReadOnlySpan<float> weights, ReadOnlySpan<float> y, ReadOnlySpan<float> cov)
    {
        var d = default(NativeDetail);
        if (y.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        if ((long)weights.Length * weights.Length != cov.Length) throw new ArgumentException("cov must hold n * n values.");
        Check(Native.IntegralUCovF32(in MemoryMarshal.GetReference(weights), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(cov), (nuint)weights.Length, out UncertainF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Weighted integral and its uncertainty with a common uncertainty.</summary>
    /// <param name="weights">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <param name="uCommon">Scalar input.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 IntegralUWithCommon(ReadOnlySpan<float> weights, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, float uCommon)
    {
        var d = default(NativeDetail);
        if (y.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != weights.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.IntegralUWithCommonF32(in MemoryMarshal.GetReference(weights), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)weights.Length, uCommon, out UncertainF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Trapezoid integral and its uncertainty when x and y are uncertain.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="uX">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 TrapezoidXyU(ReadOnlySpan<float> x, ReadOnlySpan<float> uX, ReadOnlySpan<float> y, ReadOnlySpan<float> uY)
    {
        var d = default(NativeDetail);
        if (uX.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.TrapezoidXyUF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(uX), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, out UncertainF32 r, ref d), ref d);
        return r;
    }

    /// <summary>Peak area over a straight baseline and its uncertainty.</summary>
    /// <param name="x">Values; all arrays have the same length.</param>
    /// <param name="y">Values; all arrays have the same length.</param>
    /// <param name="uY">Values; all arrays have the same length.</param>
    /// <param name="iStart">First peak index.</param>
    /// <param name="iEnd">Last peak index.</param>
    /// <param name="nBase">Samples in each baseline window.</param>
    /// <returns>The result.</returns>
    public static UncertainF32 PeakAreaWithBaseline(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> uY, int iStart, int iEnd, int nBase)
    {
        var d = default(NativeDetail);
        if (y.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        if (uY.Length != x.Length) throw new ArgumentException("The arrays must have the same length.");
        Check(Native.PeakAreaWithBaselineF32(in MemoryMarshal.GetReference(x), in MemoryMarshal.GetReference(y), in MemoryMarshal.GetReference(uY), (nuint)x.Length, (nuint)iStart, (nuint)iEnd, (nuint)nBase, out UncertainF32 r, ref d), ref d);
        return r;
    }
}

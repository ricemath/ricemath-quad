using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Quad;

/// <summary>Finds the C library: RICEMATH_QUAD_LIB, then the package, then the system search.</summary>
internal static class Loader
{
    internal const string Name = "ricemath_quad_capi";
    internal const string Variable = "RICEMATH_QUAD_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? Name + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + Name + ".dylib"
        : "lib" + Name + ".so";

    /// <summary>The folder name of the package for this platform, for example linux-x64.</summary>
    internal static string PackageRid =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux") + "-"
        + RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();

    internal static void Install() =>
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path) =>
        Resolve(name, assembly, path, Environment.GetEnvironmentVariable(Variable));

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path, string? file)
    {
        if (name != Name) return IntPtr.Zero;
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle)) return handle;
            throw Missing($"the file named by {Variable} ({file}) cannot be loaded");
        }
        string rid = PackageRid;
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle)) return packagedHandle;
        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr systemHandle)) return systemHandle;
        throw Missing($"no library was found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"Cannot load the RiceMath quad C library: {why}. Set the environment variable {Variable} to the file {FileName}.");
}

/// <summary>Holds a callback for the length of one C call and keeps its exception.</summary>
internal sealed unsafe class Callback : IDisposable
{
    private readonly Integrand _f;
    private GCHandle _handle;
    private ExceptionDispatchInfo? _error;

    internal Callback(Integrand f)
    {
        _f = f;
        _handle = GCHandle.Alloc(this);
    }

    internal nint Function => (nint)(delegate* unmanaged[Cdecl]<double, nint, double>)&Trampoline;
    internal nint Context => GCHandle.ToIntPtr(_handle);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static double Trampoline(double x, nint ctx)
    {
        var self = (Callback)GCHandle.FromIntPtr(ctx).Target!;
        if (self._error is not null) return double.NaN;
        try { return self._f(x); }
        catch (Exception e) { self._error = ExceptionDispatchInfo.Capture(e); return double.NaN; }
    }

    /// <summary>Throws the callback exception, or the library error, or does nothing.</summary>
    internal void Finish(int code, ref NativeDetail detail)
    {
        _error?.Throw();
        if (code != 0) throw new QuadException(code, ref detail);
    }

    public void Dispose() => _handle.Free();
}

/// <summary>Holds a float callback for the length of one C call.</summary>
internal sealed unsafe class CallbackF32 : IDisposable
{
    private readonly IntegrandF32 _f;
    private GCHandle _handle;
    private ExceptionDispatchInfo? _error;

    internal CallbackF32(IntegrandF32 f)
    {
        _f = f;
        _handle = GCHandle.Alloc(this);
    }

    internal nint Function => (nint)(delegate* unmanaged[Cdecl]<float, nint, float>)&Trampoline;
    internal nint Context => GCHandle.ToIntPtr(_handle);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static float Trampoline(float x, nint ctx)
    {
        var self = (CallbackF32)GCHandle.FromIntPtr(ctx).Target!;
        if (self._error is not null) return float.NaN;
        try { return self._f(x); }
        catch (Exception e) { self._error = ExceptionDispatchInfo.Capture(e); return float.NaN; }
    }

    internal void Finish(int code, ref NativeDetail detail)
    {
        _error?.Throw();
        if (code != 0) throw new QuadException(code, ref detail);
    }

    public void Dispose() => _handle.Free();
}

internal static partial class Native
{
    private const string L = Loader.Name;

    [LibraryImport(L, EntryPoint = "rm_quad_options_default")] internal static partial int OptionsDefault(out Options o);
    [LibraryImport(L, EntryPoint = "rm_quad_gauss_legendre")] internal static partial int GaussLegendre(nint f, nint c, double a, double b, uint n, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_gauss_kronrod")] internal static partial int GaussKronrod(nint f, nint c, double a, double b, uint pair, out Rule r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qag")] internal static partial int Qag(nint f, nint c, double a, double b, uint pair, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qags")] internal static partial int Qags(nint f, nint c, double a, double b, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cauchy_pv")] internal static partial int CauchyPv(nint f, nint c, double a, double b, double x, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cauchy_pv_infinite")] internal static partial int CauchyPvInfinite(nint f, nint c, double x, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qagi")] internal static partial int Qagi(nint f, nint c, double a, double b, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qagp")] internal static partial int Qagp(nint f, nint c, double a, double b, in double p, nuint np, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_ooura_sin")] internal static partial int OouraSin(nint f, nint c, double w, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_ooura_cos")] internal static partial int OouraCos(nint f, nint c, double w, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_filon_sin")] internal static partial int FilonSin(nint f, nint c, double a, double b, double w, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_filon_cos")] internal static partial int FilonCos(nint f, nint c, double a, double b, double w, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cubature")] internal static partial int Cubature(nint f, nint c, uint dim, in double lo, in double hi, uint limit, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_triangle_sym2")] internal static partial int TriangleSym2(nint f, nint c, in double v, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tetrahedron_sym2")] internal static partial int TetrahedronSym2(nint f, nint c, in double v, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_triangle_gauss")] internal static partial int TriangleGauss(nint f, nint c, in double v, uint order, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tetrahedron_gauss")] internal static partial int TetrahedronGauss(nint f, nint c, in double v, uint order, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_ooura_sin_f32")] internal static partial int OouraSinF32(nint f, nint c, float w, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_ooura_cos_f32")] internal static partial int OouraCosF32(nint f, nint c, float w, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_filon_sin_f32")] internal static partial int FilonSinF32(nint f, nint c, float a, float b, float w, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_filon_cos_f32")] internal static partial int FilonCosF32(nint f, nint c, float a, float b, float w, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cubature_f32")] internal static partial int CubatureF32(nint f, nint c, uint dim, in float lo, in float hi, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_triangle_sym2_f32")] internal static partial int TriangleSym2F32(nint f, nint c, in float v, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tetrahedron_sym2_f32")] internal static partial int TetrahedronSym2F32(nint f, nint c, in float v, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_triangle_gauss_f32")] internal static partial int TriangleGaussF32(nint f, nint c, in float v, uint order, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tetrahedron_gauss_f32")] internal static partial int TetrahedronGaussF32(nint f, nint c, in float v, uint order, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tanh_sinh")] internal static partial int TanhSinh(nint f, nint c, double a, double b, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_exp_sinh")] internal static partial int ExpSinh(nint f, nint c, double a, double b, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_sinh_sinh")] internal static partial int SinhSinh(nint f, nint c, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_romberg")] internal static partial int Romberg(nint f, nint c, double a, double b, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_adaptive_simpson")] internal static partial int AdaptiveSimpson(nint f, nint c, double a, double b, in Options o, out Integral r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid")] internal static partial int Trapezoid(in double y, nuint n, double dx, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_x")] internal static partial int TrapezoidX(in double x, in double y, nuint n, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson")] internal static partial int Simpson(in double y, nuint n, double dx, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_epsilon_limit")] internal static partial int EpsilonLimit(in double t, nuint n, out Extrapolation r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_trapezoid_x")] internal static partial int WeightsTrapezoidX(in double x, nuint n, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_trapezoid_x")] internal static partial int CumulativeTrapezoidX(in double x, in double y, nuint n, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_trapezoid")] internal static partial int CumulativeTrapezoid(in double y, nuint n, double dx, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_simpson_x")] internal static partial int WeightsSimpsonX(in double x, nuint n, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_simpson_x")] internal static partial int CumulativeSimpsonX(in double x, in double y, nuint n, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_between")] internal static partial int WeightsBetween(in double x, nuint n, double a, double b, ref double buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson_x")] internal static partial int SimpsonX(in double x, in double y, nuint n, out double r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_x_u")] internal static partial int TrapezoidXU(in double x, in double y, in double uY, nuint n, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson_x_u")] internal static partial int SimpsonXU(in double x, in double y, in double uY, nuint n, ref double work, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_integral_u_cov")] internal static partial int IntegralUCov(in double weights, in double y, in double cov, nuint n, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_integral_u_with_common")] internal static partial int IntegralUWithCommon(in double weights, in double y, in double uY, nuint n, double uCommon, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_xy_u")] internal static partial int TrapezoidXyU(in double x, in double uX, in double y, in double uY, nuint n, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_peak_area_with_baseline")] internal static partial int PeakAreaWithBaseline(in double x, in double y, in double uY, nuint n, nuint iStart, nuint iEnd, nuint nBase, out Uncertain r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_trapezoid_x_f32")] internal static partial int WeightsTrapezoidXF32(in float x, nuint n, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_trapezoid_x_f32")] internal static partial int CumulativeTrapezoidXF32(in float x, in float y, nuint n, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_trapezoid_f32")] internal static partial int CumulativeTrapezoidF32(in float y, nuint n, float dx, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_simpson_x_f32")] internal static partial int WeightsSimpsonXF32(in float x, nuint n, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cumulative_simpson_x_f32")] internal static partial int CumulativeSimpsonXF32(in float x, in float y, nuint n, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_weights_between_f32")] internal static partial int WeightsBetweenF32(in float x, nuint n, float a, float b, ref float buf, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson_x_f32")] internal static partial int SimpsonXF32(in float x, in float y, nuint n, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_x_u_f32")] internal static partial int TrapezoidXUF32(in float x, in float y, in float uY, nuint n, out UncertainF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson_x_u_f32")] internal static partial int SimpsonXUF32(in float x, in float y, in float uY, nuint n, ref float work, out UncertainF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_integral_u_cov_f32")] internal static partial int IntegralUCovF32(in float weights, in float y, in float cov, nuint n, out UncertainF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_integral_u_with_common_f32")] internal static partial int IntegralUWithCommonF32(in float weights, in float y, in float uY, nuint n, float uCommon, out UncertainF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_xy_u_f32")] internal static partial int TrapezoidXyUF32(in float x, in float uX, in float y, in float uY, nuint n, out UncertainF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_peak_area_with_baseline_f32")] internal static partial int PeakAreaWithBaselineF32(in float x, in float y, in float uY, nuint n, nuint iStart, nuint iEnd, nuint nBase, out UncertainF32 r, ref NativeDetail d);

    [LibraryImport(L, EntryPoint = "rm_quad_options_default_f32")] internal static partial int OptionsDefaultF32(out OptionsF32 o);
    [LibraryImport(L, EntryPoint = "rm_quad_gauss_legendre_f32")] internal static partial int GaussLegendreF32(nint f, nint c, float a, float b, uint n, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_gauss_kronrod_f32")] internal static partial int GaussKronrodF32(nint f, nint c, float a, float b, uint pair, out RuleF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qag_f32")] internal static partial int QagF32(nint f, nint c, float a, float b, uint pair, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qags_f32")] internal static partial int QagsF32(nint f, nint c, float a, float b, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cauchy_pv_f32")] internal static partial int CauchyPvF32(nint f, nint c, float a, float b, float x, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_cauchy_pv_infinite_f32")] internal static partial int CauchyPvInfiniteF32(nint f, nint c, float x, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qagi_f32")] internal static partial int QagiF32(nint f, nint c, float a, float b, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_qagp_f32")] internal static partial int QagpF32(nint f, nint c, float a, float b, in float p, nuint np, uint limit, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_tanh_sinh_f32")] internal static partial int TanhSinhF32(nint f, nint c, float a, float b, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_exp_sinh_f32")] internal static partial int ExpSinhF32(nint f, nint c, float a, float b, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_sinh_sinh_f32")] internal static partial int SinhSinhF32(nint f, nint c, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_romberg_f32")] internal static partial int RombergF32(nint f, nint c, float a, float b, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_adaptive_simpson_f32")] internal static partial int AdaptiveSimpsonF32(nint f, nint c, float a, float b, in OptionsF32 o, out IntegralF32 r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_f32")] internal static partial int TrapezoidF32(in float y, nuint n, float dx, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_trapezoid_x_f32")] internal static partial int TrapezoidXF32(in float x, in float y, nuint n, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_simpson_f32")] internal static partial int SimpsonF32(in float y, nuint n, float dx, out float r, ref NativeDetail d);
    [LibraryImport(L, EntryPoint = "rm_quad_epsilon_limit_f32")] internal static partial int EpsilonLimitF32(in float t, nuint n, out ExtrapolationF32 r, ref NativeDetail d);

    [LibraryImport(L, EntryPoint = "rm_quad_gauss_legendre_order_count")] internal static partial uint GaussLegendreOrderCount();
    [LibraryImport(L, EntryPoint = "rm_quad_gauss_legendre_order")] internal static partial uint GaussLegendreOrder(uint index);
    [LibraryImport(L, EntryPoint = "rm_quad_pair_points")] internal static partial uint PairPoints(uint pair);
    [LibraryImport(L, EntryPoint = "rm_quad_version")] internal static partial nint Version();
}

/// <summary>Holds a several-variable double callback for the length of one C call.</summary>
internal sealed unsafe class CallbackN : IDisposable
{
    private readonly IntegrandN _f;
    private GCHandle _handle;
    private ExceptionDispatchInfo? _error;

    internal CallbackN(IntegrandN f)
    {
        _f = f;
        _handle = GCHandle.Alloc(this);
    }

    internal nint Function => (nint)(delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&Trampoline;
    internal nint Context => GCHandle.ToIntPtr(_handle);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static double Trampoline(double* x, nuint n, nint ctx)
    {
        var self = (CallbackN)GCHandle.FromIntPtr(ctx).Target!;
        if (self._error is not null) return double.NaN;
        try { return self._f(new ReadOnlySpan<double>(x, (int)n)); }
        catch (Exception e) { self._error = ExceptionDispatchInfo.Capture(e); return double.NaN; }
    }

    internal void Finish(int code, ref NativeDetail detail)
    {
        _error?.Throw();
        if (code != 0) throw new QuadException(code, ref detail);
    }

    public void Dispose() => _handle.Free();
}

/// <summary>Holds a several-variable float callback for the length of one C call.</summary>
internal sealed unsafe class CallbackNF32 : IDisposable
{
    private readonly IntegrandNF32 _f;
    private GCHandle _handle;
    private ExceptionDispatchInfo? _error;

    internal CallbackNF32(IntegrandNF32 f)
    {
        _f = f;
        _handle = GCHandle.Alloc(this);
    }

    internal nint Function => (nint)(delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&Trampoline;
    internal nint Context => GCHandle.ToIntPtr(_handle);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static float Trampoline(float* x, nuint n, nint ctx)
    {
        var self = (CallbackNF32)GCHandle.FromIntPtr(ctx).Target!;
        if (self._error is not null) return float.NaN;
        try { return self._f(new ReadOnlySpan<float>(x, (int)n)); }
        catch (Exception e) { self._error = ExceptionDispatchInfo.Capture(e); return float.NaN; }
    }

    internal void Finish(int code, ref NativeDetail detail)
    {
        _error?.Throw();
        if (code != 0) throw new QuadException(code, ref detail);
    }

    public void Dispose() => _handle.Free();
}

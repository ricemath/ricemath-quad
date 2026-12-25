using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using RiceMath.Quad;

namespace RiceMath.Quad.Tests;

/// <summary>Test runner: arguments are catalog_results.tsv, the repository root and the header path is derived from it.</summary>
public static class Program
{
    private static int failures;

    private static void Check(bool ok, string what)
    {
        if (ok) return;
        failures++;
        Console.Error.WriteLine("FAIL: " + what);
    }

    private static void Run(string name, Action test)
    {
        try { test(); Console.WriteLine("ok   " + name); }
        catch (Exception e) { failures++; Console.Error.WriteLine($"FAIL: {name}: {e}"); }
    }

    public static int Main(string[] args)
    {
        if (args.Length != 2) { Console.Error.WriteLine("usage: tests catalog_results.tsv repository-root"); return 2; }
        string tsv = args[0], root = Path.GetFullPath(args[1]);
#if PACKAGE
        // Package mode: no library variable. The library comes from the package.
        if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_QUAD_LIB"))) { Console.Error.WriteLine("RICEMATH_QUAD_LIB must not be set"); return 2; }
#else
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_QUAD_LIB")))
            Environment.SetEnvironmentVariable("RICEMATH_QUAD_LIB", Path.Combine(root, "target/release/libricemath_quad_capi.so"));
#endif
        Run("coverage of the header", () => Coverage(root));
        Run("replay of the fixtures", () => Replay(tsv));
        Run("oscillating and multidimensional", OscillatingAndMulti);
        Run("sampled data replay", () => Sampled(root));
        Run("principal value", () => PrincipalValue(root));
        Run("errors", Errors);
        Run("callback exception", CallbackException);
        Run("four threads", Threads);
#if !PACKAGE
        Run("loader message", LoaderMessage);
#endif
        Run("user page", () => Page(root));
        Console.WriteLine(failures == 0 ? "C# tests OK" : $"C# tests FAILED: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static void Near(double actual, double expected, double tol, string what) =>
        Check(Math.Abs(actual - expected) <= tol, $"{what}: {actual} != {expected}");

    private static double[] L(string t) => t.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();
    private static double P(string t) => double.Parse(t, CultureInfo.InvariantCulture);

    private static void Close(double got, double want, double scale, string what) =>
        Check(Math.Abs(got - want) <= 1e-13 * scale, $"{what}: {got} != {want}");

    private static void CloseAll(double[] got, double[] want, double scale, string what)
    {
        Check(got.Length == want.Length, $"{what}: length");
        for (int i = 0; i < got.Length; i++) Close(got[i], want[i], scale, $"{what}[{i}]");
    }

    // Replays tests/data/sampled_cases.tsv (read in place) and tests one invalid input.
    private static void Sampled(string root)
    {
        int cases = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data/sampled_cases.tsv")))
        {
            if (line.StartsWith('#')) continue;
            var r = line.Split('\t');
            if (r[0] == "case")
            {
                double[] x = L(r[2]), y = L(r[3]), uy = L(r[4]), ux = L(r[5]), wt = L(r[7]), ws = L(r[9]);
                double scale = P(r[12]), n = 0;
                string name = r[1];
                CloseAll(Quad.WeightsTrapezoidX(x), wt, wt.Max(Math.Abs), name);
                CloseAll(Quad.WeightsSimpsonX(x), ws, ws.Max(Math.Abs), name);
                Close(Quad.SimpsonX(x, y), P(r[10]), scale, name);
                CloseAll(Quad.CumulativeTrapezoidX(x, y), L(r[8]), scale, name);
                CloseAll(Quad.CumulativeSimpsonX(x, y), L(r[11]), scale, name);
                Close(Quad.TrapezoidXU(x, y, uy).Uncertainty, P(r[13]), P(r[13]), name);
                var s = Quad.SimpsonXU(x, y, uy);
                Close(s.Value, P(r[10]), scale, name);
                Close(s.Uncertainty, P(r[14]), P(r[14]), name);
                Close(Quad.TrapezoidXyU(x, ux, y, uy).Uncertainty, P(r[17]), P(r[17]), name);
                Close(Quad.IntegralUWithCommon(wt, y, uy, 0.05).Uncertainty, P(r[16]), P(r[16]), name);
                if (r[6] != "-") Close(Quad.IntegralUCov(wt, y, L(r[6])).Uncertainty, P(r[15]), Math.Max(P(r[15]), 1e-3), name);
                cases += 1 + (int)n;
            }
            else if (r[0] == "peak")
            {
                var p = Quad.PeakAreaWithBaseline(L(r[2]), L(r[3]), L(r[4]), int.Parse(r[5]), int.Parse(r[6]), int.Parse(r[7]));
                Close(p.Value, P(r[8]), P(r[9]), r[1]);
                Close(p.Uncertainty, P(r[10]), P(r[10]), r[1]);
            }
        }
        Check(cases == 40, $"sampled cases: {cases}");
        var f = Quad.TrapezoidXU(new float[] { 0f, 1f, 3f }, new float[] { 1f, 2f, 4f }, new float[] { 0.1f, 0.1f, 0.1f });
        Check(Math.Abs(f.Value - 7.5f) < 1e-6, "float value");
        bool thrown = false;
        try { Quad.SimpsonX(new double[] { 0, 1, 1 }, new double[] { 1, 1, 1 }); }
        catch (QuadException) { thrown = true; }
        Check(thrown, "equal coordinates must raise QuadException");
    }

    private static void PrincipalValue(string root)
    {
        // Given the mpmath rows, when each call runs, then it is within 4 times the tolerance of the Rust test.
        int valid = 0, invalid = 0;
        var ci = System.Globalization.CultureInfo.InvariantCulture;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/fixtures/principal_value.tsv")).Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] p = line.Split('\t');
            int n = int.Parse(p[2], ci);
            double[] v = p.Skip(3).Take(5).Select(t => t == "nan" ? double.NaN : t == "inf" ? double.PositiveInfinity : double.Parse(t, ci)).ToArray();
            Integrand f = p[1] switch { "const" => x => 1.0, "pow" => x => Math.Pow(x, n), "exp" => Math.Exp, _ => x => 1.0 / (1.0 + x * x) };
            var o = new Options(v[4], double.Parse(p[8], ci), 200000);
            Func<Integral> run = p[0] == "cpv" ? () => Quad.CauchyPv(f, v[0], v[1], v[2], 200, o) : () => Quad.CauchyPvInfinite(f, v[2], 200, o);
            if (p[9] == "invalid")
            {
                bool bad = false;
                try { run(); } catch (QuadException) { bad = true; }
                Check(bad, "invalid row: " + line);
                invalid++;
                continue;
            }
            Integral r = run();
            double want = v[3], err = Math.Abs(r.Value - want);
            Check(err <= 4.0 * Math.Max(o.Epsabs, o.Epsrel * Math.Abs(want)) + 1e-12 * Math.Max(1.0, Math.Abs(want)), $"{line}: {r.Value}");
            valid++;
        }
        Check(valid >= 30 && invalid == 5, $"rows {valid} {invalid}");
        Near(Quad.CauchyPv(x => 1.0, 0.0, 1.0, 0.25, 200, Quad.OptionsDefault()).Value, 1.0986122886681098, 1e-9, "pv example");
        Near(Quad.CauchyPv(x => 1.0f, 0.0f, 1.0f, 0.25f, 200, Quad.OptionsDefaultF32()).Value, Math.Log(3.0), 1e-4, "pv f32");
        Near(Quad.CauchyPvInfinite(x => 1.0f / (1.0f + x * x), 0.0f, 200, Quad.OptionsDefaultF32()).Value, 0.0, 1e-4, "pv infinite f32");
        // Given a callback that throws, then the exception comes back and does not cross the C call.
        bool boom = false;
        try { Quad.CauchyPv(x => throw new InvalidOperationException("boom"), 0.0, 1.0, 0.5, 200, Quad.OptionsDefault()); } catch (InvalidOperationException) { boom = true; }
        Check(boom, "callback exception");
    }

    private static void OscillatingAndMulti()
    {
        var o = new Options(1e-11, 1e-11, 200000);
        Near(Quad.OouraSin(x => 1.0 / x, 1.0, o).Value, Math.PI / 2, 1e-9, "ooura sin");
        Near(Quad.OouraCos(x => 1.0 / (1.0 + x * x), 1.0, o).Value, Math.PI / 2 / Math.E, 1e-9, "ooura cos");
        Near(Quad.FilonCos(x => 1.0, 0.0, 1.0, 10.0, o).Value, Math.Sin(10.0) / 10.0, 1e-9, "filon cos");
        Near(Quad.FilonSin(x => 1.0f, 0.0f, 1.0f, 2.0f, Quad.OptionsDefaultF32()).Value, (1.0 - Math.Cos(2.0)) / 2.0, 1e-5, "filon sin f32");
        bool bad = false;
        try { Quad.OouraSin(x => x, 0.0, o); } catch (QuadException) { bad = true; }
        Check(bad, "ooura omega 0 must fail");
        var cube = Quad.Cubature(x => Math.Exp(x[0] + x[1] + x[2]), new double[] { 0, 0, 0 }, new double[] { 1, 1, 1 }, 100,
            new Options(0.0, 1e-8, 1000000));
        Near(cube.Value, Math.Pow(Math.E - 1.0, 3), 1e-6, "cubature");
        Near(Quad.TriangleSym2(x => 1.0, new double[] { 0, 0, 1, 0, 0, 1 }), 0.5, 1e-14, "triangle");
        Near(Quad.TetrahedronGauss(x => 1.0f, new float[] { 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1 }, 4), 1.0 / 6, 1e-6, "tetrahedron f32");
        bad = false;
        try { Quad.Cubature(x => 1.0, new double[] { 0.0 }, new double[] { 1.0 }, 100, o); } catch (QuadException) { bad = true; }
        Check(bad, "one dimension must fail");
        bool thrown = false;
        try { Quad.Cubature(x => throw new InvalidOperationException("callback"), new double[] { 0, 0 }, new double[] { 1, 1 }, 50, o); }
        catch (InvalidOperationException) { thrown = true; }
        Check(thrown, "callback exception must reach the caller");
    }

    // ---- coverage -------------------------------------------------------------------------

    private static readonly Dictionary<string, string> Excused = new()
    {
        ["rm_quad_code_name"] = "return codes are not exposed as numbers",
        ["rm_quad_error_kind"] = "return codes are not exposed as numbers",
        ["rm_quad_error_kind_name"] = "return codes are not exposed as numbers",
        ["rm_quad_status_name"] = "IntegralStatus is an enum",
    };

    private static string Pascal(string c) =>
        string.Concat(c.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_quad.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var names = Regex.Matches(header, @"^\s*(?:int32_t|uint32_t|const char \*)\s*(rm_quad_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check(names.Count == 88, $"header functions: {names.Count}");
        var methods = typeof(Quad).GetMethods(BindingFlags.Public | BindingFlags.Static).ToList();
        foreach (string n in names)
        {
            bool f32 = n.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = Pascal(n["rm_quad_".Length..].Replace("_f32", ""));
            bool has = f32
                ? methods.Any(m => m.Name == baseName + "F32" || (m.Name == baseName && m.GetParameters().Any(p =>
                    p.ParameterType == typeof(float) || p.ParameterType == typeof(IntegrandF32) || p.ParameterType == typeof(OptionsF32)
                    || p.ParameterType == typeof(ReadOnlySpan<float>))))
                : methods.Any(m => m.Name == baseName);
            if (Excused.ContainsKey(n)) Check(readme.Contains(n, StringComparison.Ordinal) && readme.Contains(Excused[n], StringComparison.Ordinal), $"{n} has no reason in README");
            else Check(has, $"{n} has no C# method and no entry in the exception list");
        }
    }

    // ---- replay ---------------------------------------------------------------------------

    private static double D(string bits) => BitConverter.UInt64BitsToDouble(ulong.Parse(bits, NumberStyles.HexNumber, CultureInfo.InvariantCulture));
    private static float F(string bits) => BitConverter.UInt32BitsToSingle(uint.Parse(bits, NumberStyles.HexNumber, CultureInfo.InvariantCulture));
    private static double[] Ds(string t) => t == "-" ? [] : t.Split(',').Select(D).ToArray();
    private static float[] Fs(string t) => t == "-" ? [] : t.Split(',').Select(F).ToArray();

    private static List<string> Fields(object v)
    {
        var list = new List<string>();
        switch (v)
        {
            case double d: list.Add(BitConverter.DoubleToUInt64Bits(d).ToString("x16", CultureInfo.InvariantCulture)); break;
            case float f: list.Add(BitConverter.SingleToUInt32Bits(f).ToString("x8", CultureInfo.InvariantCulture)); break;
            case Enum e: list.Add(Convert.ToInt32(e, CultureInfo.InvariantCulture).ToString(CultureInfo.InvariantCulture)); break;
            case uint u: list.Add(u.ToString(CultureInfo.InvariantCulture)); break;
            default:
                foreach (var p in v.GetType().GetProperties(BindingFlags.Public | BindingFlags.Instance).Where(p => p.Name != "EqualityContract"))
                    list.AddRange(Fields(p.GetValue(v)!));
                break;
        }
        return list;
    }

    private static unsafe void Replay(string tsv)
    {
#if PACKAGE
        string rid = (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux") + "-" + RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();
        string file = OperatingSystem.IsWindows() ? "ricemath_quad_capi.dll" : OperatingSystem.IsMacOS() ? "libricemath_quad_capi.dylib" : "libricemath_quad_capi.so";
        string lib = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", file);
        Check(File.Exists(lib), "the package holds " + lib);
#else
        string lib = Environment.GetEnvironmentVariable("RICEMATH_QUAD_LIB") ?? throw new InvalidOperationException("RICEMATH_QUAD_LIB is not set");
#endif
        IntPtr h = NativeLibrary.Load(lib);
        var f64 = (delegate* unmanaged[Cdecl]<double, nint, double>)NativeLibrary.GetExport(h, "rm_quad_catalog_f");
        var f32 = (delegate* unmanaged[Cdecl]<float, nint, float>)NativeLibrary.GetExport(h, "rm_quad_catalog_f_f32");
        nint ctx = Marshal.AllocHGlobal(4);
        Integrand cb = x => f64(x, ctx);
        IntegrandF32 cb32 = x => f32(x, ctx);
        var problems = new Dictionary<string, string[]>();
        var routines = new HashSet<string>();
        int count = 0, expected = -1;
        try
        {
            foreach (string line in File.ReadAllLines(tsv))
            {
                if (expected >= 0) throw new InvalidOperationException("data after END");
                string[] row = line.Split('\t');
                if (row[0] == "P") { problems[row[1]] = row; continue; }
                if (row[0] == "END") { expected = int.Parse(row[1], CultureInfo.InvariantCulture); continue; }
                bool single = row[1] == "f32";
                string name;
                int codeIndex;
                Func<object> call;
                if (row[0] == "C")
                {
                    var p = problems[row[2]];
                    Marshal.WriteInt32(ctx, int.Parse(row[2], CultureInfo.InvariantCulture));
                    name = row[3];
                    double a = name == "sinh_sinh" ? 0 : D(p[4]), b = name == "sinh_sinh" ? 0 : D(p[5]);
                    float fa = (float)a, fb = (float)b;
                    uint budget = uint.Parse(row[6], CultureInfo.InvariantCulture);
                    var o = single ? default : new Options(D(row[4]), D(row[5]), budget);
                    var o32 = single ? new OptionsF32(F(row[4]), F(row[5]), budget) : default;
                    codeIndex = 7;
                    call = Combo(name, single, cb, cb32, a, b, fa, fb, o, o32);
                }
                else if (row[0] == "S")
                {
                    name = row[2]; codeIndex = 6;
                    call = Series(name, single, row);
                }
                else if (row[0] == "Q")
                {
                    name = "epsilon_limit"; codeIndex = 3;
                    call = single ? () => Quad.EpsilonLimit(Fs(row[2])) : () => Quad.EpsilonLimit(Ds(row[2]));
                }
                else throw new InvalidOperationException("unknown row " + row[0]);
                routines.Add(name + single);
                int code = 0;
                List<string> actual = [];
                try { actual = Fields(call()); }
                catch (QuadException e) { code = (int)e.Kind; }
                Check(code == int.Parse(row[codeIndex], CultureInfo.InvariantCulture), $"code: {line} got {code}");
                var want = row.Skip(codeIndex + 1).ToList();
                if (code == 0) Check(actual.SequenceEqual(want), $"{line} got {string.Join(',', actual)}");
                count++;
            }
        }
        finally { Marshal.FreeHGlobal(ctx); }
        Check(problems.Count == 82 && count == 986 && count == expected && routines.Count == 24, $"incomplete replay {count} routines {routines.Count}");
    }

    private static Func<object> Combo(string name, bool single, Integrand cb, IntegrandF32 cb32, double a, double b, float fa, float fb, Options o, OptionsF32 o32) =>
        (name, single) switch
        {
            ("qag", false) => () => Quad.Qag(cb, a, b, Pair.Gk21, 50, o),
            ("qag", true) => () => Quad.Qag(cb32, fa, fb, Pair.Gk21, 50, o32),
            ("qags", false) => () => Quad.Qags(cb, a, b, 50, o),
            ("qags", true) => () => Quad.Qags(cb32, fa, fb, 50, o32),
            ("qagi", false) => () => Quad.Qagi(cb, a, b, 50, o),
            ("qagi", true) => () => Quad.Qagi(cb32, fa, fb, 50, o32),
            ("tanh_sinh", false) => () => Quad.TanhSinh(cb, a, b, o),
            ("tanh_sinh", true) => () => Quad.TanhSinh(cb32, fa, fb, o32),
            ("exp_sinh", false) => () => Quad.ExpSinh(cb, a, b, o),
            ("exp_sinh", true) => () => Quad.ExpSinh(cb32, fa, fb, o32),
            ("sinh_sinh", false) => () => Quad.SinhSinh(cb, o),
            ("sinh_sinh", true) => () => Quad.SinhSinh(cb32, o32),
            ("romberg", false) => () => Quad.Romberg(cb, a, b, o),
            ("romberg", true) => () => Quad.Romberg(cb32, fa, fb, o32),
            ("adaptive_simpson", false) => () => Quad.AdaptiveSimpson(cb, a, b, o),
            ("adaptive_simpson", true) => () => Quad.AdaptiveSimpson(cb32, fa, fb, o32),
            _ => throw new InvalidOperationException("unknown routine " + name),
        };

    private static Func<object> Series(string name, bool single, string[] row)
    {
        if (single)
        {
            float dx = row[3] == "-" ? 0f : F(row[3]);
            return name switch
            {
                "trapezoid" => () => Quad.Trapezoid(Fs(row[5]), dx),
                "trapezoid_x" => () => Quad.TrapezoidX(Fs(row[4]), Fs(row[5])),
                "simpson" => () => Quad.Simpson(Fs(row[5]), dx),
                _ => throw new InvalidOperationException("unknown routine " + name),
            };
        }
        double dd = row[3] == "-" ? 0.0 : D(row[3]);
        return name switch
        {
            "trapezoid" => () => Quad.Trapezoid(Ds(row[5]), dd),
            "trapezoid_x" => () => Quad.TrapezoidX(Ds(row[4]), Ds(row[5])),
            "simpson" => () => Quad.Simpson(Ds(row[5]), dd),
            _ => throw new InvalidOperationException("unknown routine " + name),
        };
    }

    // ---- behaviour --------------------------------------------------------------------------

    private static void Errors()
    {
        var e = Assert<QuadException>(() => Quad.GaussLegendre(x => x, 0.0, 1.0, 0));
        Check(e.Kind == ErrorKind.InvalidInput, $"kind {e.Kind}");
        Check(e.Message.Contains(nameof(ErrorKind.InvalidInput), StringComparison.Ordinal), "message names the kind");
        var nonFinite = Assert<QuadException>(() => Quad.GaussLegendre(x => double.NaN, 0.0, 1.0, 5));
        Check(nonFinite.Kind == ErrorKind.NonFiniteValue, $"non-finite kind {nonFinite.Kind}");
        var badPair = Assert<QuadException>(() => Quad.GaussKronrod(x => x, 0.0, 1.0, (Pair)99));
        Check(badPair.Kind == ErrorKind.InvalidInput && badPair.Position >= 0, "bad pair names an argument");
        var empty = Assert<QuadException>(() => Quad.EpsilonLimit(ReadOnlySpan<double>.Empty));
        Check(empty.Kind == ErrorKind.InvalidInput, $"empty terms {empty.Kind}");
        Check(Quad.Trapezoid(new double[] { 1, 1, 1 }, 1.0) == 2.0, "trapezoid of ones");
        Check(Quad.Version().Length > 0, "version");
        Check(Quad.PairPoints(Pair.Gk21) == 21, "pair points");
        Check(Quad.OptionsDefault().MaxEvaluations > 0 && Quad.OptionsDefaultF32().MaxEvaluations > 0, "default options");
    }

    private static T Assert<T>(Action a) where T : Exception
    {
        try { a(); }
        catch (T e) { return e; }
        throw new InvalidOperationException("no " + typeof(T).Name);
    }

    private sealed class Boom : Exception { }

    private static void CallbackException()
    {
        int calls = 0;
        Assert<Boom>(() => Quad.Qags(x => { calls++; throw new Boom(); }, 0.0, 1.0, 50, Quad.OptionsDefault()));
        Check(calls == 1, $"the solve stopped after the first exception, calls {calls}");
        Assert<Boom>(() => Quad.GaussLegendre(x => throw new Boom(), 0.0f, 1.0f, 5));
    }

    private static void Threads()
    {
        var o = Quad.OptionsDefault();
        Integral one = Quad.Qags(Math.Sin, 0.0, 1.0, 200, o);
        var results = new Integral[4][];
        var errors = new Exception?[4];
        var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            try
            {
                results[i] = new Integral[100];
                for (int k = 0; k < 100; k++) results[i][k] = Quad.Qags(Math.Sin, 0.0, 1.0, 200, o);
            }
            catch (Exception e) { errors[i] = e; }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        for (int i = 0; i < 4; i++)
        {
            Check(errors[i] is null, $"thread {i}: {errors[i]}");
            Check(results[i] is not null && results[i].All(r => r == one), $"thread {i} differs");
        }
    }

#if !PACKAGE
    private static void LoaderMessage()
    {
        var e = Assert<DllNotFoundException>(() => Loader.Resolve("ricemath_quad_capi", typeof(Quad).Assembly, null, "/nonexistent/lib.so"));
        Check(e.Message.Contains("RICEMATH_QUAD_LIB", StringComparison.Ordinal) && e.Message.Contains("ricemath_quad_capi", StringComparison.Ordinal), e.Message);
    }
#endif

    // ---- page -------------------------------------------------------------------------------

    private static void Page(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal), "user-page mark");
        Check(page.Contains("https://github.com/ricemath/ricemath-quad/tree/main/csharp", StringComparison.Ordinal), "link");
        foreach (string need in new[] { "Languages:", "Output", "QuadException", "F#", "Visual Basic" })
            Check(page.Contains(need, StringComparison.Ordinal), "page lacks " + need);
        foreach (var m in typeof(Quad).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).Distinct())
            if (m != "Equals" && m != "ReferenceEquals") Check(page.Contains("`" + m + "`", StringComparison.Ordinal), "page lacks method " + m);
    }
}

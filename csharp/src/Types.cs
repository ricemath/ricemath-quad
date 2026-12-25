using System.Runtime.InteropServices;

namespace RiceMath.Quad;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>A callback returned a value that is not finite.</summary>
    NonFiniteValue = 2,
    /// <summary>An input is not valid.</summary>
    InvalidInput = 3,
    /// <summary>An input is null.</summary>
    NullPointer = 5,
    /// <summary>The library caught a panic.</summary>
    Panic = 6,
    /// <summary>The library reports an error of unknown kind.</summary>
    Unknown = 7,
}

/// <summary>How an adaptive solve ended.</summary>
public enum IntegralStatus
{
    /// <summary>The solve met the tolerance.</summary>
    Converged = 0,
    /// <summary>The limit of subdivisions was reached.</summary>
    SubdivisionLimit = 1,
    /// <summary>Roundoff error stopped the solve.</summary>
    Roundoff = 2,
    /// <summary>The integrand is bad near a point.</summary>
    BadIntegrand = 3,
    /// <summary>The extrapolation did not converge.</summary>
    NoConvergence = 4,
    /// <summary>The integral is divergent or slowly convergent.</summary>
    Divergent = 5,
    /// <summary>The limit of evaluations was reached.</summary>
    EvaluationLimit = 6,
    /// <summary>The status is unknown.</summary>
    Unknown = 7,
}

/// <summary>The Gauss-Kronrod pair of a rule.</summary>
public enum Pair : uint
{
    /// <summary>7 and 15 points.</summary>
    Gk15 = 1,
    /// <summary>10 and 21 points.</summary>
    Gk21 = 2,
    /// <summary>15 and 31 points.</summary>
    Gk31 = 3,
    /// <summary>20 and 41 points.</summary>
    Gk41 = 4,
    /// <summary>25 and 51 points.</summary>
    Gk51 = 5,
    /// <summary>30 and 61 points.</summary>
    Gk61 = 6,
}

/// <summary>A function of one variable, for the double form.</summary>
/// <param name="x">The point.</param>
/// <returns>The value at the point.</returns>
public delegate double Integrand(double x);

/// <summary>A function of one variable, for the float form.</summary>
/// <param name="x">The point.</param>
/// <returns>The value at the point.</returns>
public delegate float IntegrandF32(float x);

/// <summary>Tolerances and budget of an adaptive solve.</summary>
/// <param name="Epsabs">Absolute tolerance.</param>
/// <param name="Epsrel">Relative tolerance.</param>
/// <param name="MaxEvaluations">Most evaluations of the function.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Options(double Epsabs, double Epsrel, uint MaxEvaluations);

/// <summary>Result of an adaptive solve.</summary>
/// <param name="Value">The integral.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
/// <param name="Evaluations">Evaluations of the function.</param>
/// <param name="Steps">Subdivisions made.</param>
/// <param name="Status">How the solve ended.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Integral(double Value, double Abserr, uint Evaluations, uint Steps, IntegralStatus Status);

/// <summary>Result of one Gauss-Kronrod rule.</summary>
/// <param name="Result">The integral.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
/// <param name="Resabs">Integral of the absolute value.</param>
/// <param name="Resasc">Integral of the absolute difference from the mean.</param>
/// <param name="Evaluations">Evaluations of the function.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Rule(double Result, double Abserr, double Resabs, double Resasc, uint Evaluations);

/// <summary>Result of an epsilon extrapolation.</summary>
/// <param name="Value">The limit.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Extrapolation(double Value, double Abserr);

/// <summary>Tolerances and budget of an adaptive solve, float form.</summary>
/// <param name="Epsabs">Absolute tolerance.</param>
/// <param name="Epsrel">Relative tolerance.</param>
/// <param name="MaxEvaluations">Most evaluations of the function.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct OptionsF32(float Epsabs, float Epsrel, uint MaxEvaluations);

/// <summary>Result of an adaptive solve, float form.</summary>
/// <param name="Value">The integral.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
/// <param name="Evaluations">Evaluations of the function.</param>
/// <param name="Steps">Subdivisions made.</param>
/// <param name="Status">How the solve ended.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct IntegralF32(float Value, float Abserr, uint Evaluations, uint Steps, IntegralStatus Status);

/// <summary>Result of one Gauss-Kronrod rule, float form.</summary>
/// <param name="Result">The integral.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
/// <param name="Resabs">Integral of the absolute value.</param>
/// <param name="Resasc">Integral of the absolute difference from the mean.</param>
/// <param name="Evaluations">Evaluations of the function.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct RuleF32(float Result, float Abserr, float Resabs, float Resasc, uint Evaluations);

/// <summary>Result of an epsilon extrapolation, float form.</summary>
/// <param name="Value">The limit.</param>
/// <param name="Abserr">Estimate of the absolute error.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ExtrapolationF32(float Value, float Abserr);

/// <summary>A function of several variables, for the double form.</summary>
/// <param name="x">The point, one value per dimension.</param>
/// <returns>The value at the point.</returns>
public delegate double IntegrandN(ReadOnlySpan<double> x);

/// <summary>A function of several variables, for the float form.</summary>
/// <param name="x">The point, one value per dimension.</param>
/// <returns>The value at the point.</returns>
public delegate float IntegrandNF32(ReadOnlySpan<float> x);

/// <summary>A value and its standard uncertainty.</summary>
/// <param name="Value">The value.</param> <param name="Uncertainty">The standard uncertainty.</param>
public readonly record struct Uncertain(double Value, double Uncertainty);

/// <summary>A float value and its standard uncertainty.</summary>
/// <param name="Value">The value.</param> <param name="Uncertainty">The standard uncertainty.</param>
public readonly record struct UncertainF32(float Value, float Uncertainty);

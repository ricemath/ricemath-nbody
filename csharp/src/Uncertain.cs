using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

/// <summary>One measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An input with no uncertainty.</summary>
    public static Measured Exact(double value) => new(value, 0.0);
}

/// <summary>
/// The result of an uncertain call: value, standard deviation, gradient and warnings.
/// Reading <see cref="Value"/>, <see cref="StdDev"/> or <see cref="Gradient"/> of an output that is
/// unavailable throws <see cref="NbodyException"/> with the reason; test <see cref="IsAvailable"/> first.
/// </summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailable)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = unavailable;
    }

    /// <summary>The warnings, each naming the input. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The reason that the output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>True when the output has a value and a standard deviation.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>The value; the same bits as the plain call.</summary>
    public double Value => Available(value);

    /// <summary>The standard deviation of the value.</summary>
    public double StdDev => Available(stdDev);

    /// <summary>The partial derivatives of the value, in the order of the inputs.</summary>
    public IReadOnlyList<double> Gradient => Available(gradient);

    /// <inheritdoc/>
    public override string ToString()
    {
        string text = Reason is null
            ? FormattableString.Invariant($"{value:R} +/- {stdDev:R}")
            : "unavailable: " + Reason;
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private T Available<T>(T item) => Reason is null
        ? item
        : throw new NbodyException(ErrorKind.Unavailable, string.Empty, Reason, null, null, null, null, null);
}

internal static partial class Native
{
    internal delegate int PropagateFn(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_note_text")]
    internal static partial nint NoteText(int note);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hill_radius_propagate")]
    internal static partial int HillRadiusPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight_propagate")]
    internal static partial int ChangeoverWeightPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight_derivative_propagate")]
    internal static partial int ChangeoverWeightDerivativePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_mutual_hill_radius_propagate")]
    internal static partial int MutualHillRadiusPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);
}

public static partial class NBody
{
    private static readonly string[] HillNames = ["a", "e", "mu_body", "mu_central"];
    private static readonly string[] ChangeoverNames = ["r", "r_crit"];
    private static readonly string[] MutualNames = ["a1", "a2", "mu1", "mu2", "mu_central"];

    /// <summary>The uncertain form of <c>HillRadius</c>.</summary>
    public static MeasuredResult HillRadius(Measured a, Measured e, Measured muBody, Measured muCentral) =>
        Run(Native.HillRadiusPropagate, HillNames, [a, e, muBody, muCentral]);

    /// <summary>The uncertain form of <c>ChangeoverWeight</c>.</summary>
    public static MeasuredResult ChangeoverWeight(Measured r, Measured rCrit) =>
        Run(Native.ChangeoverWeightPropagate, ChangeoverNames, [r, rCrit]);

    /// <summary>The uncertain form of <c>ChangeoverWeightDerivative</c>.</summary>
    public static MeasuredResult ChangeoverWeightDerivative(Measured r, Measured rCrit) =>
        Run(Native.ChangeoverWeightDerivativePropagate, ChangeoverNames, [r, rCrit]);

    /// <summary>The uncertain form of <c>MutualHillRadius</c>.</summary>
    public static MeasuredResult MutualHillRadius(Measured a1, Measured a2, Measured mu1, Measured mu2, Measured muCentral) =>
        Run(Native.MutualHillRadiusPropagate, MutualNames, [a1, a2, mu1, mu2, muCentral]);

    /// <summary>The lower-level form of <c>HillRadius</c>: spans of values and standard deviations, and a correlation matrix (n x n, row-major; empty for independent inputs).</summary>
    public static MeasuredResult HillRadiusPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate(Native.HillRadiusPropagate, HillNames, value, stdDev, corr);

    /// <summary>The lower-level form of <c>ChangeoverWeight</c>; see <see cref="HillRadiusPropagate"/>.</summary>
    public static MeasuredResult ChangeoverWeightPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate(Native.ChangeoverWeightPropagate, ChangeoverNames, value, stdDev, corr);

    /// <summary>The lower-level form of <c>ChangeoverWeightDerivative</c>; see <see cref="HillRadiusPropagate"/>.</summary>
    public static MeasuredResult ChangeoverWeightDerivativePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate(Native.ChangeoverWeightDerivativePropagate, ChangeoverNames, value, stdDev, corr);

    /// <summary>The lower-level form of <c>MutualHillRadius</c>; see <see cref="HillRadiusPropagate"/>.</summary>
    public static MeasuredResult MutualHillRadiusPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate(Native.MutualHillRadiusPropagate, MutualNames, value, stdDev, corr);

    private static MeasuredResult Run(Native.PropagateFn fn, string[] names, Measured[] inputs)
    {
        var value = new double[inputs.Length];
        var stdDev = new double[inputs.Length];
        for (int i = 0; i < inputs.Length; i++)
        {
            value[i] = inputs[i].Value;
            stdDev[i] = inputs[i].StdDev;
        }

        return Propagate(fn, names, value, stdDev, default);
    }

    private static MeasuredResult Propagate(Native.PropagateFn fn, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = names.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException($"The function takes {n} inputs: value and stdDev need {n} numbers each.");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw new ArgumentException($"The correlation matrix needs {n * n} numbers ({n} x {n}, row-major).", nameof(corr));
        }

        double[] matrix = new double[n * n];
        if (corr.IsEmpty)
        {
            for (int i = 0; i < n; i++)
            {
                matrix[(i * n) + i] = 1.0;
            }
        }
        else
        {
            corr.CopyTo(matrix);
        }

        var grad = new double[n];
        double outValue = 0;
        double outStdDev = 0;
        int note = 0;
        var detail = default(NativeDetail);
        Check(fn(in value[0], in stdDev[0], in matrix[0], ref outValue, ref outStdDev, ref note, ref grad[0], ref detail), in detail);
        var warnings = new List<string>();
        string? unavailable = null;
        int kind = note & 255;
        if (kind == 1)
        {
            int index = (note >> 8) - 1;
            string name = index >= 0 && index < n ? names[index] : "an input";
            warnings.Add($"near_limit: {name} is within 2 standard deviations of a limit or a corner");
        }
        else if (kind == 2)
        {
            unavailable = Marshal.PtrToStringUTF8(Native.NoteText(note)) ?? "unavailable";
        }

        return new MeasuredResult(outValue, outStdDev, grad, warnings, unavailable);
    }
}

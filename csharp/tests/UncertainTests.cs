using System.Globalization;
using RiceMath.Nbody;

namespace RiceMath.Nbody.Tests;

// Tests of the uncertain overloads. The reference table is made by tools/oracle; no value is typed here
// except the plain inputs of the compile checks and the README example.
internal static class UncertainTests
{
    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static bool Close(double actual, double expected, double rel) =>
        Math.Abs(actual - expected) <= rel * Math.Max(Math.Abs(expected), 1e-300);

    private static double[] Numbers(string text) =>
        text.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    // Given plain calls with double and float arguments, when they compile and run, then no overload is ambiguous
    // and the result has the type of the arguments.
    internal static void PlainCallsStayPlain()
    {
        double d = NBody.HillRadius(1.0, 0.2, 0.0003, 1.3);
        float f = NBody.HillRadius(1.0f, 0.2f, 0.0003f, 1.3f);
        double w = NBody.ChangeoverWeight(0.5, 1.0);
        float wf = NBody.ChangeoverWeight(0.5f, 1.0f);
        double dw = NBody.ChangeoverWeightDerivative(0.5, 1.0);
        float dwf = NBody.ChangeoverWeightDerivative(0.5f, 1.0f);
        double m = NBody.MutualHillRadius(1.0, 1.1, 0.0003, 0.0002, 1.3);
        float mf = NBody.MutualHillRadius(1.0f, 1.1f, 0.0003f, 0.0002f, 1.3f);
        Require(d > 0 && f > 0 && w > 0 && wf > 0 && dw > 0 && dwf > 0 && m > 0 && mf > 0, "plain results");
        // The uncertain overload gives the same bits as the plain call.
        var u = NBody.HillRadius(new Measured(1.0, 0.01), Measured.Exact(0.2), Measured.Exact(0.0003), Measured.Exact(1.3));
        Require(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(d), "value bits differ from the plain call");
    }

    // Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it.
    internal static void ReplayReference(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] v = Numbers(f[2]);
            double[] s = Numbers(f[3]);
            var m = v.Zip(s, (a, b) => new Measured(a, b)).ToArray();
            MeasuredResult? r = f[0] switch
            {
                "hill_radius" => NBody.HillRadius(m[0], m[1], m[2], m[3]),
                "changeover_weight" => NBody.ChangeoverWeight(m[0], m[1]),
                "changeover_weight_derivative" => NBody.ChangeoverWeightDerivative(m[0], m[1]),
                "mutual_hill_radius" => NBody.MutualHillRadius(m[0], m[1], m[2], m[3], m[4]),
                _ => null, // henon_units_hm86: the plain C# API has no method for it.
            };
            if (r is null)
            {
                continue;
            }

            rows++;
            string id = f[0] + " " + f[1];
            Require(Close(r.Value, double.Parse(f[4], CultureInfo.InvariantCulture), 1e-12), id + ": value");
            Require(Close(r.StdDev, double.Parse(f[6], CultureInfo.InvariantCulture), 1e-10), id + ": std_dev");
            double[] g = Numbers(f[5]);
            Require(g.Length == r.Gradient.Count, id + ": gradient length");
            for (int i = 0; i < g.Length; i++)
            {
                Require(Close(r.Gradient[i], g[i], 1e-9), id + ": gradient " + i);
            }
        }

        Require(rows >= 9, "the reference table has rows for the C# functions");
    }

    // Given an input within 2 standard deviations of its limit, when called, then the full result and a warning
    // that names the input; given a bad std_dev, then an error that names std_dev.
    internal static void WarningsAndErrors()
    {
        var near = NBody.ChangeoverWeight(new Measured(0.5, 0.01), new Measured(1.0, 0.0));
        Require(near.IsAvailable && near.Warnings.Count == 0, "no warning inside the range");
        var warn = NBody.HillRadius(new Measured(1.0, 0.0), new Measured(0.99, 0.01), Measured.Exact(0.0003), Measured.Exact(1.3));
        Require(warn.IsAvailable && warn.Warnings.Count == 1, "one warning expected");
        Require(warn.Warnings[0].Contains("near_limit", StringComparison.Ordinal) && warn.Warnings[0].Contains(" e ", StringComparison.Ordinal), "the warning names the input e");
        Require(warn.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        var ex = Assert<NbodyException>(() => NBody.HillRadius(new Measured(1.0, -1.0), Measured.Exact(0.2), Measured.Exact(0.0003), Measured.Exact(1.3)));
        Require(ex.Kind == ErrorKind.BadStdDev && ex.Field == "std_dev", "bad std_dev: " + ex.Message);
        var nan = Assert<NbodyException>(() => NBody.ChangeoverWeight(new Measured(0.5, double.NaN), Measured.Exact(1.0)));
        Require(nan.Kind == ErrorKind.BadStdDev, "NaN std_dev");
        var range = Assert<NbodyException>(() => NBody.HillRadius(Measured.Exact(1.0), Measured.Exact(1.5), Measured.Exact(0.0003), Measured.Exact(1.3)));
        Require(range.Kind == ErrorKind.InvalidInput, "nominal value outside the range is an error");
        var exact = NBody.HillRadius(Measured.Exact(1.0), Measured.Exact(0.2), Measured.Exact(0.0003), Measured.Exact(1.3));
        Require(exact.StdDev == 0.0, "all inputs exact give std_dev 0");
        var wrongLength = Assert<ArgumentException>(() => NBody.HillRadiusPropagate(new double[3], new double[3], default));
        Require(wrongLength.Message.Contains('4', StringComparison.Ordinal), "propagate needs 4 inputs");
    }

    // Given a correlation matrix, when the lower-level method runs, then it differs from the independent result.
    internal static void CorrelationChangesStdDev()
    {
        double[] v = [0.5, 1.0];
        double[] s = [0.01, 0.02];
        var indep = NBody.ChangeoverWeightPropagate(v, s, default);
        var linked = NBody.ChangeoverWeightPropagate(v, s, [1.0, 0.9, 0.9, 1.0]);
        Require(Math.Abs(indep.StdDev - linked.StdDev) > 1e-6, "correlation has no effect");
        Require(BitConverter.DoubleToInt64Bits(indep.Value) == BitConverter.DoubleToInt64Bits(linked.Value), "value changed with correlation");
    }

    // Given the example of csharp/README.md, when it runs, then the output is the text of the page.
    internal static void ReadmeExample(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        double plain = NBody.HillRadius(1.0, 0.2, 0.0003, 1.3);
        var u = NBody.HillRadius(new Measured(1.0, 0.01), new Measured(0.2, 0.02), new Measured(0.0003, 1e-5), new Measured(1.3, 0.03));
        Require(readme.Contains(plain.ToString("R", CultureInfo.InvariantCulture), StringComparison.Ordinal), "README plain output " + plain.ToString("R", CultureInfo.InvariantCulture) + " | " + u + " | " + NBody.HillRadius(new Measured(1.0, 0.0), new Measured(0.99, 0.01), Measured.Exact(0.0003), Measured.Exact(1.3)));
        Require(readme.Contains(u.ToString(), StringComparison.Ordinal), "README uncertain output: " + u);
        var warn = NBody.HillRadius(new Measured(1.0, 0.0), new Measured(0.99, 0.01), Measured.Exact(0.0003), Measured.Exact(1.3));
        Require(readme.Contains(warn.ToString(), StringComparison.Ordinal), "README warning output: " + warn);
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("expected " + typeof(T).Name);
    }
}

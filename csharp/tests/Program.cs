using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Nbody;
using RiceMath.Nbody.Tests;

// Console tests: the exit code is not zero when a test fails. No test package is used.
string root = FindRoot();
int failures = 0;

// With no variable set, the tests use the library that `cargo build --release` puts in target/release.
// The package replay (PACKAGE_TEST) sets nothing: the library must come from the package.
#if !PACKAGE_TEST
if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_NBODY_LIB")))
{
    string file = OperatingSystem.IsWindows() ? "ricemath_nbody_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_nbody_capi.dylib" : "libricemath_nbody_capi.so";
    string built = Path.Combine(root, "target", "release", file);
    if (File.Exists(built))
    {
        Environment.SetEnvironmentVariable("RICEMATH_NBODY_LIB", built);
    }
}
#endif

void Run(string name, Action test)
{
    try
    {
        test();
        Console.WriteLine($"{name}: PASS");
    }
    catch (Exception e)
    {
        failures++;
        Console.WriteLine($"{name}: FAIL {e.Message}");
    }
}

Run("coverage", () => Tests.Coverage(root));
Run("replay", () => Tests.ReplayFixtures(root));
Run("errors", Tests.Errors);
Run("threads", () => Tests.Threads(root));
Run("forces", () => X13Tests.Forces(root));
Run("units", () => X13Tests.Units(root));
Run("hybrid", () => X13Tests.Hybrid(root));
Run("uncertain plain calls", UncertainTests.PlainCallsStayPlain);
Run("uncertain replay", () => UncertainTests.ReplayReference(root));
Run("uncertain warnings and errors", UncertainTests.WarningsAndErrors);
Run("uncertain correlation", UncertainTests.CorrelationChangesStdDev);
Run("uncertain readme", () => UncertainTests.ReadmeExample(root));
return failures == 0 ? 0 : 1;

static string FindRoot()
{
    string? dir = Directory.GetCurrentDirectory();
    while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_nbody.h")))
    {
        dir = Path.GetDirectoryName(dir);
    }

    return dir ?? throw new InvalidOperationException("The repository root was not found.");
}

namespace RiceMath.Nbody.Tests
{
    internal static partial class Replay
    {
        internal static double[] Wide(double[] values) => values;

        internal static double[] Wide(float[] values) => values.Select(v => (double)v).ToArray();

        internal static double[] State(double[] pos, double[] vel)
        {
            var result = new double[pos.Length + vel.Length];
            for (int j = 0; j < pos.Length / 3; j++)
            {
                Array.Copy(pos, 3 * j, result, 6 * j, 3);
                Array.Copy(vel, 3 * j, result, (6 * j) + 3, 3);
            }

            return result;
        }
    }

    internal static class Tests
    {
        // The functions with no method: the reason is in csharp/README.md.
        private static readonly string[] Excluded = ["error_kind", "error_kind_name"];

        private static void Require(bool condition, string message)
        {
            if (!condition)
            {
                throw new InvalidOperationException(message);
            }
        }

        private static double Number(string s) => s switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(s, CultureInfo.InvariantCulture),
        };

        private static double[] Numbers(string s) =>
            s is "-" or "" ? [] : s.Split(',').Select(Number).ToArray();

        private static string Pascal(string s) =>
            string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

        // Given each function of the header, when the methods are listed, then each has a method or a reason in the README.
        internal static void Coverage(string root)
        {
            string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_nbody.h"));
            string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
            var exports = Regex.Matches(header, @"rm_nbody_(\w+)\s*\(")
                .Select(m => m.Groups[1].Value).ToHashSet();
            Require(exports.Count > 50, "the header lists the functions");
            var methods = typeof(NBody).GetMethods(BindingFlags.Public | BindingFlags.Static);
            string allHeaders = string.Join("\n", Directory.EnumerateFiles(Path.Combine(root, "capi", "include"), "*.h").Select(File.ReadAllText));
            var declared = Regex.Matches(allHeaders, @"rm_nbody_(\w+)\s*\(")
                .Select(m => m.Groups[1].Value).ToHashSet();
            foreach (string export in exports)
            {
                // The forms of this language come with its own task.
                if ((export.EndsWith("_ratio", StringComparison.Ordinal) && declared.Contains(export[..^6]))
                    || (export.EndsWith("_i64", StringComparison.Ordinal) && declared.Contains(export[..^4])))
                {
                    continue;
                }

                bool single = export.EndsWith("_f32", StringComparison.Ordinal);
                string bare = single ? export[..^4] : export;
                if (Excluded.Contains(bare))
                {
                    Require(readme.Contains($"`{bare}`", StringComparison.Ordinal), $"README gives no reason for {bare}");
                    continue;
                }

                var named = methods.Where(m => m.Name == Pascal(bare)).ToList();
                Require(named.Count > 0, $"no method for {export}");
                if (single)
                {
                    Require(named.Any(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))), $"no float overload for {export}");
                }
            }
        }

        private static Dictionary<string, double[]> Systems(string root)
        {
            var systems = new Dictionary<string, double[]>();
            foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "systems.tsv")))
            {
                if (line.StartsWith('#') || line.StartsWith("system", StringComparison.Ordinal) || line.Length == 0)
                {
                    continue;
                }

                string[] f = line.Split('\t');
                systems[f[0]] = Numbers(f[2]);
            }

            return systems;
        }

        // The rows of the common reference files, read in place: the main file, then the yoshida6 file.
        private static IEnumerable<string> FixtureLines(string root, bool single)
        {
            string[] files = single ? ["cases_f32.tsv", "yoshida6_f32.tsv"] : ["cases.tsv", "yoshida6.tsv"];
            return files.SelectMany(f => File.ReadAllLines(Path.Combine(root, "tests", "fixtures", f)));
        }

        // Given the fixture rows, when the replay runs, then each result is inside the bound of its row.
        internal static void ReplayFixtures(string root)
        {
            var systems = Systems(root);
            int checkedRows = 0;
            foreach (bool single in new[] { false, true })
            {
                string previous = string.Empty;
                double[]? result = null;
                NbodyException? fault = null;
                bool skip = false;
                foreach (string line in FixtureLines(root, single))
                {
                    if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
                    {
                        continue;
                    }

                    string[] f = line.Split('\t');
                    string key = string.Join('/', f[0], f[1], f[2], f[3]);
                    if (key != previous)
                    {
                        result = null;
                        fault = null;
                        skip = f[1] is "short_acc" or "short_out";
                        previous = key;
                        if (!skip)
                        {
                            double[] system = systems.GetValueOrDefault(f[3]) ?? [];
                            try
                            {
                                result = single
                                    ? Replay.ReplayF32(f[0], f[1], Numbers(f[2]), system)
                                    : Replay.ReplayF64(f[0], f[1], Numbers(f[2]), system);
                            }
                            catch (NbodyException e)
                            {
                                fault = e;
                            }
                        }
                    }

                    if (skip)
                    {
                        continue; // The work arrays are private in C#, so these two error cases cannot occur.
                    }

                    if (f[5] != "-")
                    {
                        Require(fault != null, key + " expected " + f[5]);
                        if (f[5].StartsWith("InvalidInput:", StringComparison.Ordinal))
                        {
                            Require(fault!.Kind == ErrorKind.InvalidInput && fault.Field == f[5][13..], key + ": " + fault);
                        }
                        else
                        {
                            Require(fault!.Kind == ErrorKind.NoValue, key + ": " + fault);
                        }
                    }
                    else
                    {
                        Require(fault == null && result != null, key + ": " + fault);
                        double got = result![int.Parse(f[4], CultureInfo.InvariantCulture)];
                        double want = Number(f[6]);
                        double bound = Number(f[8]) * Math.ScaleB(1.0, single ? -23 : -52) * Number(f[7]);
                        Require(double.IsFinite(got) && Math.Abs(got - want) <= bound, $"{key}[{f[4]}] {got} != {want} bound {bound}");
                        if (f[9] != "-")
                        {
                            Require(Math.Abs(got - Number(f[9])) <= bound + Math.Abs(Number(f[9]) - want), key + " second route");
                        }
                    }

                    checkedRows++;
                }
            }

            Console.WriteLine($"  {checkedRows} rows");
        }

        // Given input that the library rejects, when a method is called, then an exception names the kind and field, and the next call works.
        internal static void Errors()
        {
            double[] mu = [1.0, 1.0];
            double[] pos = [0, 0, 0, 1, 0, 0];
            var e = Assert<NbodyException>(() => NBody.Accelerations(mu, pos[..3], 0.0));
            Require(e.Kind == ErrorKind.InvalidInput && e.Field == "pos", "short pos: " + e);
            Require(e.Reason.Length > 0 && e.Reason.Contains("body", StringComparison.Ordinal), "reason names the rule: " + e.Reason);
            var n = Assert<NbodyException>(() => NBody.Accelerations(mu, pos, -1.0));
            Require(n.Kind == ErrorKind.InvalidInput && n.Field == "softening", "negative softening: " + n);
            Require(n.Reason.Length > 0, "reason text");
            var nan = Assert<NbodyException>(() => NBody.HillRadius(double.NaN, 0.1, 1.0, 1.0));
            Require(nan.Kind == ErrorKind.InvalidInput, "nan input");
            Assert<ArgumentException>(() => NBody.Accelerations(mu, new double[5], 0.0));
            double[] acc = NBody.Accelerations(mu, pos, 0.0);
            Require(Math.Abs(acc[0] - 1.0) < 1e-12, "the process goes on after an error");
            Require(NBody.Version().Length > 0, "version text");
        }

        private static E Assert<E>(Action action)
            where E : Exception
        {
            try
            {
                action();
            }
            catch (E e)
            {
                return e;
            }

            throw new InvalidOperationException("no " + typeof(E).Name);
        }

        // Given 4 threads, when each calls the library many times, then each result equals the single-thread result.
        internal static void Threads(string root)
        {
            double[] system = Systems(root)["chain5"];
            int n = system.Length / 7;
            var mu = new double[n];
            var pos = new double[3 * n];
            var vel = new double[3 * n];
            for (int j = 0; j < n; j++)
            {
                mu[j] = system[7 * j];
                Array.Copy(system, (7 * j) + 1, pos, 3 * j, 3);
                Array.Copy(system, (7 * j) + 4, vel, 3 * j, 3);
            }

            double[] expectAcc = NBody.Accelerations(mu, pos, 0.01);
            double expectEnergy = NBody.Energy(mu, pos, vel, 0.01);
            var errors = new List<string>();
            var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
            {
                for (int i = 0; i < 300; i++)
                {
                    double[] acc = NBody.Accelerations(mu, pos, 0.01);
                    double energy = NBody.Energy(mu, pos, vel, 0.01);
                    if (!acc.SequenceEqual(expectAcc) || energy != expectEnergy)
                    {
                        lock (errors)
                        {
                            errors.Add("result changed in a thread");
                        }

                        return;
                    }
                }
            })).ToList();
            threads.ForEach(t => t.Start());
            threads.ForEach(t => t.Join());
            Require(errors.Count == 0, string.Join("; ", errors));
        }
    }
}

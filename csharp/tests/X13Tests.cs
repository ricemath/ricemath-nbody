using System.Globalization;
using RiceMath.Nbody;

namespace RiceMath.Nbody.Tests;

// Tests of the tiled and tree forces, the unit functions and the hybrid integrators against tests/data/.
internal static class X13Tests
{
    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static List<double[]> Rows(string root, string file) =>
        File.ReadAllLines(Path.Combine(root, "tests", "data", file))
            .Where(l => l.Length > 0 && !l.StartsWith('#'))
            .Select(l => l.Split('\t').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray())
            .ToList();

    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-12 * Math.Max(Math.Abs(b), 1e-3);

    private static string FieldOf(Action call)
    {
        try
        {
            call();
        }
        catch (NbodyException e)
        {
            return e.Field;
        }

        return "no error";
    }

    private static double Worst(double[] got, List<double[]> rows)
    {
        double worst = 0;
        for (int i = 0; i < rows.Count; i++)
        {
            double d = 0, n = 0;
            for (int c = 0; c < 3; c++)
            {
                d += Math.Pow(got[3 * i + c] - rows[i][4 + c], 2);
                n += Math.Pow(rows[i][4 + c], 2);
            }

            worst = Math.Max(worst, Math.Sqrt(d / n));
        }

        return worst;
    }

    // Given the tree reference rows, when tiled and tree forces run, then they match the reference.
    internal static void Forces(string root)
    {
        var rows = Rows(root, "tree.tsv");
        double[] mu = rows.Select(r => r[0]).ToArray();
        double[] pos = rows.SelectMany(r => new[] { r[1], r[2], r[3] }).ToArray();
        foreach (int tile in new[] { 1, 5, 16, 1000 })
        {
            Require(Worst(NBody.AccelerationsTiledNhp07(mu, pos, 0.05, tile), rows) < 1e-12, $"tiled {tile}");
        }

        Require(Worst(NBody.AccelerationsTreeBh86(mu, pos, 0.05, 0.0), rows) < 1e-12, "tree theta 0");
        Require(Worst(NBody.AccelerationsTreeBh86(mu, pos, 0.05, 0.3), rows) < 1e-2, "tree theta 0.3");
        float[] muF = mu.Select(x => (float)x).ToArray();
        float[] posF = pos.Select(x => (float)x).ToArray();
        Require(Worst(NBody.AccelerationsTiledNhp07(muF, posF, 0.05f, 7).Select(x => (double)x).ToArray(), rows) < 1e-3, "tiled f32");
        Require(Worst(NBody.AccelerationsTreeBh86(muF, posF, 0.05f, 0f).Select(x => (double)x).ToArray(), rows) < 1e-3, "tree f32");

        // One invalid input each: the tile, the opening angle and the empty mass list.
        bool tileRejected = false;
        try
        {
            NBody.AccelerationsTiledNhp07(mu, pos, 0.05, 0);
        }
        catch (ArgumentException)
        {
            tileRejected = true;
        }

        Require(tileRejected, "tile 0 is rejected");
        Require(FieldOf(() => NBody.AccelerationsTreeBh86(mu, pos, 0.05, double.NaN)) == "theta", "theta NaN");
        Require(FieldOf(() => NBody.AccelerationsTiledNhp07([], [], 0.1, 4)) == "mu", "empty mu");
    }

    // Given the units reference, when the Henon scaling and the conversions run, then they match.
    internal static void Units(string root)
    {
        var all = Rows(root, "units.tsv");
        var body = all.Take(all.Count - 1).ToList();
        double[] mu = body.Select(r => r[0]).ToArray();
        double[] pos = body.SelectMany(r => new[] { r[1], r[2], r[3] }).ToArray();
        double[] vel = body.SelectMany(r => new[] { r[4], r[5], r[6] }).ToArray();
        double[] start = [.. pos];
        double[] startVel = [.. vel];
        double[] cmPos = [.. pos];
        double[] cmVel = [.. vel];
        NBody.ToCenterOfMassFrame(mu, cmPos, cmVel);
        var u = NBody.ToHenonHm86(mu, pos, vel);
        double[] last = all[^1];
        Require(Close(u.Mass, last[0]) && Close(u.Length, last[1]) && Close(u.Time, last[2]), "unit sizes");
        for (int i = 0; i < body.Count; i++)
        {
            Require(Close(mu[i], body[i][7]), $"mu {i}");
            for (int c = 0; c < 3; c++)
            {
                Require(Close(pos[3 * i + c], body[i][8 + c]), $"pos {i} {c}");
                Require(Close(vel[3 * i + c], body[i][11 + c]), $"vel {i} {c}");
            }
        }

        // The round trip of the system units gives the center-of-mass state.
        NBody.ToPhysical(u.Length, u.Mass, u.Time, pos, vel);
        for (int k = 0; k < pos.Length; k++)
        {
            Require(Close(pos[k], cmPos[k]) && Close(vel[k], cmVel[k]), $"to_physical {k}");
        }

        NBody.FromPhysical(u.Length, u.Mass, u.Time, pos, vel);
        NBody.ToPhysical(u.Length, u.Mass, u.Time, pos, vel);
        Require(Close(pos[0], cmPos[0]), "from_physical");

        var h = NBody.HenonUnitsHm86(2.0e30, 1.5e11, 6.6743e-11);
        double t = Math.Sqrt(Math.Pow(1.5e11, 3) / (6.6743e-11 * 2.0e30));
        Require(Math.Abs(h.Time - t) <= 1e-14 * t && h.Length == 1.5e11 && h.Mass == 2.0e30, "henon_units");
        Require(NBody.HenonUnitsHm86(1f, 4f, 1f).Time == 8f, "henon_units f32");

        Require(FieldOf(() => NBody.HenonUnitsHm86(0.0, 1.0, 1.0)) == "total_mass", "bad total_mass");
        Require(FieldOf(() => NBody.ToHenonHm86(new double[2], new double[6], new double[6])) == "mu", "bad mu");
        Require(FieldOf(() => NBody.ToPhysical(0.0, 1.0, 1.0, start, startVel)) == "length", "bad length");
        Require(FieldOf(() => NBody.FromPhysical(1.0, -1.0, 1.0, start, startVel)) == "mass", "bad mass");
    }

    private static (double[] Mu, double[] Pos, double[] Vel, List<double[]> Rows) Encounter(string root)
    {
        var rows = Rows(root, "hybrid.tsv");
        return (
            rows.Select(r => r[1]).ToArray(),
            rows.SelectMany(r => new[] { r[2], r[3], 0.0 }).ToArray(),
            rows.SelectMany(r => new[] { r[4], r[5], 0.0 }).ToArray(),
            rows);
    }

    private static double Error(double[] pos, double[] vel, List<double[]> rows)
    {
        double worst = 0;
        for (int i = 0; i < rows.Count; i++)
        {
            double[] got = [pos[3 * i], pos[(3 * i) + 1], vel[3 * i], vel[(3 * i) + 1]];
            for (int k = 0; k < 4; k++)
            {
                worst = Math.Max(worst, Math.Abs(got[k] - rows[i][6 + k]));
            }
        }

        return worst;
    }

    // Given the encounter reference at t = 6, when each hybrid method runs, then the error is below the bound.
    internal static void Hybrid(string root)
    {
        var (mu, pos, vel, rows) = Encounter(root);
        double[] rc = Enumerable.Repeat(0.08, mu.Length).ToArray();
        double[] p = [.. pos];
        double[] v = [.. vel];
        NBody.HybridC99(mu, p, v, rc, 0.1, 60, 8);
        Require(Error(p, v, rows) < 5e-5, "hybrid_c99");
        p = [.. pos];
        v = [.. vel];
        NBody.HybridDll98(mu, p, v, rc, 0.1, 60, 4, 3, 0.5);
        Require(Error(p, v, rows) < 5e-5, "hybrid_dll98");
        float[] pf = pos.Select(x => (float)x).ToArray();
        float[] vf = vel.Select(x => (float)x).ToArray();
        NBody.HybridC99(mu.Select(x => (float)x).ToArray(), pf, vf, rc.Select(x => (float)x).ToArray(), 0.1f, 60, 8);
        Require(Error(pf.Select(x => (double)x).ToArray(), vf.Select(x => (double)x).ToArray(), rows) < 1e-4, "hybrid_c99 f32");

        // Zero steps keep the state; bad arguments name the field.
        p = [.. pos];
        NBody.HybridC99(mu, p, v, rc, 0.1, 0, 8);
        Require(p.SequenceEqual(pos), "zero steps");
        Require(FieldOf(() => NBody.HybridC99(mu, p, v, new double[mu.Length], 0.1, 1, 8)) == "r_crit", "bad r_crit");
        Require(FieldOf(() => NBody.HybridC99(mu, p, v, rc, 0.1, 1, 0)) == "substeps", "bad substeps");
        Require(FieldOf(() => NBody.HybridDll98(mu, p, v, rc, 0.1, 1, 9, 3, 0.5)) == "levels", "bad levels");
    }
}

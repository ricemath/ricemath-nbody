// Tiled and tree forces, Henon units, unit conversion and the hybrid integrators.
using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

/// <summary>Unit sizes: the length, mass and time of a unit system.</summary>
public readonly record struct UnitSystem<T>(T Length, T Mass, T Time) where T : unmanaged;

public static partial class NBody
{
    private static void Need(bool ok, string name, string reason)
    {
        if (!ok)
        {
            throw new ArgumentException(reason, name);
        }
    }

    private static TResult WithNodes<TResult>(int bodies, bool single, Func<nint, nuint, TResult> use)
    {
        nuint size = single ? Native.TreeNodeSizeF32() : Native.TreeNodeSize();
        nuint align = single ? Native.TreeNodeAlignF32() : Native.TreeNodeAlign();
        nuint cells = (nuint)Math.Max(1, 65 * bodies);
        byte[] raw = GC.AllocateUninitializedArray<byte>(checked((int)((cells * size) + align)), pinned: true);
        nint start = Marshal.UnsafeAddrOfPinnedArrayElement(raw, 0);
        nint shift = (nint)((align - ((nuint)start % align)) % align);
        TResult result = use(start + shift, cells);
        GC.KeepAlive(raw);
        return result;
    }

    public static double[] AccelerationsTiledNhp07(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, double softening, int tile)
    {
        Need(tile >= 1, nameof(tile), "The tile must be at least 1.");
        var acc = new double[pos.Length];
        NativeDetail detail = default;
        Check(Native.AccelerationsTiledNhp07(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, (nuint)tile, ref Mut(acc), (nuint)mu.Length, ref detail), in detail);
        return acc;
    }

    public static double[] AccelerationsTreeBh86(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, double softening, double theta)
    {
        var acc = new double[pos.Length];
        var order = new nuint[mu.Length];
        NativeDetail detail = default;
        int code = WithNodes(mu.Length, false, (nodes, cells) =>
            Native.AccelerationsTreeBh86(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, theta, nodes, cells, ref Mut<nuint>(order), (nuint)order.Length, ref Mut(acc), (nuint)mu.Length, ref detail));
        Check(code, in detail);
        return acc;
    }

    public static UnitSystem<double> HenonUnitsHm86(double totalMass, double virialRadius, double g)
    {
        var u = new double[3];
        NativeDetail detail = default;
        Check(Native.HenonUnitsHm86(totalMass, virialRadius, g, ref u[0], ref detail), in detail);
        return new(u[0], u[1], u[2]);
    }

    /// <summary>Moves the system to its center-of-mass frame and scales it to Henon units, in place.</summary>
    public static UnitSystem<double> ToHenonHm86(Span<double> mu, Span<double> pos, Span<double> vel)
    {
        var u = new double[3];
        NativeDetail detail = default;
        Check(Native.ToHenonHm86(ref Mut(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref u[0], ref detail), in detail);
        return new(u[0], u[1], u[2]);
    }

    /// <summary>Converts positions and velocities from system units to the units of the caller, in place.</summary>
    public static void ToPhysical(double length, double mass, double time, Span<double> pos, Span<double> vel)
    {
        NativeDetail detail = default;
        Check(Native.ToPhysical(length, mass, time, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    /// <summary>Converts positions and velocities from the units of the caller to system units, in place.</summary>
    public static void FromPhysical(double length, double mass, double time, Span<double> pos, Span<double> vel)
    {
        NativeDetail detail = default;
        Check(Native.FromPhysical(length, mass, time, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    /// <summary>Hybrid integrator with a switch at the critical radius (C99 form). pos and vel change in place.</summary>
    public static void HybridC99(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, ReadOnlySpan<double> rCrit, double dt, uint steps, uint substeps)
    {
        var q = new double[pos.Length];
        var v = new double[pos.Length];
        var close = new byte[mu.Length];
        NativeDetail detail = default;
        Check(Native.HybridC99(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(rCrit), (nuint)rCrit.Length, ref Mut<double>(q), Bodies(q.Length, "pos"), ref Mut<double>(v), Bodies(v.Length, "pos"), ref Mut<byte>(close), (nuint)close.Length, dt, steps, substeps, ref detail), in detail);
    }

    /// <summary>Hybrid integrator with shells (DLL98 form). pos and vel change in place.</summary>
    public static void HybridDll98(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, ReadOnlySpan<double> rCrit, double dt, uint steps, byte levels, byte substeps, double ratio)
    {
        var q = new double[pos.Length];
        var v = new double[pos.Length];
        var close = new byte[mu.Length];
        NativeDetail detail = default;
        Check(Native.HybridDll98(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(rCrit), (nuint)rCrit.Length, ref Mut<double>(q), Bodies(q.Length, "pos"), ref Mut<double>(v), Bodies(v.Length, "pos"), ref Mut<byte>(close), (nuint)close.Length, dt, steps, levels, substeps, ratio, ref detail), in detail);
    }

    public static float[] AccelerationsTiledNhp07(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, float softening, int tile)
    {
        Need(tile >= 1, nameof(tile), "The tile must be at least 1.");
        var acc = new float[pos.Length];
        NativeDetail detail = default;
        Check(Native.AccelerationsTiledNhp07F32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, (nuint)tile, ref Mut(acc), (nuint)mu.Length, ref detail), in detail);
        return acc;
    }

    public static float[] AccelerationsTreeBh86(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, float softening, float theta)
    {
        var acc = new float[pos.Length];
        var order = new nuint[mu.Length];
        NativeDetail detail = default;
        int code = WithNodes(mu.Length, true, (nodes, cells) =>
            Native.AccelerationsTreeBh86F32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, theta, nodes, cells, ref Mut<nuint>(order), (nuint)order.Length, ref Mut(acc), (nuint)mu.Length, ref detail));
        Check(code, in detail);
        return acc;
    }

    public static UnitSystem<float> HenonUnitsHm86(float totalMass, float virialRadius, float g)
    {
        var u = new float[3];
        NativeDetail detail = default;
        Check(Native.HenonUnitsHm86F32(totalMass, virialRadius, g, ref u[0], ref detail), in detail);
        return new(u[0], u[1], u[2]);
    }

    /// <summary>Moves the system to its center-of-mass frame and scales it to Henon units, in place.</summary>
    public static UnitSystem<float> ToHenonHm86(Span<float> mu, Span<float> pos, Span<float> vel)
    {
        var u = new float[3];
        NativeDetail detail = default;
        Check(Native.ToHenonHm86F32(ref Mut(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref u[0], ref detail), in detail);
        return new(u[0], u[1], u[2]);
    }

    /// <summary>Converts positions and velocities from system units to the units of the caller, in place.</summary>
    public static void ToPhysical(float length, float mass, float time, Span<float> pos, Span<float> vel)
    {
        NativeDetail detail = default;
        Check(Native.ToPhysicalF32(length, mass, time, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    /// <summary>Converts positions and velocities from the units of the caller to system units, in place.</summary>
    public static void FromPhysical(float length, float mass, float time, Span<float> pos, Span<float> vel)
    {
        NativeDetail detail = default;
        Check(Native.FromPhysicalF32(length, mass, time, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    /// <summary>Hybrid integrator with a switch at the critical radius (C99 form). pos and vel change in place.</summary>
    public static void HybridC99(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, ReadOnlySpan<float> rCrit, float dt, uint steps, uint substeps)
    {
        var q = new float[pos.Length];
        var v = new float[pos.Length];
        var close = new byte[mu.Length];
        NativeDetail detail = default;
        Check(Native.HybridC99F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(rCrit), (nuint)rCrit.Length, ref Mut<float>(q), Bodies(q.Length, "pos"), ref Mut<float>(v), Bodies(v.Length, "pos"), ref Mut<byte>(close), (nuint)close.Length, dt, steps, substeps, ref detail), in detail);
    }

    /// <summary>Hybrid integrator with shells (DLL98 form). pos and vel change in place.</summary>
    public static void HybridDll98(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, ReadOnlySpan<float> rCrit, float dt, uint steps, byte levels, byte substeps, float ratio)
    {
        var q = new float[pos.Length];
        var v = new float[pos.Length];
        var close = new byte[mu.Length];
        NativeDetail detail = default;
        Check(Native.HybridDll98F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(rCrit), (nuint)rCrit.Length, ref Mut<float>(q), Bodies(q.Length, "pos"), ref Mut<float>(v), Bodies(v.Length, "pos"), ref Mut<byte>(close), (nuint)close.Length, dt, steps, levels, substeps, ratio, ref detail), in detail);
    }
}

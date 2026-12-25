// Generated from capi/include/ricemath_nbody.h.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

/// <summary>The functions of the library.</summary>
public static partial class NBody
{
    public static double[] Accelerations(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, double softening)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.Accelerations(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, ref Mut(acc), (nuint)mu.Length, ref detail), in detail);
        return acc;
    }

    public static float[] Accelerations(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, float softening)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.AccelerationsF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), softening, ref Mut(acc), (nuint)mu.Length, ref detail), in detail);
        return acc;
    }

    public static double Energy(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel, double softening)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.Energy(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), softening, ref result, ref detail), in detail);
        return result;
    }

    public static float Energy(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel, float softening)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.EnergyF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), softening, ref result, ref detail), in detail);
        return result;
    }

    public static double[] Momentum(ReadOnlySpan<double> mu, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        var result = new double[3];
        Check(Native.Momentum(in Ref(mu), (nuint)mu.Length, in Ref(vel), Bodies(vel.Length, "vel"), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] Momentum(ReadOnlySpan<float> mu, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        var result = new float[3];
        Check(Native.MomentumF32(in Ref(mu), (nuint)mu.Length, in Ref(vel), Bodies(vel.Length, "vel"), ref result[0], ref detail), in detail);
        return result;
    }

    public static double[] AngularMomentum(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        var result = new double[3];
        Check(Native.AngularMomentum(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] AngularMomentum(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        var result = new float[3];
        Check(Native.AngularMomentumF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result[0], ref detail), in detail);
        return result;
    }

    public static CenterOfMassResult<double> CenterOfMass(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        var outPos = new double[3];
        var outVel = new double[3];
        Check(Native.CenterOfMass(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref outPos[0], ref outVel[0], ref detail), in detail);
        return new(outPos, outVel);
    }

    public static CenterOfMassResult<float> CenterOfMass(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        var outPos = new float[3];
        var outVel = new float[3];
        Check(Native.CenterOfMassF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref outPos[0], ref outVel[0], ref detail), in detail);
        return new(outPos, outVel);
    }

    public static void ToCenterOfMassFrame(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel)
    {
        NativeDetail detail = default;
        Check(Native.ToCenterOfMassFrame(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    public static void ToCenterOfMassFrame(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel)
    {
        NativeDetail detail = default;
        Check(Native.ToCenterOfMassFrameF32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref detail), in detail);
    }

    public static double MinFreeFallTime(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MinFreeFallTime(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result, ref detail), in detail);
        return result;
    }

    public static float MinFreeFallTime(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MinFreeFallTimeF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result, ref detail), in detail);
        return result;
    }

    public static double MinCrossingTime(ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MinCrossingTime(in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static float MinCrossingTime(ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MinCrossingTimeF32(in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static double HillRadius(double a, double e, double muBody, double muCentral)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.HillRadius(a, e, muBody, muCentral, ref result, ref detail), in detail);
        return result;
    }

    public static float HillRadius(float a, float e, float muBody, float muCentral)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.HillRadiusF32(a, e, muBody, muCentral, ref result, ref detail), in detail);
        return result;
    }

    public static double VirialRatio(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel, double softening)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.VirialRatio(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), softening, ref result, ref detail), in detail);
        return result;
    }

    public static float VirialRatio(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel, float softening)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.VirialRatioF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), softening, ref result, ref detail), in detail);
        return result;
    }

    public static void LeapfrogKdk(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.LeapfrogKdk(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void LeapfrogKdk(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.LeapfrogKdkF32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void LeapfrogDkd(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.LeapfrogDkd(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void LeapfrogDkd(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.LeapfrogDkdF32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Yoshida4(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.Yoshida4(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Yoshida4(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.Yoshida4F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Yoshida6(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.Yoshida6(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Yoshida6(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.Yoshida6F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void TripleJump6(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.TripleJump6(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void TripleJump6(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.TripleJump6F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void TripleJump8(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.TripleJump8(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void TripleJump8(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.TripleJump8F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static JacobiResult<double> ToJacobi(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        var outPos = new double[3 * mu.Length];
        var outVel = new double[3 * mu.Length];
        Check(Native.ToJacobi(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref Mut(outPos), (nuint)mu.Length, ref Mut(outVel), (nuint)mu.Length, ref detail), in detail);
        return new(outPos, outVel);
    }

    public static JacobiResult<float> ToJacobi(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        var outPos = new float[3 * mu.Length];
        var outVel = new float[3 * mu.Length];
        Check(Native.ToJacobiF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref Mut(outPos), (nuint)mu.Length, ref Mut(outVel), (nuint)mu.Length, ref detail), in detail);
        return new(outPos, outVel);
    }

    public static JacobiResult<double> FromJacobi(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        var outPos = new double[3 * mu.Length];
        var outVel = new double[3 * mu.Length];
        Check(Native.FromJacobi(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref Mut(outPos), (nuint)mu.Length, ref Mut(outVel), (nuint)mu.Length, ref detail), in detail);
        return new(outPos, outVel);
    }

    public static JacobiResult<float> FromJacobi(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        var outPos = new float[3 * mu.Length];
        var outVel = new float[3 * mu.Length];
        Check(Native.FromJacobiF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref Mut(outPos), (nuint)mu.Length, ref Mut(outVel), (nuint)mu.Length, ref detail), in detail);
        return new(outPos, outVel);
    }

    public static ClosestPairResult<double> ClosestPair(ReadOnlySpan<double> pos)
    {
        NativeDetail detail = default;
        nuint outI = 0;
        nuint outJ = 0;
        double distance = 0;
        Check(Native.ClosestPair(in Ref(pos), Bodies(pos.Length, "pos"), ref outI, ref outJ, ref distance, ref detail), in detail);
        return new((int)outI, (int)outJ, distance);
    }

    public static ClosestPairResult<float> ClosestPair(ReadOnlySpan<float> pos)
    {
        NativeDetail detail = default;
        nuint outI = 0;
        nuint outJ = 0;
        float distance = 0;
        Check(Native.ClosestPairF32(in Ref(pos), Bodies(pos.Length, "pos"), ref outI, ref outJ, ref distance, ref detail), in detail);
        return new((int)outI, (int)outJ, distance);
    }

    public static ClosestApproachResult<double> LinearClosestApproach(ReadOnlySpan<double> r1, ReadOnlySpan<double> v1, ReadOnlySpan<double> r2, ReadOnlySpan<double> v2, double dt)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        var result = new double[2];
        Check(Native.LinearClosestApproach(in Ref(r1), in Ref(v1), in Ref(r2), in Ref(v2), dt, ref result[0], ref detail), in detail);
        return new(result[0], result[1]);
    }

    public static ClosestApproachResult<float> LinearClosestApproach(ReadOnlySpan<float> r1, ReadOnlySpan<float> v1, ReadOnlySpan<float> r2, ReadOnlySpan<float> v2, float dt)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        var result = new float[2];
        Check(Native.LinearClosestApproachF32(in Ref(r1), in Ref(v1), in Ref(r2), in Ref(v2), dt, ref result[0], ref detail), in detail);
        return new(result[0], result[1]);
    }

    public static double[] Add(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new double[3];
        Check(Native.Add(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] Add(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new float[3];
        Check(Native.AddF32(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static double[] Sub(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new double[3];
        Check(Native.Sub(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] Sub(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new float[3];
        Check(Native.SubF32(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static double[] Scale(double s, ReadOnlySpan<double> a)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        var result = new double[3];
        Check(Native.Scale(s, in Ref(a), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] Scale(float s, ReadOnlySpan<float> a)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        var result = new float[3];
        Check(Native.ScaleF32(s, in Ref(a), ref result[0], ref detail), in detail);
        return result;
    }

    public static double Dot(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        double result = 0;
        Check(Native.Dot(in Ref(a), in Ref(b), ref result, ref detail), in detail);
        return result;
    }

    public static float Dot(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        float result = 0;
        Check(Native.DotF32(in Ref(a), in Ref(b), ref result, ref detail), in detail);
        return result;
    }

    public static double[] Cross(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new double[3];
        Check(Native.Cross(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] Cross(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        Need3(b.Length, "b");
        var result = new float[3];
        Check(Native.CrossF32(in Ref(a), in Ref(b), ref result[0], ref detail), in detail);
        return result;
    }

    public static double Norm(ReadOnlySpan<double> a)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        double result = 0;
        Check(Native.Norm(in Ref(a), ref result, ref detail), in detail);
        return result;
    }

    public static float Norm(ReadOnlySpan<float> a)
    {
        NativeDetail detail = default;
        Need3(a.Length, "a");
        float result = 0;
        Check(Native.NormF32(in Ref(a), ref result, ref detail), in detail);
        return result;
    }

    public static void Kick(Span<double> vel, ReadOnlySpan<double> acc, double h)
    {
        NativeDetail detail = default;
        Check(Native.Kick(ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(acc), Bodies(acc.Length, "acc"), h, ref detail), in detail);
    }

    public static void Kick(Span<float> vel, ReadOnlySpan<float> acc, float h)
    {
        NativeDetail detail = default;
        Check(Native.KickF32(ref Mut(vel), Bodies(vel.Length, "vel"), in Ref(acc), Bodies(acc.Length, "acc"), h, ref detail), in detail);
    }

    public static void Drift(Span<double> pos, ReadOnlySpan<double> vel, double h)
    {
        NativeDetail detail = default;
        Check(Native.Drift(ref Mut(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), h, ref detail), in detail);
    }

    public static void Drift(Span<float> pos, ReadOnlySpan<float> vel, float h)
    {
        NativeDetail detail = default;
        Check(Native.DriftF32(ref Mut(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), h, ref detail), in detail);
    }

    public static double ChangeoverWeight(double r, double rCrit)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.ChangeoverWeight(r, rCrit, ref result, ref detail), in detail);
        return result;
    }

    public static float ChangeoverWeight(float r, float rCrit)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.ChangeoverWeightF32(r, rCrit, ref result, ref detail), in detail);
        return result;
    }

    public static double ChangeoverWeightDerivative(double r, double rCrit)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.ChangeoverWeightDerivative(r, rCrit, ref result, ref detail), in detail);
        return result;
    }

    public static float ChangeoverWeightDerivative(float r, float rCrit)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.ChangeoverWeightDerivativeF32(r, rCrit, ref result, ref detail), in detail);
        return result;
    }

    public static double MutualHillRadius(double a1, double a2, double mu1, double mu2, double muCentral)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MutualHillRadius(a1, a2, mu1, mu2, muCentral, ref result, ref detail), in detail);
        return result;
    }

    public static float MutualHillRadius(float a1, float a2, float mu1, float mu2, float muCentral)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MutualHillRadiusF32(a1, a2, mu1, mu2, muCentral, ref result, ref detail), in detail);
        return result;
    }

    public static double? LinearCollisionTime(ReadOnlySpan<double> r1, ReadOnlySpan<double> v1, ReadOnlySpan<double> r2, ReadOnlySpan<double> v2, double radiusSum, double dt)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        nuint outPresent = 0;
        double result = 0;
        Check(Native.LinearCollisionTime(in Ref(r1), in Ref(v1), in Ref(r2), in Ref(v2), radiusSum, dt, ref outPresent, ref result, ref detail), in detail);
        return outPresent != 0 ? result : null;
    }

    public static float? LinearCollisionTime(ReadOnlySpan<float> r1, ReadOnlySpan<float> v1, ReadOnlySpan<float> r2, ReadOnlySpan<float> v2, float radiusSum, float dt)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        nuint outPresent = 0;
        float result = 0;
        Check(Native.LinearCollisionTimeF32(in Ref(r1), in Ref(v1), in Ref(r2), in Ref(v2), radiusSum, dt, ref outPresent, ref result, ref detail), in detail);
        return outPresent != 0 ? result : null;
    }

    public static MergedBodyResult<double> MergePair(double mu1, ReadOnlySpan<double> r1, ReadOnlySpan<double> v1, double mu2, ReadOnlySpan<double> r2, ReadOnlySpan<double> v2)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        var result = new double[7];
        Check(Native.MergePair(mu1, in Ref(r1), in Ref(v1), mu2, in Ref(r2), in Ref(v2), ref result[0], ref detail), in detail);
        return new(result[0], result[1..4], result[4..7]);
    }

    public static MergedBodyResult<float> MergePair(float mu1, ReadOnlySpan<float> r1, ReadOnlySpan<float> v1, float mu2, ReadOnlySpan<float> r2, ReadOnlySpan<float> v2)
    {
        NativeDetail detail = default;
        Need3(r1.Length, "r1");
        Need3(v1.Length, "v1");
        Need3(r2.Length, "r2");
        Need3(v2.Length, "v2");
        var result = new float[7];
        Check(Native.MergePairF32(mu1, in Ref(r1), in Ref(v1), mu2, in Ref(r2), in Ref(v2), ref result[0], ref detail), in detail);
        return new(result[0], result[1..4], result[4..7]);
    }

    public static void Suzuki4(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.Suzuki4(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Suzuki4(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.Suzuki4F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Suzuki6(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.Suzuki6(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static void Suzuki6(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.Suzuki6F32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, softening, dt, steps, ref detail), in detail);
    }

    public static double MomentOfInertia(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MomentOfInertia(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result, ref detail), in detail);
        return result;
    }

    public static float MomentOfInertia(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MomentOfInertiaF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result, ref detail), in detail);
        return result;
    }

    public static double MomentOfInertiaRate(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MomentOfInertiaRate(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static float MomentOfInertiaRate(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MomentOfInertiaRateF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static double[] InertiaTensor(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos)
    {
        NativeDetail detail = default;
        var result = new double[9];
        Check(Native.InertiaTensor(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] InertiaTensor(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos)
    {
        NativeDetail detail = default;
        var result = new float[9];
        Check(Native.InertiaTensorF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), ref result[0], ref detail), in detail);
        return result;
    }

    public static double PairSemiMajorAxis(double muPair, ReadOnlySpan<double> dr, ReadOnlySpan<double> dv)
    {
        NativeDetail detail = default;
        Need3(dr.Length, "dr");
        Need3(dv.Length, "dv");
        double result = 0;
        Check(Native.PairSemiMajorAxis(muPair, in Ref(dr), in Ref(dv), ref result, ref detail), in detail);
        return result;
    }

    public static float PairSemiMajorAxis(float muPair, ReadOnlySpan<float> dr, ReadOnlySpan<float> dv)
    {
        NativeDetail detail = default;
        Need3(dr.Length, "dr");
        Need3(dv.Length, "dv");
        float result = 0;
        Check(Native.PairSemiMajorAxisF32(muPair, in Ref(dr), in Ref(dv), ref result, ref detail), in detail);
        return result;
    }

    public static double PairEccentricity(double muPair, ReadOnlySpan<double> dr, ReadOnlySpan<double> dv)
    {
        NativeDetail detail = default;
        Need3(dr.Length, "dr");
        Need3(dv.Length, "dv");
        double result = 0;
        Check(Native.PairEccentricity(muPair, in Ref(dr), in Ref(dv), ref result, ref detail), in detail);
        return result;
    }

    public static float PairEccentricity(float muPair, ReadOnlySpan<float> dr, ReadOnlySpan<float> dv)
    {
        NativeDetail detail = default;
        Need3(dr.Length, "dr");
        Need3(dv.Length, "dv");
        float result = 0;
        Check(Native.PairEccentricityF32(muPair, in Ref(dr), in Ref(dv), ref result, ref detail), in detail);
        return result;
    }

    public static double MinPairPeriod(ReadOnlySpan<double> mu, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel)
    {
        NativeDetail detail = default;
        double result = 0;
        Check(Native.MinPairPeriod(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static float MinPairPeriod(ReadOnlySpan<float> mu, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel)
    {
        NativeDetail detail = default;
        float result = 0;
        Check(Native.MinPairPeriodF32(in Ref(mu), (nuint)mu.Length, in Ref(pos), Bodies(pos.Length, "pos"), in Ref(vel), Bodies(vel.Length, "vel"), ref result, ref detail), in detail);
        return result;
    }

    public static double[] KeplerDrift(double gm, ReadOnlySpan<double> pos, ReadOnlySpan<double> vel, double dt)
    {
        NativeDetail detail = default;
        Need3(pos.Length, "pos");
        Need3(vel.Length, "vel");
        var result = new double[6];
        Check(Native.KeplerDrift(gm, in Ref(pos), in Ref(vel), dt, ref result[0], ref detail), in detail);
        return result;
    }

    public static float[] KeplerDrift(float gm, ReadOnlySpan<float> pos, ReadOnlySpan<float> vel, float dt)
    {
        NativeDetail detail = default;
        Need3(pos.Length, "pos");
        Need3(vel.Length, "vel");
        var result = new float[6];
        Check(Native.KeplerDriftF32(gm, in Ref(pos), in Ref(vel), dt, ref result[0], ref detail), in detail);
        return result;
    }

    public static void WisdomHolman(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        var jpos = new double[3 * mu.Length];
        var jvel = new double[3 * mu.Length];
        Check(Native.WisdomHolman(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, ref Mut(jpos), (nuint)mu.Length, ref Mut(jvel), (nuint)mu.Length, dt, steps, ref detail), in detail);
    }

    public static void WisdomHolman(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        var jpos = new float[3 * mu.Length];
        var jvel = new float[3 * mu.Length];
        Check(Native.WisdomHolmanF32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, ref Mut(jpos), (nuint)mu.Length, ref Mut(jvel), (nuint)mu.Length, dt, steps, ref detail), in detail);
    }

    public static void LeapfrogKdkCompensated(ReadOnlySpan<double> mu, Span<double> pos, Span<double> vel, Span<double> posC, Span<double> velC, double softening, double dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new double[3 * mu.Length];
        Check(Native.LeapfrogKdkCompensated(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, ref Mut(posC), Bodies(posC.Length, "posC"), ref Mut(velC), Bodies(velC.Length, "velC"), softening, dt, steps, ref detail), in detail);
    }

    public static void LeapfrogKdkCompensated(ReadOnlySpan<float> mu, Span<float> pos, Span<float> vel, Span<float> posC, Span<float> velC, float softening, float dt, uint steps)
    {
        NativeDetail detail = default;
        var acc = new float[3 * mu.Length];
        Check(Native.LeapfrogKdkCompensatedF32(in Ref(mu), (nuint)mu.Length, ref Mut(pos), Bodies(pos.Length, "pos"), ref Mut(vel), Bodies(vel.Length, "vel"), ref Mut(acc), (nuint)mu.Length, ref Mut(posC), Bodies(posC.Length, "posC"), ref Mut(velC), Bodies(velC.Length, "velC"), softening, dt, steps, ref detail), in detail);
    }
}

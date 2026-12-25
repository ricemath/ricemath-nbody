// Generated from capi/include/ricemath_nbody.h; the declarations follow the header order.
using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

internal static partial class Native
{
    internal const string Lib = "ricemath_nbody_capi";

    [LibraryImport(Lib, EntryPoint = "rm_nbody_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_version")]
    internal static partial nint Version();

    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations")]
    internal static partial int Accelerations(in double mu, nuint muLen, in double pos, nuint posLen, double softening, ref double acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations_f32")]
    internal static partial int AccelerationsF32(in float mu, nuint muLen, in float pos, nuint posLen, float softening, ref float acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_energy")]
    internal static partial int Energy(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, double softening, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_energy_f32")]
    internal static partial int EnergyF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, float softening, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_momentum")]
    internal static partial int Momentum(in double mu, nuint muLen, in double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_momentum_f32")]
    internal static partial int MomentumF32(in float mu, nuint muLen, in float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_angular_momentum")]
    internal static partial int AngularMomentum(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_angular_momentum_f32")]
    internal static partial int AngularMomentumF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_center_of_mass")]
    internal static partial int CenterOfMass(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double outPos, ref double outVel, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_center_of_mass_f32")]
    internal static partial int CenterOfMassF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float outPos, ref float outVel, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_center_of_mass_frame")]
    internal static partial int ToCenterOfMassFrame(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_center_of_mass_frame_f32")]
    internal static partial int ToCenterOfMassFrameF32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_free_fall_time")]
    internal static partial int MinFreeFallTime(in double mu, nuint muLen, in double pos, nuint posLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_free_fall_time_f32")]
    internal static partial int MinFreeFallTimeF32(in float mu, nuint muLen, in float pos, nuint posLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_crossing_time")]
    internal static partial int MinCrossingTime(in double pos, nuint posLen, in double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_crossing_time_f32")]
    internal static partial int MinCrossingTimeF32(in float pos, nuint posLen, in float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hill_radius")]
    internal static partial int HillRadius(double a, double e, double muBody, double muCentral, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hill_radius_f32")]
    internal static partial int HillRadiusF32(float a, float e, float muBody, float muCentral, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_virial_ratio")]
    internal static partial int VirialRatio(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, double softening, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_virial_ratio_f32")]
    internal static partial int VirialRatioF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, float softening, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_kdk")]
    internal static partial int LeapfrogKdk(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_kdk_f32")]
    internal static partial int LeapfrogKdkF32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_dkd")]
    internal static partial int LeapfrogDkd(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_dkd_f32")]
    internal static partial int LeapfrogDkdF32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_yoshida4")]
    internal static partial int Yoshida4(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_yoshida4_f32")]
    internal static partial int Yoshida4F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_yoshida6")]
    internal static partial int Yoshida6(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_yoshida6_f32")]
    internal static partial int Yoshida6F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_triple_jump6")]
    internal static partial int TripleJump6(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_triple_jump6_f32")]
    internal static partial int TripleJump6F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_triple_jump8")]
    internal static partial int TripleJump8(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_triple_jump8_f32")]
    internal static partial int TripleJump8F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_jacobi")]
    internal static partial int ToJacobi(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double outPos, nuint outPosLen, ref double outVel, nuint outVelLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_jacobi_f32")]
    internal static partial int ToJacobiF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float outPos, nuint outPosLen, ref float outVel, nuint outVelLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_from_jacobi")]
    internal static partial int FromJacobi(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double outPos, nuint outPosLen, ref double outVel, nuint outVelLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_from_jacobi_f32")]
    internal static partial int FromJacobiF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float outPos, nuint outPosLen, ref float outVel, nuint outVelLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_closest_pair")]
    internal static partial int ClosestPair(in double pos, nuint posLen, ref nuint outI, ref nuint outJ, ref double outDistance, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_closest_pair_f32")]
    internal static partial int ClosestPairF32(in float pos, nuint posLen, ref nuint outI, ref nuint outJ, ref float outDistance, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_linear_closest_approach")]
    internal static partial int LinearClosestApproach(in double r1, in double v1, in double r2, in double v2, double dt, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_linear_closest_approach_f32")]
    internal static partial int LinearClosestApproachF32(in float r1, in float v1, in float r2, in float v2, float dt, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_add")]
    internal static partial int Add(in double a, in double b, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_add_f32")]
    internal static partial int AddF32(in float a, in float b, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_sub")]
    internal static partial int Sub(in double a, in double b, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_sub_f32")]
    internal static partial int SubF32(in float a, in float b, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_scale")]
    internal static partial int Scale(double s, in double a, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_scale_f32")]
    internal static partial int ScaleF32(float s, in float a, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_dot")]
    internal static partial int Dot(in double a, in double b, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_dot_f32")]
    internal static partial int DotF32(in float a, in float b, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_cross")]
    internal static partial int Cross(in double a, in double b, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_cross_f32")]
    internal static partial int CrossF32(in float a, in float b, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_norm")]
    internal static partial int Norm(in double a, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_norm_f32")]
    internal static partial int NormF32(in float a, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_kick")]
    internal static partial int Kick(ref double vel, nuint velLen, in double acc, nuint accLen, double h, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_kick_f32")]
    internal static partial int KickF32(ref float vel, nuint velLen, in float acc, nuint accLen, float h, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_drift")]
    internal static partial int Drift(ref double pos, nuint posLen, in double vel, nuint velLen, double h, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_drift_f32")]
    internal static partial int DriftF32(ref float pos, nuint posLen, in float vel, nuint velLen, float h, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight")]
    internal static partial int ChangeoverWeight(double r, double rCrit, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight_f32")]
    internal static partial int ChangeoverWeightF32(float r, float rCrit, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight_derivative")]
    internal static partial int ChangeoverWeightDerivative(double r, double rCrit, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_changeover_weight_derivative_f32")]
    internal static partial int ChangeoverWeightDerivativeF32(float r, float rCrit, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_mutual_hill_radius")]
    internal static partial int MutualHillRadius(double a1, double a2, double mu1, double mu2, double muCentral, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_mutual_hill_radius_f32")]
    internal static partial int MutualHillRadiusF32(float a1, float a2, float mu1, float mu2, float muCentral, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_linear_collision_time")]
    internal static partial int LinearCollisionTime(in double r1, in double v1, in double r2, in double v2, double radiusSum, double dt, ref nuint outPresent, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_linear_collision_time_f32")]
    internal static partial int LinearCollisionTimeF32(in float r1, in float v1, in float r2, in float v2, float radiusSum, float dt, ref nuint outPresent, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_merge_pair")]
    internal static partial int MergePair(double mu1, in double r1, in double v1, double mu2, in double r2, in double v2, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_merge_pair_f32")]
    internal static partial int MergePairF32(float mu1, in float r1, in float v1, float mu2, in float r2, in float v2, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_suzuki4")]
    internal static partial int Suzuki4(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_suzuki4_f32")]
    internal static partial int Suzuki4F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_suzuki6")]
    internal static partial int Suzuki6(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_suzuki6_f32")]
    internal static partial int Suzuki6F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, float softening, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_moment_of_inertia")]
    internal static partial int MomentOfInertia(in double mu, nuint muLen, in double pos, nuint posLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_moment_of_inertia_f32")]
    internal static partial int MomentOfInertiaF32(in float mu, nuint muLen, in float pos, nuint posLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_moment_of_inertia_rate")]
    internal static partial int MomentOfInertiaRate(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_moment_of_inertia_rate_f32")]
    internal static partial int MomentOfInertiaRateF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_inertia_tensor")]
    internal static partial int InertiaTensor(in double mu, nuint muLen, in double pos, nuint posLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_inertia_tensor_f32")]
    internal static partial int InertiaTensorF32(in float mu, nuint muLen, in float pos, nuint posLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_pair_semi_major_axis")]
    internal static partial int PairSemiMajorAxis(double muPair, in double dr, in double dv, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_pair_semi_major_axis_f32")]
    internal static partial int PairSemiMajorAxisF32(float muPair, in float dr, in float dv, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_pair_eccentricity")]
    internal static partial int PairEccentricity(double muPair, in double dr, in double dv, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_pair_eccentricity_f32")]
    internal static partial int PairEccentricityF32(float muPair, in float dr, in float dv, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_pair_period")]
    internal static partial int MinPairPeriod(in double mu, nuint muLen, in double pos, nuint posLen, in double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_min_pair_period_f32")]
    internal static partial int MinPairPeriodF32(in float mu, nuint muLen, in float pos, nuint posLen, in float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_kepler_drift")]
    internal static partial int KeplerDrift(double gm, in double pos, in double vel, double dt, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_kepler_drift_f32")]
    internal static partial int KeplerDriftF32(float gm, in float pos, in float vel, float dt, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_wisdom_holman")]
    internal static partial int WisdomHolman(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, ref double jpos, nuint jposLen, ref double jvel, nuint jvelLen, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_wisdom_holman_f32")]
    internal static partial int WisdomHolmanF32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, ref float jpos, nuint jposLen, ref float jvel, nuint jvelLen, float dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_kdk_compensated")]
    internal static partial int LeapfrogKdkCompensated(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double acc, nuint accLen, ref double posC, nuint posCLen, ref double velC, nuint velCLen, double softening, double dt, uint steps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_leapfrog_kdk_compensated_f32")]
    internal static partial int LeapfrogKdkCompensatedF32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float acc, nuint accLen, ref float posC, nuint posCLen, ref float velC, nuint velCLen, float softening, float dt, uint steps, ref NativeDetail detail);
}

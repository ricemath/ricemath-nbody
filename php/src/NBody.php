<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h.
declare(strict_types=1);

namespace RiceMath\Nbody;

/** Static methods, one for each function of the C library. */
final class NBody
{
    /** Call rm_nbody_accelerations. */
    public static function accelerations(array $mu, array $pos, float $softening): array
    {
        return Call::run('rm_nbody_accelerations', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['out', 'acc', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening]);
    }

    /** Call rm_nbody_accelerations_f32. */
    public static function accelerationsF32(array $mu, array $pos, float $softening): array
    {
        return Call::run('rm_nbody_accelerations_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['out', 'acc', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening]);
    }

    /** Call rm_nbody_energy. */
    public static function energy(array $mu, array $pos, array $vel, float $softening): float
    {
        return Call::run('rm_nbody_energy', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening]);
    }

    /** Call rm_nbody_energy_f32. */
    public static function energyF32(array $mu, array $pos, array $vel, float $softening): float
    {
        return Call::run('rm_nbody_energy_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening]);
    }

    /** Call rm_nbody_momentum. */
    public static function momentum(array $mu, array $vel): array
    {
        return Call::run('rm_nbody_momentum', 'status', [['in', 'mu', 'double', 1, true], ['in', 'vel', 'double', 3, true], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $vel]);
    }

    /** Call rm_nbody_momentum_f32. */
    public static function momentumF32(array $mu, array $vel): array
    {
        return Call::run('rm_nbody_momentum_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'vel', 'float', 3, true], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $vel]);
    }

    /** Call rm_nbody_angular_momentum. */
    public static function angularMomentum(array $mu, array $pos, array $vel): array
    {
        return Call::run('rm_nbody_angular_momentum', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_angular_momentum_f32. */
    public static function angularMomentumF32(array $mu, array $pos, array $vel): array
    {
        return Call::run('rm_nbody_angular_momentum_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_center_of_mass. */
    public static function centerOfMass(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_center_of_mass', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out_pos', 'double', 3, false], ['out', 'out_vel', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_center_of_mass_f32. */
    public static function centerOfMassF32(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_center_of_mass_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out_pos', 'float', 3, false], ['out', 'out_vel', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_to_center_of_mass_frame. */
    public static function toCenterOfMassFrame(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_center_of_mass_frame', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_to_center_of_mass_frame_f32. */
    public static function toCenterOfMassFrameF32(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_center_of_mass_frame_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_min_free_fall_time. */
    public static function minFreeFallTime(array $mu, array $pos): float
    {
        return Call::run('rm_nbody_min_free_fall_time', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_min_free_fall_time_f32. */
    public static function minFreeFallTimeF32(array $mu, array $pos): float
    {
        return Call::run('rm_nbody_min_free_fall_time_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_min_crossing_time. */
    public static function minCrossingTime(array $pos, array $vel): float
    {
        return Call::run('rm_nbody_min_crossing_time', 'status', [['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos, $vel]);
    }

    /** Call rm_nbody_min_crossing_time_f32. */
    public static function minCrossingTimeF32(array $pos, array $vel): float
    {
        return Call::run('rm_nbody_min_crossing_time_f32', 'status', [['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos, $vel]);
    }

    /** Call rm_nbody_hill_radius. */
    public static function hillRadius(float $a, float $e, float $muBody, float $muCentral): float
    {
        return Call::run('rm_nbody_hill_radius', 'status', [['s', 'a', 'double', 0, false], ['s', 'e', 'double', 0, false], ['s', 'mu_body', 'double', 0, false], ['s', 'mu_central', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $e, $muBody, $muCentral]);
    }

    /** Call rm_nbody_hill_radius_f32. */
    public static function hillRadiusF32(float $a, float $e, float $muBody, float $muCentral): float
    {
        return Call::run('rm_nbody_hill_radius_f32', 'status', [['s', 'a', 'float', 0, false], ['s', 'e', 'float', 0, false], ['s', 'mu_body', 'float', 0, false], ['s', 'mu_central', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $e, $muBody, $muCentral]);
    }

    /** Call rm_nbody_virial_ratio. */
    public static function virialRatio(array $mu, array $pos, array $vel, float $softening): float
    {
        return Call::run('rm_nbody_virial_ratio', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening]);
    }

    /** Call rm_nbody_virial_ratio_f32. */
    public static function virialRatioF32(array $mu, array $pos, array $vel, float $softening): float
    {
        return Call::run('rm_nbody_virial_ratio_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening]);
    }

    /** Call rm_nbody_leapfrog_kdk. */
    public static function leapfrogKdk(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_kdk', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_leapfrog_dkd. */
    public static function leapfrogDkd(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_dkd', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_yoshida4. */
    public static function yoshida4(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_yoshida4', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_yoshida6. */
    public static function yoshida6(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_yoshida6', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_triple_jump6. */
    public static function tripleJump6(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_triple_jump6', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_triple_jump8. */
    public static function tripleJump8(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_triple_jump8', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_to_jacobi. */
    public static function toJacobi(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_jacobi', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out_pos', 'double', 3, true], ['out', 'out_vel', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_from_jacobi. */
    public static function fromJacobi(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_from_jacobi', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out_pos', 'double', 3, true], ['out', 'out_vel', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_closest_pair. */
    public static function closestPair(array $pos): Result
    {
        return Call::run('rm_nbody_closest_pair', 'status', [['in', 'pos', 'double', 3, true], ['out', 'out_i', 'size_t', 1, false], ['out', 'out_j', 'size_t', 1, false], ['out', 'out_distance', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos]);
    }

    /** Call rm_nbody_linear_closest_approach. */
    public static function linearClosestApproach(array $r1, array $v1, array $r2, array $v2, float $dt): array
    {
        return Call::run('rm_nbody_linear_closest_approach', 'status', [['vec', 'r1', 'double', 0, false], ['vec', 'v1', 'double', 0, false], ['vec', 'r2', 'double', 0, false], ['vec', 'v2', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['out', 'out', 'double', 2, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r1, $v1, $r2, $v2, $dt]);
    }

    /** Call rm_nbody_leapfrog_kdk_f32. */
    public static function leapfrogKdkF32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_kdk_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_leapfrog_dkd_f32. */
    public static function leapfrogDkdF32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_dkd_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_yoshida4_f32. */
    public static function yoshida4F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_yoshida4_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_yoshida6_f32. */
    public static function yoshida6F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_yoshida6_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_triple_jump6_f32. */
    public static function tripleJump6F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_triple_jump6_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_triple_jump8_f32. */
    public static function tripleJump8F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_triple_jump8_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_to_jacobi_f32. */
    public static function toJacobiF32(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_jacobi_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out_pos', 'float', 3, true], ['out', 'out_vel', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_from_jacobi_f32. */
    public static function fromJacobiF32(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_from_jacobi_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out_pos', 'float', 3, true], ['out', 'out_vel', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_closest_pair_f32. */
    public static function closestPairF32(array $pos): Result
    {
        return Call::run('rm_nbody_closest_pair_f32', 'status', [['in', 'pos', 'float', 3, true], ['out', 'out_i', 'size_t', 1, false], ['out', 'out_j', 'size_t', 1, false], ['out', 'out_distance', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos]);
    }

    /** Call rm_nbody_linear_closest_approach_f32. */
    public static function linearClosestApproachF32(array $r1, array $v1, array $r2, array $v2, float $dt): array
    {
        return Call::run('rm_nbody_linear_closest_approach_f32', 'status', [['vec', 'r1', 'float', 0, false], ['vec', 'v1', 'float', 0, false], ['vec', 'r2', 'float', 0, false], ['vec', 'v2', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['out', 'out', 'float', 2, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r1, $v1, $r2, $v2, $dt]);
    }

    /** Call rm_nbody_add. */
    public static function add(array $a, array $b): array
    {
        return Call::run('rm_nbody_add', 'status', [['vec', 'a', 'double', 0, false], ['vec', 'b', 'double', 0, false], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_add_f32. */
    public static function addF32(array $a, array $b): array
    {
        return Call::run('rm_nbody_add_f32', 'status', [['vec', 'a', 'float', 0, false], ['vec', 'b', 'float', 0, false], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_sub. */
    public static function sub(array $a, array $b): array
    {
        return Call::run('rm_nbody_sub', 'status', [['vec', 'a', 'double', 0, false], ['vec', 'b', 'double', 0, false], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_sub_f32. */
    public static function subF32(array $a, array $b): array
    {
        return Call::run('rm_nbody_sub_f32', 'status', [['vec', 'a', 'float', 0, false], ['vec', 'b', 'float', 0, false], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_scale. */
    public static function scale(float $s, array $a): array
    {
        return Call::run('rm_nbody_scale', 'status', [['s', 's', 'double', 0, false], ['vec', 'a', 'double', 0, false], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$s, $a]);
    }

    /** Call rm_nbody_scale_f32. */
    public static function scaleF32(float $s, array $a): array
    {
        return Call::run('rm_nbody_scale_f32', 'status', [['s', 's', 'float', 0, false], ['vec', 'a', 'float', 0, false], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$s, $a]);
    }

    /** Call rm_nbody_dot. */
    public static function dot(array $a, array $b): float
    {
        return Call::run('rm_nbody_dot', 'status', [['vec', 'a', 'double', 0, false], ['vec', 'b', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_dot_f32. */
    public static function dotF32(array $a, array $b): float
    {
        return Call::run('rm_nbody_dot_f32', 'status', [['vec', 'a', 'float', 0, false], ['vec', 'b', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_cross. */
    public static function cross(array $a, array $b): array
    {
        return Call::run('rm_nbody_cross', 'status', [['vec', 'a', 'double', 0, false], ['vec', 'b', 'double', 0, false], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_cross_f32. */
    public static function crossF32(array $a, array $b): array
    {
        return Call::run('rm_nbody_cross_f32', 'status', [['vec', 'a', 'float', 0, false], ['vec', 'b', 'float', 0, false], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $b]);
    }

    /** Call rm_nbody_norm. */
    public static function norm(array $a): float
    {
        return Call::run('rm_nbody_norm', 'status', [['vec', 'a', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a]);
    }

    /** Call rm_nbody_norm_f32. */
    public static function normF32(array $a): float
    {
        return Call::run('rm_nbody_norm_f32', 'status', [['vec', 'a', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a]);
    }

    /** Call rm_nbody_kick. */
    public static function kick(array $vel, array $acc, float $h): array
    {
        return Call::run('rm_nbody_kick', 'status', [['io', 'vel', 'double', 3, true], ['in', 'acc', 'double', 3, true], ['s', 'h', 'double', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$vel, $acc, $h]);
    }

    /** Call rm_nbody_kick_f32. */
    public static function kickF32(array $vel, array $acc, float $h): array
    {
        return Call::run('rm_nbody_kick_f32', 'status', [['io', 'vel', 'float', 3, true], ['in', 'acc', 'float', 3, true], ['s', 'h', 'float', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$vel, $acc, $h]);
    }

    /** Call rm_nbody_drift. */
    public static function drift(array $pos, array $vel, float $h): array
    {
        return Call::run('rm_nbody_drift', 'status', [['io', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['s', 'h', 'double', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos, $vel, $h]);
    }

    /** Call rm_nbody_drift_f32. */
    public static function driftF32(array $pos, array $vel, float $h): array
    {
        return Call::run('rm_nbody_drift_f32', 'status', [['io', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['s', 'h', 'float', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$pos, $vel, $h]);
    }

    /** Call rm_nbody_changeover_weight. */
    public static function changeoverWeight(float $r, float $rCrit): float
    {
        return Call::run('rm_nbody_changeover_weight', 'status', [['s', 'r', 'double', 0, false], ['s', 'r_crit', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_f32. */
    public static function changeoverWeightF32(float $r, float $rCrit): float
    {
        return Call::run('rm_nbody_changeover_weight_f32', 'status', [['s', 'r', 'float', 0, false], ['s', 'r_crit', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_derivative. */
    public static function changeoverWeightDerivative(float $r, float $rCrit): float
    {
        return Call::run('rm_nbody_changeover_weight_derivative', 'status', [['s', 'r', 'double', 0, false], ['s', 'r_crit', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_derivative_f32. */
    public static function changeoverWeightDerivativeF32(float $r, float $rCrit): float
    {
        return Call::run('rm_nbody_changeover_weight_derivative_f32', 'status', [['s', 'r', 'float', 0, false], ['s', 'r_crit', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_mutual_hill_radius. */
    public static function mutualHillRadius(float $a1, float $a2, float $mu1, float $mu2, float $muCentral): float
    {
        return Call::run('rm_nbody_mutual_hill_radius', 'status', [['s', 'a1', 'double', 0, false], ['s', 'a2', 'double', 0, false], ['s', 'mu1', 'double', 0, false], ['s', 'mu2', 'double', 0, false], ['s', 'mu_central', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a1, $a2, $mu1, $mu2, $muCentral]);
    }

    /** Call rm_nbody_mutual_hill_radius_f32. */
    public static function mutualHillRadiusF32(float $a1, float $a2, float $mu1, float $mu2, float $muCentral): float
    {
        return Call::run('rm_nbody_mutual_hill_radius_f32', 'status', [['s', 'a1', 'float', 0, false], ['s', 'a2', 'float', 0, false], ['s', 'mu1', 'float', 0, false], ['s', 'mu2', 'float', 0, false], ['s', 'mu_central', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a1, $a2, $mu1, $mu2, $muCentral]);
    }

    /** Call rm_nbody_linear_collision_time. */
    public static function linearCollisionTime(array $r1, array $v1, array $r2, array $v2, float $radiusSum, float $dt): Result
    {
        return Call::run('rm_nbody_linear_collision_time', 'status', [['vec', 'r1', 'double', 0, false], ['vec', 'v1', 'double', 0, false], ['vec', 'r2', 'double', 0, false], ['vec', 'v2', 'double', 0, false], ['s', 'radius_sum', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['out', 'out_present', 'size_t', 1, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r1, $v1, $r2, $v2, $radiusSum, $dt]);
    }

    /** Call rm_nbody_linear_collision_time_f32. */
    public static function linearCollisionTimeF32(array $r1, array $v1, array $r2, array $v2, float $radiusSum, float $dt): Result
    {
        return Call::run('rm_nbody_linear_collision_time_f32', 'status', [['vec', 'r1', 'float', 0, false], ['vec', 'v1', 'float', 0, false], ['vec', 'r2', 'float', 0, false], ['vec', 'v2', 'float', 0, false], ['s', 'radius_sum', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['out', 'out_present', 'size_t', 1, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r1, $v1, $r2, $v2, $radiusSum, $dt]);
    }

    /** Call rm_nbody_merge_pair. */
    public static function mergePair(float $mu1, array $r1, array $v1, float $mu2, array $r2, array $v2): array
    {
        return Call::run('rm_nbody_merge_pair', 'status', [['s', 'mu1', 'double', 0, false], ['vec', 'r1', 'double', 0, false], ['vec', 'v1', 'double', 0, false], ['s', 'mu2', 'double', 0, false], ['vec', 'r2', 'double', 0, false], ['vec', 'v2', 'double', 0, false], ['out', 'out', 'double', 7, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu1, $r1, $v1, $mu2, $r2, $v2]);
    }

    /** Call rm_nbody_merge_pair_f32. */
    public static function mergePairF32(float $mu1, array $r1, array $v1, float $mu2, array $r2, array $v2): array
    {
        return Call::run('rm_nbody_merge_pair_f32', 'status', [['s', 'mu1', 'float', 0, false], ['vec', 'r1', 'float', 0, false], ['vec', 'v1', 'float', 0, false], ['s', 'mu2', 'float', 0, false], ['vec', 'r2', 'float', 0, false], ['vec', 'v2', 'float', 0, false], ['out', 'out', 'float', 7, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu1, $r1, $v1, $mu2, $r2, $v2]);
    }

    /** Call rm_nbody_suzuki4. */
    public static function suzuki4(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_suzuki4', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_suzuki4_f32. */
    public static function suzuki4F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_suzuki4_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_suzuki6. */
    public static function suzuki6(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_suzuki6', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_suzuki6_f32. */
    public static function suzuki6F32(array $mu, array $pos, array $vel, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_suzuki6_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_error_kind. */
    public static function errorKind(int $code): int
    {
        return Call::run('rm_nbody_error_kind', 'direct', [['s', 'code', 'int32_t', 0, false]], [$code]);
    }

    /** Call rm_nbody_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        return Call::run('rm_nbody_error_kind_name', 'string', [['s', 'code', 'int32_t', 0, false]], [$code]);
    }

    /** Call rm_nbody_version. */
    public static function version(): string
    {
        return Call::run('rm_nbody_version', 'string', [], []);
    }

    /** Call rm_nbody_moment_of_inertia. */
    public static function momentOfInertia(array $mu, array $pos): float
    {
        return Call::run('rm_nbody_moment_of_inertia', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_moment_of_inertia_f32. */
    public static function momentOfInertiaF32(array $mu, array $pos): float
    {
        return Call::run('rm_nbody_moment_of_inertia_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_moment_of_inertia_rate. */
    public static function momentOfInertiaRate(array $mu, array $pos, array $vel): float
    {
        return Call::run('rm_nbody_moment_of_inertia_rate', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_moment_of_inertia_rate_f32. */
    public static function momentOfInertiaRateF32(array $mu, array $pos, array $vel): float
    {
        return Call::run('rm_nbody_moment_of_inertia_rate_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_inertia_tensor. */
    public static function inertiaTensor(array $mu, array $pos): array
    {
        return Call::run('rm_nbody_inertia_tensor', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['out', 'out', 'double', 9, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_inertia_tensor_f32. */
    public static function inertiaTensorF32(array $mu, array $pos): array
    {
        return Call::run('rm_nbody_inertia_tensor_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['out', 'out', 'float', 9, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos]);
    }

    /** Call rm_nbody_pair_semi_major_axis. */
    public static function pairSemiMajorAxis(float $muPair, array $dr, array $dv): float
    {
        return Call::run('rm_nbody_pair_semi_major_axis', 'status', [['s', 'mu_pair', 'double', 0, false], ['vec', 'dr', 'double', 0, false], ['vec', 'dv', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$muPair, $dr, $dv]);
    }

    /** Call rm_nbody_pair_semi_major_axis_f32. */
    public static function pairSemiMajorAxisF32(float $muPair, array $dr, array $dv): float
    {
        return Call::run('rm_nbody_pair_semi_major_axis_f32', 'status', [['s', 'mu_pair', 'float', 0, false], ['vec', 'dr', 'float', 0, false], ['vec', 'dv', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$muPair, $dr, $dv]);
    }

    /** Call rm_nbody_pair_eccentricity. */
    public static function pairEccentricity(float $muPair, array $dr, array $dv): float
    {
        return Call::run('rm_nbody_pair_eccentricity', 'status', [['s', 'mu_pair', 'double', 0, false], ['vec', 'dr', 'double', 0, false], ['vec', 'dv', 'double', 0, false], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$muPair, $dr, $dv]);
    }

    /** Call rm_nbody_pair_eccentricity_f32. */
    public static function pairEccentricityF32(float $muPair, array $dr, array $dv): float
    {
        return Call::run('rm_nbody_pair_eccentricity_f32', 'status', [['s', 'mu_pair', 'float', 0, false], ['vec', 'dr', 'float', 0, false], ['vec', 'dv', 'float', 0, false], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$muPair, $dr, $dv]);
    }

    /** Call rm_nbody_min_pair_period. */
    public static function minPairPeriod(array $mu, array $pos, array $vel): float
    {
        return Call::run('rm_nbody_min_pair_period', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['in', 'vel', 'double', 3, true], ['out', 'out', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_min_pair_period_f32. */
    public static function minPairPeriodF32(array $mu, array $pos, array $vel): float
    {
        return Call::run('rm_nbody_min_pair_period_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['in', 'vel', 'float', 3, true], ['out', 'out', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_kepler_drift. */
    public static function keplerDrift(float $gm, array $pos, array $vel, float $dt): array
    {
        return Call::run('rm_nbody_kepler_drift', 'status', [['s', 'gm', 'double', 0, false], ['vec', 'pos', 'double', 0, false], ['vec', 'vel', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['out', 'out', 'double', 6, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$gm, $pos, $vel, $dt]);
    }

    /** Call rm_nbody_kepler_drift_f32. */
    public static function keplerDriftF32(float $gm, array $pos, array $vel, float $dt): array
    {
        return Call::run('rm_nbody_kepler_drift_f32', 'status', [['s', 'gm', 'float', 0, false], ['vec', 'pos', 'float', 0, false], ['vec', 'vel', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['out', 'out', 'float', 6, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$gm, $pos, $vel, $dt]);
    }

    /** Call rm_nbody_wisdom_holman. */
    public static function wisdomHolman(array $mu, array $pos, array $vel, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_wisdom_holman', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['work', 'jpos', 'double', 3, true], ['work', 'jvel', 'double', 3, true], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $dt, $steps]);
    }

    /** Call rm_nbody_wisdom_holman_f32. */
    public static function wisdomHolmanF32(array $mu, array $pos, array $vel, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_wisdom_holman_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['work', 'jpos', 'float', 3, true], ['work', 'jvel', 'float', 3, true], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $dt, $steps]);
    }

    /** Call rm_nbody_leapfrog_kdk_compensated. */
    public static function leapfrogKdkCompensated(array $mu, array $pos, array $vel, array $posC, array $velC, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_kdk_compensated', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['work', 'acc', 'double', 3, true], ['io', 'pos_c', 'double', 3, true], ['io', 'vel_c', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $posC, $velC, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_leapfrog_kdk_compensated_f32. */
    public static function leapfrogKdkCompensatedF32(array $mu, array $pos, array $vel, array $posC, array $velC, float $softening, float $dt, int $steps): Result
    {
        return Call::run('rm_nbody_leapfrog_kdk_compensated_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['work', 'acc', 'float', 3, true], ['io', 'pos_c', 'float', 3, true], ['io', 'vel_c', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $posC, $velC, $softening, $dt, $steps]);
    }

    /** Call rm_nbody_hybrid_c99. */
    public static function hybridC99(array $mu, array $pos, array $vel, array $rCrit, float $dt, int $steps, int $substeps): Result
    {
        return Call::run('rm_nbody_hybrid_c99', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['in', 'r_crit', 'double', 1, true], ['work', 'q', 'double', 3, true], ['work', 'v', 'double', 3, true], ['work', 'close', 'uint8_t', 1, true], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['s', 'substeps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $rCrit, $dt, $steps, $substeps]);
    }

    /** Call rm_nbody_hybrid_c99_f32. */
    public static function hybridC99F32(array $mu, array $pos, array $vel, array $rCrit, float $dt, int $steps, int $substeps): Result
    {
        return Call::run('rm_nbody_hybrid_c99_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['in', 'r_crit', 'float', 1, true], ['work', 'q', 'float', 3, true], ['work', 'v', 'float', 3, true], ['work', 'close', 'uint8_t', 1, true], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['s', 'substeps', 'uint32_t', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $rCrit, $dt, $steps, $substeps]);
    }

    /** Call rm_nbody_hybrid_dll98. */
    public static function hybridDll98(array $mu, array $pos, array $vel, array $rCrit, float $dt, int $steps, int $levels, int $substeps, float $ratio): Result
    {
        return Call::run('rm_nbody_hybrid_dll98', 'status', [['in', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['in', 'r_crit', 'double', 1, true], ['work', 'q', 'double', 3, true], ['work', 'v', 'double', 3, true], ['work', 'close', 'uint8_t', 1, true], ['s', 'dt', 'double', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['s', 'levels', 'uint8_t', 0, false], ['s', 'substeps', 'uint8_t', 0, false], ['s', 'ratio', 'double', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $rCrit, $dt, $steps, $levels, $substeps, $ratio]);
    }

    /** Call rm_nbody_hybrid_dll98_f32. */
    public static function hybridDll98F32(array $mu, array $pos, array $vel, array $rCrit, float $dt, int $steps, int $levels, int $substeps, float $ratio): Result
    {
        return Call::run('rm_nbody_hybrid_dll98_f32', 'status', [['in', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['in', 'r_crit', 'float', 1, true], ['work', 'q', 'float', 3, true], ['work', 'v', 'float', 3, true], ['work', 'close', 'uint8_t', 1, true], ['s', 'dt', 'float', 0, false], ['s', 'steps', 'uint32_t', 0, false], ['s', 'levels', 'uint8_t', 0, false], ['s', 'substeps', 'uint8_t', 0, false], ['s', 'ratio', 'float', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel, $rCrit, $dt, $steps, $levels, $substeps, $ratio]);
    }

    /** Call rm_nbody_note_text. */
    public static function noteText(int $note): string
    {
        return Call::run('rm_nbody_note_text', 'string', [['s', 'note', 'int32_t', 0, false]], [$note]);
    }

    /** Call rm_nbody_hill_radius_u. */
    public static function hillRadiusU(Measured $a, Measured $e, Measured $muBody, Measured $muCentral): Measured
    {
        return Call::run('rm_nbody_hill_radius_u', 'status', [['m', 'a', 'rm_measured', 0, false], ['m', 'e', 'rm_measured', 0, false], ['m', 'mu_body', 'rm_measured', 0, false], ['m', 'mu_central', 'rm_measured', 0, false], ['M', 'out', 'rm_measured_out', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $e, $muBody, $muCentral]);
    }

    /** Call rm_nbody_hill_radius_propagate. */
    public static function hillRadiusPropagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_hill_radius_propagate', 'status', [['arr', 'value', 'double', 0, false], ['arr', 'std_dev', 'double', 0, false], ['corr', 'corr', 'double', 0, false], ['out', 'out_value', 'double', 1, false], ['out', 'out_std_dev', 'double', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_hill_radius_f32_u. */
    public static function hillRadiusF32U(Measured $a, Measured $e, Measured $muBody, Measured $muCentral): Measured
    {
        return Call::run('rm_nbody_hill_radius_f32_u', 'status', [['m', 'a', 'rm_measured_f32', 0, false], ['m', 'e', 'rm_measured_f32', 0, false], ['m', 'mu_body', 'rm_measured_f32', 0, false], ['m', 'mu_central', 'rm_measured_f32', 0, false], ['M', 'out', 'rm_measured_out_f32', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a, $e, $muBody, $muCentral]);
    }

    /** Call rm_nbody_hill_radius_f32_propagate. */
    public static function hillRadiusF32Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_hill_radius_f32_propagate', 'status', [['arr', 'value', 'float', 0, false], ['arr', 'std_dev', 'float', 0, false], ['corr', 'corr', 'float', 0, false], ['out', 'out_value', 'float', 1, false], ['out', 'out_std_dev', 'float', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_changeover_weight_u. */
    public static function changeoverWeightU(Measured $r, Measured $rCrit): Measured
    {
        return Call::run('rm_nbody_changeover_weight_u', 'status', [['m', 'r', 'rm_measured', 0, false], ['m', 'r_crit', 'rm_measured', 0, false], ['M', 'out', 'rm_measured_out', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_propagate. */
    public static function changeoverWeightPropagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_changeover_weight_propagate', 'status', [['arr', 'value', 'double', 0, false], ['arr', 'std_dev', 'double', 0, false], ['corr', 'corr', 'double', 0, false], ['out', 'out_value', 'double', 1, false], ['out', 'out_std_dev', 'double', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_changeover_weight_f32_u. */
    public static function changeoverWeightF32U(Measured $r, Measured $rCrit): Measured
    {
        return Call::run('rm_nbody_changeover_weight_f32_u', 'status', [['m', 'r', 'rm_measured_f32', 0, false], ['m', 'r_crit', 'rm_measured_f32', 0, false], ['M', 'out', 'rm_measured_out_f32', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_f32_propagate. */
    public static function changeoverWeightF32Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_changeover_weight_f32_propagate', 'status', [['arr', 'value', 'float', 0, false], ['arr', 'std_dev', 'float', 0, false], ['corr', 'corr', 'float', 0, false], ['out', 'out_value', 'float', 1, false], ['out', 'out_std_dev', 'float', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_changeover_weight_derivative_u. */
    public static function changeoverWeightDerivativeU(Measured $r, Measured $rCrit): Measured
    {
        return Call::run('rm_nbody_changeover_weight_derivative_u', 'status', [['m', 'r', 'rm_measured', 0, false], ['m', 'r_crit', 'rm_measured', 0, false], ['M', 'out', 'rm_measured_out', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_derivative_propagate. */
    public static function changeoverWeightDerivativePropagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_changeover_weight_derivative_propagate', 'status', [['arr', 'value', 'double', 0, false], ['arr', 'std_dev', 'double', 0, false], ['corr', 'corr', 'double', 0, false], ['out', 'out_value', 'double', 1, false], ['out', 'out_std_dev', 'double', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_changeover_weight_derivative_f32_u. */
    public static function changeoverWeightDerivativeF32U(Measured $r, Measured $rCrit): Measured
    {
        return Call::run('rm_nbody_changeover_weight_derivative_f32_u', 'status', [['m', 'r', 'rm_measured_f32', 0, false], ['m', 'r_crit', 'rm_measured_f32', 0, false], ['M', 'out', 'rm_measured_out_f32', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$r, $rCrit]);
    }

    /** Call rm_nbody_changeover_weight_derivative_f32_propagate. */
    public static function changeoverWeightDerivativeF32Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_changeover_weight_derivative_f32_propagate', 'status', [['arr', 'value', 'float', 0, false], ['arr', 'std_dev', 'float', 0, false], ['corr', 'corr', 'float', 0, false], ['out', 'out_value', 'float', 1, false], ['out', 'out_std_dev', 'float', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_mutual_hill_radius_u. */
    public static function mutualHillRadiusU(Measured $a1, Measured $a2, Measured $mu1, Measured $mu2, Measured $muCentral): Measured
    {
        return Call::run('rm_nbody_mutual_hill_radius_u', 'status', [['m', 'a1', 'rm_measured', 0, false], ['m', 'a2', 'rm_measured', 0, false], ['m', 'mu1', 'rm_measured', 0, false], ['m', 'mu2', 'rm_measured', 0, false], ['m', 'mu_central', 'rm_measured', 0, false], ['M', 'out', 'rm_measured_out', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a1, $a2, $mu1, $mu2, $muCentral]);
    }

    /** Call rm_nbody_mutual_hill_radius_propagate. */
    public static function mutualHillRadiusPropagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_mutual_hill_radius_propagate', 'status', [['arr', 'value', 'double', 0, false], ['arr', 'std_dev', 'double', 0, false], ['corr', 'corr', 'double', 0, false], ['out', 'out_value', 'double', 1, false], ['out', 'out_std_dev', 'double', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'double', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_mutual_hill_radius_f32_u. */
    public static function mutualHillRadiusF32U(Measured $a1, Measured $a2, Measured $mu1, Measured $mu2, Measured $muCentral): Measured
    {
        return Call::run('rm_nbody_mutual_hill_radius_f32_u', 'status', [['m', 'a1', 'rm_measured_f32', 0, false], ['m', 'a2', 'rm_measured_f32', 0, false], ['m', 'mu1', 'rm_measured_f32', 0, false], ['m', 'mu2', 'rm_measured_f32', 0, false], ['m', 'mu_central', 'rm_measured_f32', 0, false], ['M', 'out', 'rm_measured_out_f32', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$a1, $a2, $mu1, $mu2, $muCentral]);
    }

    /** Call rm_nbody_mutual_hill_radius_f32_propagate. */
    public static function mutualHillRadiusF32Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_mutual_hill_radius_f32_propagate', 'status', [['arr', 'value', 'float', 0, false], ['arr', 'std_dev', 'float', 0, false], ['corr', 'corr', 'float', 0, false], ['out', 'out_value', 'float', 1, false], ['out', 'out_std_dev', 'float', 1, false], ['out', 'out_note', 'int32_t', 1, false], ['og', 'out_grad', 'float', 1, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_henon_units_hm86_u. */
    public static function henonUnitsHm86U(Measured $totalMass, Measured $virialRadius, Measured $g): Result
    {
        return Call::run('rm_nbody_henon_units_hm86_u', 'status', [['m', 'total_mass', 'rm_measured', 0, false], ['m', 'virial_radius', 'rm_measured', 0, false], ['m', 'g', 'rm_measured', 0, false], ['U', 'out', 'rm_nbody_unit_system_out', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$totalMass, $virialRadius, $g]);
    }

    /** Call rm_nbody_henon_units_hm86_propagate. */
    public static function henonUnitsHm86Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_henon_units_hm86_propagate', 'status', [['arr', 'value', 'double', 0, false], ['arr', 'std_dev', 'double', 0, false], ['corr', 'corr', 'double', 0, false], ['out', 'out_value', 'double', 3, false], ['out', 'out_std_dev', 'double', 3, false], ['out', 'out_note', 'int32_t', 3, false], ['og', 'out_grad', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_henon_units_hm86_f32_u. */
    public static function henonUnitsHm86F32U(Measured $totalMass, Measured $virialRadius, Measured $g): Result
    {
        return Call::run('rm_nbody_henon_units_hm86_f32_u', 'status', [['m', 'total_mass', 'rm_measured_f32', 0, false], ['m', 'virial_radius', 'rm_measured_f32', 0, false], ['m', 'g', 'rm_measured_f32', 0, false], ['U', 'out', 'rm_nbody_unit_system_out_f32', 0, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$totalMass, $virialRadius, $g]);
    }

    /** Call rm_nbody_henon_units_hm86_f32_propagate. */
    public static function henonUnitsHm86F32Propagate(array $value, array $stdDev, ?array $corr = null): Result
    {
        return Call::run('rm_nbody_henon_units_hm86_f32_propagate', 'status', [['arr', 'value', 'float', 0, false], ['arr', 'std_dev', 'float', 0, false], ['corr', 'corr', 'float', 0, false], ['out', 'out_value', 'float', 3, false], ['out', 'out_std_dev', 'float', 3, false], ['out', 'out_note', 'int32_t', 3, false], ['og', 'out_grad', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$value, $stdDev, $corr]);
    }

    /** Call rm_nbody_tree_node_size. */
    public static function treeNodeSize(): int
    {
        return Call::run('rm_nbody_tree_node_size', 'direct', [], []);
    }

    /** Call rm_nbody_tree_node_size_f32. */
    public static function treeNodeSizeF32(): int
    {
        return Call::run('rm_nbody_tree_node_size_f32', 'direct', [], []);
    }

    /** Call rm_nbody_tree_node_align. */
    public static function treeNodeAlign(): int
    {
        return Call::run('rm_nbody_tree_node_align', 'direct', [], []);
    }

    /** Call rm_nbody_tree_node_align_f32. */
    public static function treeNodeAlignF32(): int
    {
        return Call::run('rm_nbody_tree_node_align_f32', 'direct', [], []);
    }

    /** Call rm_nbody_accelerations_tiled_nhp07. */
    public static function accelerationsTiledNhp07(array $mu, array $pos, float $softening, int $tile): array
    {
        return Call::run('rm_nbody_accelerations_tiled_nhp07', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'tile', 'size_t', 0, false], ['out', 'acc', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening, $tile]);
    }

    /** Call rm_nbody_accelerations_tiled_nhp07_f32. */
    public static function accelerationsTiledNhp07F32(array $mu, array $pos, float $softening, int $tile): array
    {
        return Call::run('rm_nbody_accelerations_tiled_nhp07_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'tile', 'size_t', 0, false], ['out', 'acc', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening, $tile]);
    }

    /** Call rm_nbody_accelerations_tree_bh86. */
    public static function accelerationsTreeBh86(array $mu, array $pos, float $softening, float $theta): array
    {
        return Call::run('rm_nbody_accelerations_tree_bh86', 'status', [['in', 'mu', 'double', 1, true], ['in', 'pos', 'double', 3, true], ['s', 'softening', 'double', 0, false], ['s', 'theta', 'double', 0, false], ['nodes', 'nodes', 'double', 0, false], ['order', 'order', 'size_t', 0, false], ['out', 'acc', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening, $theta]);
    }

    /** Call rm_nbody_accelerations_tree_bh86_f32. */
    public static function accelerationsTreeBh86F32(array $mu, array $pos, float $softening, float $theta): array
    {
        return Call::run('rm_nbody_accelerations_tree_bh86_f32', 'status', [['in', 'mu', 'float', 1, true], ['in', 'pos', 'float', 3, true], ['s', 'softening', 'float', 0, false], ['s', 'theta', 'float', 0, false], ['nodes', 'nodes', 'float', 0, false], ['order', 'order', 'size_t', 0, false], ['out', 'acc', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $softening, $theta]);
    }

    /** Call rm_nbody_henon_units_hm86. */
    public static function henonUnitsHm86(float $totalMass, float $virialRadius, float $g): array
    {
        return Call::run('rm_nbody_henon_units_hm86', 'status', [['s', 'total_mass', 'double', 0, false], ['s', 'virial_radius', 'double', 0, false], ['s', 'g', 'double', 0, false], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$totalMass, $virialRadius, $g]);
    }

    /** Call rm_nbody_henon_units_hm86_f32. */
    public static function henonUnitsHm86F32(float $totalMass, float $virialRadius, float $g): array
    {
        return Call::run('rm_nbody_henon_units_hm86_f32', 'status', [['s', 'total_mass', 'float', 0, false], ['s', 'virial_radius', 'float', 0, false], ['s', 'g', 'float', 0, false], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$totalMass, $virialRadius, $g]);
    }

    /** Call rm_nbody_to_henon_hm86. */
    public static function toHenonHm86(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_henon_hm86', 'status', [['io', 'mu', 'double', 1, true], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['out', 'out', 'double', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_to_henon_hm86_f32. */
    public static function toHenonHm86F32(array $mu, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_henon_hm86_f32', 'status', [['io', 'mu', 'float', 1, true], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['out', 'out', 'float', 3, false], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$mu, $pos, $vel]);
    }

    /** Call rm_nbody_to_physical. */
    public static function toPhysical(float $length, float $mass, float $time, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_physical', 'status', [['s', 'length', 'double', 0, false], ['s', 'mass', 'double', 0, false], ['s', 'time', 'double', 0, false], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$length, $mass, $time, $pos, $vel]);
    }

    /** Call rm_nbody_to_physical_f32. */
    public static function toPhysicalF32(float $length, float $mass, float $time, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_to_physical_f32', 'status', [['s', 'length', 'float', 0, false], ['s', 'mass', 'float', 0, false], ['s', 'time', 'float', 0, false], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$length, $mass, $time, $pos, $vel]);
    }

    /** Call rm_nbody_from_physical. */
    public static function fromPhysical(float $length, float $mass, float $time, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_from_physical', 'status', [['s', 'length', 'double', 0, false], ['s', 'mass', 'double', 0, false], ['s', 'time', 'double', 0, false], ['io', 'pos', 'double', 3, true], ['io', 'vel', 'double', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$length, $mass, $time, $pos, $vel]);
    }

    /** Call rm_nbody_from_physical_f32. */
    public static function fromPhysicalF32(float $length, float $mass, float $time, array $pos, array $vel): Result
    {
        return Call::run('rm_nbody_from_physical_f32', 'status', [['s', 'length', 'float', 0, false], ['s', 'mass', 'float', 0, false], ['s', 'time', 'float', 0, false], ['io', 'pos', 'float', 3, true], ['io', 'vel', 'float', 3, true], ['d', 'detail', 'rm_nbody_error_detail', 0, false]], [$length, $mass, $time, $pos, $vel]);
    }
}

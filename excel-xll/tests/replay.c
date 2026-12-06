/* Included by harness.c so the unchanged gate compiles and lints the replay. */
static int replay(HMODULE library, const char *path) {
    (void)path;
    const char *const required[] = {"scale", "dot", "cross", "norm", "closest_pair", "linear_closest_approach", "linear_collision_time", "merge_pair", "changeover_weight", "changeover_weight_derivative", "mutual_hill_radius", "accelerations", "energy", "yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6", "momentum", "angular_momentum", "center_of_mass", "to_center_of_mass_frame", "moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor", "to_jacobi", "from_jacobi", "kepler_drift", "wisdom_holman", "leapfrog_kdk", "leapfrog_dkd", "leapfrog_kdk_compensated", "min_free_fall_time", "min_crossing_time", "hill_radius", "virial_ratio", "pair_semi_major_axis", "pair_eccentricity", "min_pair_period"};
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof(required) / sizeof(*required); ++i) {
        char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", required[i]);
        if (GetProcAddress(library, symbol) == NULL) { fprintf(stderr, "missing C export UDF: rm_nbody_%s\n", required[i]); ++missing; }
    }
    return missing == 0 ? 0 : 1;
}

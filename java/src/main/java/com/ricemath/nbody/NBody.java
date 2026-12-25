package com.ricemath.nbody;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;

/**
 * Functions of the ricemath-nbody C library, called with the Foreign Function and Memory API.
 *
 * <p>Arrays are flat: three values (x, y, z) for each body, except {@code mu} with one value for each
 * body. Each call uses a confined arena and keeps no memory after it returns.
 */
public final class NBody {
    private NBody() {
    }

    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Calls the C function {@code rm_nbody_accelerations} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param softening the input softening; see the README for units
     * @return acceleration in L/t^2, three values per body
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] accelerations(double[] mu, double[] pos, double softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations", muS, Long.valueOf(muN), posS, Long.valueOf(posN), Double.valueOf(softening), accS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return Native.readD(accS, 3 * muN);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_accelerations_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param softening the input softening; see the README for units
     * @return acceleration in L/t^2, three values per body
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] accelerations(float[] mu, float[] pos, float softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), Float.valueOf(softening), accS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return Native.readF(accS, 3 * muN);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_energy} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double energy(double[] mu, double[] pos, double[] vel, double softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_energy", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), Double.valueOf(softening), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_energy_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float energy(float[] mu, float[] pos, float[] vel, float softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_energy_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), Float.valueOf(softening), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_momentum} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] momentum(double[] mu, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_momentum", muS, Long.valueOf(muN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_momentum_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] momentum(float[] mu, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_momentum_f32", muS, Long.valueOf(muN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_angular_momentum} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] angularMomentum(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_angular_momentum", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_angular_momentum_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] angularMomentum(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_angular_momentum_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_center_of_mass} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static CenterOfMass centerOfMass(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, 3, 1, false);
            MemorySegment outVelS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_center_of_mass", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, outVelS, detail);
            Native.check(code, detail);
            return new CenterOfMass(Native.readD(outPosS, 3), Native.readD(outVelS, 3));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_center_of_mass_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static CenterOfMassF32 centerOfMass(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, 3, 1, true);
            MemorySegment outVelS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_center_of_mass_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, outVelS, detail);
            Native.check(code, detail);
            return new CenterOfMassF32(Native.readF(outPosS, 3), Native.readF(outVelS, 3));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_to_center_of_mass_frame} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void toCenterOfMassFrame(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_center_of_mass_frame", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_to_center_of_mass_frame_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void toCenterOfMassFrame(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_center_of_mass_frame_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_free_fall_time} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double minFreeFallTime(double[] mu, double[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_free_fall_time", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_free_fall_time_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float minFreeFallTime(float[] mu, float[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_free_fall_time_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_crossing_time} (double precision).
     *
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double minCrossingTime(double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_crossing_time", posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_crossing_time_f32} (single precision).
     *
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float minCrossingTime(float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_crossing_time_f32", posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_hill_radius} (double precision).
     *
     * @param a the input a; see the README for units
     * @param e the input e; see the README for units
     * @param muBody the input muBody; see the README for units
     * @param muCentral the input muCentral; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double hillRadius(double a, double e, double muBody, double muCentral) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hill_radius", Double.valueOf(a), Double.valueOf(e), Double.valueOf(muBody), Double.valueOf(muCentral), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_hill_radius_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @param e the input e; see the README for units
     * @param muBody the input muBody; see the README for units
     * @param muCentral the input muCentral; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float hillRadius(float a, float e, float muBody, float muCentral) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hill_radius_f32", Float.valueOf(a), Float.valueOf(e), Float.valueOf(muBody), Float.valueOf(muCentral), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_virial_ratio} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double virialRatio(double[] mu, double[] pos, double[] vel, double softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_virial_ratio", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), Double.valueOf(softening), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_virial_ratio_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float virialRatio(float[] mu, float[] pos, float[] vel, float softening) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_virial_ratio_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), Float.valueOf(softening), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_kdk} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogKdk(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_kdk", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_dkd} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogDkd(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_dkd", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_yoshida4} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void yoshida4(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_yoshida4", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_yoshida6} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void yoshida6(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_yoshida6", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }


    /**
     * Calls the C function {@code rm_nbody_triple_jump6} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void tripleJump6(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_triple_jump6", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_triple_jump8} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void tripleJump8(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_triple_jump8", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_to_jacobi} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static JacobiResult toJacobi(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, muN, 3, false);
            MemorySegment outVelS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_jacobi", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, Long.valueOf(muN), outVelS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return new JacobiResult(Native.readD(outPosS, 3 * muN), Native.readD(outVelS, 3 * muN));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_from_jacobi} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static JacobiResult fromJacobi(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, muN, 3, false);
            MemorySegment outVelS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_from_jacobi", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, Long.valueOf(muN), outVelS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return new JacobiResult(Native.readD(outPosS, 3 * muN), Native.readD(outVelS, 3 * muN));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_closest_pair} (double precision).
     *
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static ClosestPair closestPair(double[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outIS = arena.allocate(8L, 8L);
            MemorySegment outJS = arena.allocate(8L, 8L);
            MemorySegment outDistanceS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_closest_pair", posS, Long.valueOf(posN), outIS, outJS, outDistanceS, detail);
            Native.check(code, detail);
            return new ClosestPair(Native.readL(outIS), Native.readL(outJS), Native.readD(outDistanceS, 1)[0]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_linear_closest_approach} (double precision).
     *
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static ClosestApproach linearClosestApproach(double[] r1, double[] v1, double[] r2, double[] v2, double dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outS = Native.out(arena, 2, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_linear_closest_approach", r1S, v1S, r2S, v2S, Double.valueOf(dt), outS, detail);
            Native.check(code, detail);
            return new ClosestApproach(Native.readD(outS, 2)[0], Native.readD(outS, 2)[1]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_kdk_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogKdk(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_kdk_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_dkd_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogDkd(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_dkd_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_yoshida4_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void yoshida4(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_yoshida4_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_yoshida6_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void yoshida6(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_yoshida6_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }


    /**
     * Calls the C function {@code rm_nbody_triple_jump6_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void tripleJump6(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_triple_jump6_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_triple_jump8_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void tripleJump8(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_triple_jump8_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_to_jacobi_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static JacobiResultF32 toJacobi(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, muN, 3, true);
            MemorySegment outVelS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_jacobi_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, Long.valueOf(muN), outVelS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return new JacobiResultF32(Native.readF(outPosS, 3 * muN), Native.readF(outVelS, 3 * muN));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_from_jacobi_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static JacobiResultF32 fromJacobi(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outPosS = Native.out(arena, muN, 3, true);
            MemorySegment outVelS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_from_jacobi_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outPosS, Long.valueOf(muN), outVelS, Long.valueOf(muN), detail);
            Native.check(code, detail);
            return new JacobiResultF32(Native.readF(outPosS, 3 * muN), Native.readF(outVelS, 3 * muN));
        }
    }

    /**
     * Calls the C function {@code rm_nbody_closest_pair_f32} (single precision).
     *
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static ClosestPair closestPair(float[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outIS = arena.allocate(8L, 8L);
            MemorySegment outJS = arena.allocate(8L, 8L);
            MemorySegment outDistanceS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_closest_pair_f32", posS, Long.valueOf(posN), outIS, outJS, outDistanceS, detail);
            Native.check(code, detail);
            return new ClosestPair(Native.readL(outIS), Native.readL(outJS), (double) Native.readF(outDistanceS, 1)[0]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_linear_closest_approach_f32} (single precision).
     *
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static ClosestApproach linearClosestApproach(float[] r1, float[] v1, float[] r2, float[] v2, float dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outS = Native.out(arena, 2, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_linear_closest_approach_f32", r1S, v1S, r2S, v2S, Float.valueOf(dt), outS, detail);
            Native.check(code, detail);
            return new ClosestApproach((double) Native.readF(outS, 2)[0], (double) Native.readF(outS, 2)[1]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_add} (double precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] add(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_add", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_add_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] add(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_add_f32", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_sub} (double precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] sub(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_sub", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_sub_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] sub(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_sub_f32", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_scale} (double precision).
     *
     * @param s the input s; see the README for units
     * @param a the input a; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] scale(double s, double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_scale", Double.valueOf(s), aS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_scale_f32} (single precision).
     *
     * @param s the input s; see the README for units
     * @param a the input a; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] scale(float s, float[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_scale_f32", Float.valueOf(s), aS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_dot} (double precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double dot(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_dot", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_dot_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float dot(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_dot_f32", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_cross} (double precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] cross(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_cross", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_cross_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @param b the input b; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] cross(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment bS = Native.in(arena, Native.vec3("b", b));
            MemorySegment outS = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_cross_f32", aS, bS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 3);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_norm} (double precision).
     *
     * @param a the input a; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double norm(double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_norm", aS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_norm_f32} (single precision).
     *
     * @param a the input a; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float norm(float[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aS = Native.in(arena, Native.vec3("a", a));
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_norm_f32", aS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_kick} (double precision).
     *
     * @param vel the input vel; see the README for units
     * @param acc the input acc; see the README for units
     * @param h the input h; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void kick(double[] vel, double[] acc, double h) {
        try (Arena arena = Arena.ofConfined()) {
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            long accN = Native.count("acc", acc.length, 3);
            MemorySegment accS = Native.in(arena, acc);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_kick", velS, Long.valueOf(velN), accS, Long.valueOf(accN), Double.valueOf(h), detail);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_kick_f32} (single precision).
     *
     * @param vel the input vel; see the README for units
     * @param acc the input acc; see the README for units
     * @param h the input h; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void kick(float[] vel, float[] acc, float h) {
        try (Arena arena = Arena.ofConfined()) {
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            long accN = Native.count("acc", acc.length, 3);
            MemorySegment accS = Native.in(arena, acc);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_kick_f32", velS, Long.valueOf(velN), accS, Long.valueOf(accN), Float.valueOf(h), detail);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_drift} (double precision).
     *
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param h the input h; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void drift(double[] pos, double[] vel, double h) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_drift", posS, Long.valueOf(posN), velS, Long.valueOf(velN), Double.valueOf(h), detail);
            Native.copyBack(posS, pos);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_drift_f32} (single precision).
     *
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param h the input h; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void drift(float[] pos, float[] vel, float h) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_drift_f32", posS, Long.valueOf(posN), velS, Long.valueOf(velN), Float.valueOf(h), detail);
            Native.copyBack(posS, pos);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_changeover_weight} (double precision).
     *
     * @param r the input r; see the README for units
     * @param rCrit the input rCrit; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double changeoverWeight(double r, double rCrit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_changeover_weight", Double.valueOf(r), Double.valueOf(rCrit), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_changeover_weight_f32} (single precision).
     *
     * @param r the input r; see the README for units
     * @param rCrit the input rCrit; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float changeoverWeight(float r, float rCrit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_changeover_weight_f32", Float.valueOf(r), Float.valueOf(rCrit), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_changeover_weight_derivative} (double precision).
     *
     * @param r the input r; see the README for units
     * @param rCrit the input rCrit; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double changeoverWeightDerivative(double r, double rCrit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_changeover_weight_derivative", Double.valueOf(r), Double.valueOf(rCrit), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_changeover_weight_derivative_f32} (single precision).
     *
     * @param r the input r; see the README for units
     * @param rCrit the input rCrit; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float changeoverWeightDerivative(float r, float rCrit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_changeover_weight_derivative_f32", Float.valueOf(r), Float.valueOf(rCrit), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_mutual_hill_radius} (double precision).
     *
     * @param a1 the input a1; see the README for units
     * @param a2 the input a2; see the README for units
     * @param mu1 the input mu1; see the README for units
     * @param mu2 the input mu2; see the README for units
     * @param muCentral the input muCentral; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double mutualHillRadius(double a1, double a2, double mu1, double mu2, double muCentral) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_mutual_hill_radius", Double.valueOf(a1), Double.valueOf(a2), Double.valueOf(mu1), Double.valueOf(mu2), Double.valueOf(muCentral), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_mutual_hill_radius_f32} (single precision).
     *
     * @param a1 the input a1; see the README for units
     * @param a2 the input a2; see the README for units
     * @param mu1 the input mu1; see the README for units
     * @param mu2 the input mu2; see the README for units
     * @param muCentral the input muCentral; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float mutualHillRadius(float a1, float a2, float mu1, float mu2, float muCentral) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_mutual_hill_radius_f32", Float.valueOf(a1), Float.valueOf(a2), Float.valueOf(mu1), Float.valueOf(mu2), Float.valueOf(muCentral), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_linear_collision_time} (double precision).
     *
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @param radiusSum the input radiusSum; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static CollisionTime linearCollisionTime(double[] r1, double[] v1, double[] r2, double[] v2, double radiusSum, double dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outPresentS = arena.allocate(8L, 8L);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_linear_collision_time", r1S, v1S, r2S, v2S, Double.valueOf(radiusSum), Double.valueOf(dt), outPresentS, outS, detail);
            Native.check(code, detail);
            return new CollisionTime(Native.readL(outPresentS) != 0L, Native.readD(outS, 1)[0]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_linear_collision_time_f32} (single precision).
     *
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @param radiusSum the input radiusSum; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static CollisionTime linearCollisionTime(float[] r1, float[] v1, float[] r2, float[] v2, float radiusSum, float dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outPresentS = arena.allocate(8L, 8L);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_linear_collision_time_f32", r1S, v1S, r2S, v2S, Float.valueOf(radiusSum), Float.valueOf(dt), outPresentS, outS, detail);
            Native.check(code, detail);
            return new CollisionTime(Native.readL(outPresentS) != 0L, (double) Native.readF(outS, 1)[0]);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_merge_pair} (double precision).
     *
     * @param mu1 the input mu1; see the README for units
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param mu2 the input mu2; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] mergePair(double mu1, double[] r1, double[] v1, double mu2, double[] r2, double[] v2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outS = Native.out(arena, 7, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_merge_pair", Double.valueOf(mu1), r1S, v1S, Double.valueOf(mu2), r2S, v2S, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 7);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_merge_pair_f32} (single precision).
     *
     * @param mu1 the input mu1; see the README for units
     * @param r1 the input r1; see the README for units
     * @param v1 the input v1; see the README for units
     * @param mu2 the input mu2; see the README for units
     * @param r2 the input r2; see the README for units
     * @param v2 the input v2; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] mergePair(float mu1, float[] r1, float[] v1, float mu2, float[] r2, float[] v2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1S = Native.in(arena, Native.vec3("r1", r1));
            MemorySegment v1S = Native.in(arena, Native.vec3("v1", v1));
            MemorySegment r2S = Native.in(arena, Native.vec3("r2", r2));
            MemorySegment v2S = Native.in(arena, Native.vec3("v2", v2));
            MemorySegment outS = Native.out(arena, 7, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_merge_pair_f32", Float.valueOf(mu1), r1S, v1S, Float.valueOf(mu2), r2S, v2S, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 7);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_suzuki4} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void suzuki4(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_suzuki4", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_suzuki4_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void suzuki4(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_suzuki4_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_suzuki6} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void suzuki6(double[] mu, double[] pos, double[] vel, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_suzuki6", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_suzuki6_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void suzuki6(float[] mu, float[] pos, float[] vel, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_suzuki6_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_moment_of_inertia} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double momentOfInertia(double[] mu, double[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_moment_of_inertia", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_moment_of_inertia_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float momentOfInertia(float[] mu, float[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_moment_of_inertia_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_moment_of_inertia_rate} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double momentOfInertiaRate(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_moment_of_inertia_rate", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_moment_of_inertia_rate_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float momentOfInertiaRate(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_moment_of_inertia_rate_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_inertia_tensor} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] inertiaTensor(double[] mu, double[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 9, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_inertia_tensor", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 9);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_inertia_tensor_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] inertiaTensor(float[] mu, float[] pos) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            MemorySegment outS = Native.out(arena, 9, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_inertia_tensor_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 9);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_pair_semi_major_axis} (double precision).
     *
     * @param muPair the input muPair; see the README for units
     * @param dr the input dr; see the README for units
     * @param dv the input dv; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double pairSemiMajorAxis(double muPair, double[] dr, double[] dv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment drS = Native.in(arena, Native.vec3("dr", dr));
            MemorySegment dvS = Native.in(arena, Native.vec3("dv", dv));
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_pair_semi_major_axis", Double.valueOf(muPair), drS, dvS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_pair_semi_major_axis_f32} (single precision).
     *
     * @param muPair the input muPair; see the README for units
     * @param dr the input dr; see the README for units
     * @param dv the input dv; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float pairSemiMajorAxis(float muPair, float[] dr, float[] dv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment drS = Native.in(arena, Native.vec3("dr", dr));
            MemorySegment dvS = Native.in(arena, Native.vec3("dv", dv));
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_pair_semi_major_axis_f32", Float.valueOf(muPair), drS, dvS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_pair_eccentricity} (double precision).
     *
     * @param muPair the input muPair; see the README for units
     * @param dr the input dr; see the README for units
     * @param dv the input dv; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double pairEccentricity(double muPair, double[] dr, double[] dv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment drS = Native.in(arena, Native.vec3("dr", dr));
            MemorySegment dvS = Native.in(arena, Native.vec3("dv", dv));
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_pair_eccentricity", Double.valueOf(muPair), drS, dvS, outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_pair_eccentricity_f32} (single precision).
     *
     * @param muPair the input muPair; see the README for units
     * @param dr the input dr; see the README for units
     * @param dv the input dv; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float pairEccentricity(float muPair, float[] dr, float[] dv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment drS = Native.in(arena, Native.vec3("dr", dr));
            MemorySegment dvS = Native.in(arena, Native.vec3("dv", dv));
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_pair_eccentricity_f32", Float.valueOf(muPair), drS, dvS, outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_pair_period} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double minPairPeriod(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_pair_period", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_min_pair_period_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float minPairPeriod(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment outS = Native.out(arena, 1, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_min_pair_period_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 1)[0];
        }
    }

    /**
     * Calls the C function {@code rm_nbody_kepler_drift} (double precision).
     *
     * @param gm the input gm; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static double[] keplerDrift(double gm, double[] pos, double[] vel, double dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment posS = Native.in(arena, Native.vec3("pos", pos));
            MemorySegment velS = Native.in(arena, Native.vec3("vel", vel));
            MemorySegment outS = Native.out(arena, 6, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_kepler_drift", Double.valueOf(gm), posS, velS, Double.valueOf(dt), outS, detail);
            Native.check(code, detail);
            return Native.readD(outS, 6);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_kepler_drift_f32} (single precision).
     *
     * @param gm the input gm; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param dt the input dt; see the README for units
     * @return the result of the call
     * @throws NBodyException when the C library rejects the input
     */
    public static float[] keplerDrift(float gm, float[] pos, float[] vel, float dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment posS = Native.in(arena, Native.vec3("pos", pos));
            MemorySegment velS = Native.in(arena, Native.vec3("vel", vel));
            MemorySegment outS = Native.out(arena, 6, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_kepler_drift_f32", Float.valueOf(gm), posS, velS, Float.valueOf(dt), outS, detail);
            Native.check(code, detail);
            return Native.readF(outS, 6);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_wisdom_holman} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void wisdomHolman(double[] mu, double[] pos, double[] vel, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment jposS = Native.out(arena, muN, 3, false);
            MemorySegment jvelS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_wisdom_holman", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), jposS, Long.valueOf(muN), jvelS, Long.valueOf(muN), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_wisdom_holman_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void wisdomHolman(float[] mu, float[] pos, float[] vel, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment jposS = Native.out(arena, muN, 3, true);
            MemorySegment jvelS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_wisdom_holman_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), jposS, Long.valueOf(muN), jvelS, Long.valueOf(muN), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_kdk_compensated} (double precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param posC the input posC; see the README for units
     * @param velC the input velC; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogKdkCompensated(double[] mu, double[] pos, double[] vel, double[] posC, double[] velC, double softening, double dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            long posCN = Native.count("posC", posC.length, 3);
            MemorySegment posCS = Native.in(arena, posC);
            long velCN = Native.count("velC", velC.length, 3);
            MemorySegment velCS = Native.in(arena, velC);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_kdk_compensated", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), posCS, Long.valueOf(posCN), velCS, Long.valueOf(velCN), Double.valueOf(softening), Double.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.copyBack(posCS, posC);
            Native.copyBack(velCS, velC);
            Native.check(code, detail);
        }
    }

    /**
     * Calls the C function {@code rm_nbody_leapfrog_kdk_compensated_f32} (single precision).
     *
     * @param mu the input mu; see the README for units
     * @param pos the input pos; see the README for units
     * @param vel the input vel; see the README for units
     * @param posC the input posC; see the README for units
     * @param velC the input velC; see the README for units
     * @param softening the input softening; see the README for units
     * @param dt the input dt; see the README for units
     * @param steps the input steps; see the README for units
     * @throws NBodyException when the C library rejects the input
     */
    public static void leapfrogKdkCompensated(float[] mu, float[] pos, float[] vel, float[] posC, float[] velC, float softening, float dt, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            long muN = Native.count("mu", mu.length, 1);
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            long posCN = Native.count("posC", posC.length, 3);
            MemorySegment posCS = Native.in(arena, posC);
            long velCN = Native.count("velC", velC.length, 3);
            MemorySegment velCS = Native.in(arena, velC);
            Native.steps("steps", steps);
            MemorySegment accS = Native.out(arena, muN, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_leapfrog_kdk_compensated_f32", muS, Long.valueOf(muN), posS, Long.valueOf(posN), velS, Long.valueOf(velN), accS, Long.valueOf(muN), posCS, Long.valueOf(posCN), velCS, Long.valueOf(velCN), Float.valueOf(softening), Float.valueOf(dt), Integer.valueOf((int) steps), detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.copyBack(posCS, posC);
            Native.copyBack(velCS, velC);
            Native.check(code, detail);
        }
    }

    /**
     * The closest pair of bodies.
     *
     * @param first the index of the first body
     * @param second the index of the second body
     * @param distance the distance between them
     */
    public record ClosestPair(long first, long second, double distance) {
    }

    /**
     * The closest approach on straight lines.
     *
     * @param time the time of the closest approach
     * @param distance the distance at that time
     */
    public record ClosestApproach(double time, double distance) {
    }

    /**
     * The result of a collision test on straight lines.
     *
     * @param hit true when the bodies touch in the time span
     * @param time the time of the first touch, with no meaning when hit is false
     */
    public record CollisionTime(boolean hit, double time) {
    }

    /**
     * The center of mass in double precision.
     *
     * @param position the position, three values
     * @param velocity the velocity, three values
     */
    public record CenterOfMass(double[] position, double[] velocity) {
    }

    /**
     * The center of mass in single precision.
     *
     * @param position the position, three values
     * @param velocity the velocity, three values
     */
    public record CenterOfMassF32(float[] position, float[] velocity) {
    }

    /**
     * Coordinates after a Jacobi transform, in double precision.
     *
     * @param position three values for each body
     * @param velocity three values for each body
     */
    public record JacobiResult(double[] position, double[] velocity) {
    }

    /**
     * Coordinates after a Jacobi transform, in single precision.
     *
     * @param position three values for each body
     * @param velocity three values for each body
     */
    public record JacobiResultF32(float[] position, float[] velocity) {
    }

    /**
     * Maps a raw C status to its error kind number.
     * @param code the status
     * @return the kind
     */
    public static int errorKind(int code) { return Native.kind(code); }

    /**
     * Names a raw C status.
     * @param code the status
     * @return the C error name
     */
    public static String errorKindName(int code) { return Native.name("rm_nbody", code).substring(10); }

    /** Bytes per cell for the double precision tree.
     * @return the byte count
     */
    public static long treeNodeSize() { return Native.size("rm_nbody_tree_node_size"); }

    /** Bytes of cell alignment for the double precision tree.
     * @return the byte count
     */
    public static long treeNodeAlign() { return Native.size("rm_nbody_tree_node_align"); }

    /**
     * Computes the tiled direct gravitational field.
     * Calls {@code rm_nbody_accelerations_tiled_nhp07}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param softening Plummer length (L)
     * @param tile positive tile size
     * @return accelerations (L/t^2), three per body
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static double[] accelerationsTiledNhp07(double[] mu, double[] pos, double softening, long tile) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            Native.nonnegative("tile", tile);
            MemorySegment out = Native.out(arena, n, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations_tiled_nhp07", muS, n, posS, posN, softening, tile, out, n, detail);
            Native.check(code, detail);
            return Native.readD(out, 3 * n);
        }
    }

    /**
     * Computes a Barnes-Hut field with private aligned tree and order workspaces.
     * Calls {@code rm_nbody_accelerations_tree_bh86}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param softening Plummer length (L)
     * @param theta dimensionless opening angle
     * @return accelerations (L/t^2), three per body
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static double[] accelerationsTreeBh86(double[] mu, double[] pos, double softening, double theta) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long cells = Math.max(1L, 65L * n);
            MemorySegment nodes = arena.allocate(Math.multiplyExact(cells, treeNodeSize()), treeNodeAlign());
            MemorySegment order = arena.allocate(Math.max(8L, 8L * n), 8L);
            MemorySegment out = Native.out(arena, n, 3, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations_tree_bh86", muS, n, posS, posN, softening, theta, nodes, cells, order, n, out, n, detail);
            Native.check(code, detail);
            return Native.readD(out, 3 * n);
        }
    }

    /**
     * Computes Henon unit sizes without changing a system.
     * Calls {@code rm_nbody_henon_units_hm86}; see the Java page for units and errors.
     * @param totalMass total mass (M)
     * @param virialRadius virial radius (L)
     * @param g gravity constant (L^3/M/t^2)
     * @return unit sizes [length, mass, time]
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static double[] henonUnitsHm86(double totalMass, double virialRadius, double g) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_henon_units_hm86", totalMass, virialRadius, g, out, detail);
            Native.check(code, detail);
            return Native.readD(out, 3);
        }
    }

    /**
     * Moves into the center-of-mass frame and scales the system to Henon units.
     * Calls {@code rm_nbody_to_henon_hm86}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @return unit sizes [length, mass, time]
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static double[] toHenonHm86(double[] mu, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment out = Native.out(arena, 3, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_henon_hm86", muS, n, posS, posN, velS, velN, out, detail);
            Native.copyBack(muS, mu);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
            return Native.readD(out, 3);
        }
    }

    /**
     * Converts positions and velocities in place using the supplied unit sizes.
     * Calls {@code rm_nbody_from_physical}; see the Java page for units and errors.
     * @param length unit length (L)
     * @param mass unit mass (M)
     * @param time unit time (t)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void fromPhysical(double length, double mass, double time, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_from_physical", length, mass, time, posS, posN, velS, velN, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Converts positions and velocities in place using the supplied unit sizes.
     * Calls {@code rm_nbody_to_physical}; see the Java page for units and errors.
     * @param length unit length (L)
     * @param mass unit mass (M)
     * @param time unit time (t)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void toPhysical(double length, double mass, double time, double[] pos, double[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_physical", length, mass, time, posS, posN, velS, velN, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Integrates central-body encounters with private work arrays.
     * Calls {@code rm_nbody_hybrid_c99}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @param rCrit encounter radii (L)
     * @param dt time step (t)
     * @param steps step count in uint32 range
     * @param substeps inner step count in uint32 range
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void hybridC99(double[] mu, double[] pos, double[] vel, double[] rCrit, double dt, long steps, long substeps) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            Native.steps("substeps", substeps);
            MemorySegment rc = Native.in(arena, rCrit);
            MemorySegment q = Native.out(arena, n, 3, false);
            MemorySegment v = Native.out(arena, n, 3, false);
            MemorySegment close = arena.allocate(Math.max(1L, n));
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hybrid_c99", muS, n, posS, posN, velS, velN, rc, (long) rCrit.length, q, n, v, n, close, n, dt, (int) steps, (int) substeps, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Integrates central-body encounters with private work arrays.
     * Calls {@code rm_nbody_hybrid_dll98}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @param rCrit encounter radii (L)
     * @param dt time step (t)
     * @param steps step count in uint32 range
     * @param substeps inner step count in uint32 range
     * @param levels shell count in 0..8
     * @param ratio dimensionless shell ratio
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void hybridDll98(double[] mu, double[] pos, double[] vel, double[] rCrit, double dt, long steps, long substeps, int levels, double ratio) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            Native.steps("substeps", substeps);
            if (substeps > 255) throw new NBodyException(ErrorKind.INVALID_INPUT, "substeps", "must fit uint8");
            if (levels < 0 || levels > 8) throw new NBodyException(ErrorKind.INVALID_INPUT, "levels", "must be in 0..8");
            MemorySegment rc = Native.in(arena, rCrit);
            MemorySegment q = Native.out(arena, n, 3, false);
            MemorySegment v = Native.out(arena, n, 3, false);
            MemorySegment close = arena.allocate(Math.max(1L, n));
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hybrid_dll98", muS, n, posS, posN, velS, velN, rc, (long) rCrit.length, q, n, v, n, close, n, dt, (int) steps, (byte) levels, (byte) substeps, ratio, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /** Bytes per cell for the single precision tree.
     * @return the byte count
     */
    public static long treeNodeSizeF32() { return Native.size("rm_nbody_tree_node_size_f32"); }

    /** Bytes of cell alignment for the single precision tree.
     * @return the byte count
     */
    public static long treeNodeAlignF32() { return Native.size("rm_nbody_tree_node_align_f32"); }

    /**
     * Computes the tiled direct gravitational field.
     * Calls {@code rm_nbody_accelerations_tiled_nhp07_f32}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param softening Plummer length (L)
     * @param tile positive tile size
     * @return accelerations (L/t^2), three per body
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static float[] accelerationsTiledNhp07(float[] mu, float[] pos, float softening, long tile) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            Native.nonnegative("tile", tile);
            MemorySegment out = Native.out(arena, n, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations_tiled_nhp07_f32", muS, n, posS, posN, softening, tile, out, n, detail);
            Native.check(code, detail);
            return Native.readF(out, 3 * n);
        }
    }

    /**
     * Computes a Barnes-Hut field with private aligned tree and order workspaces.
     * Calls {@code rm_nbody_accelerations_tree_bh86_f32}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param softening Plummer length (L)
     * @param theta dimensionless opening angle
     * @return accelerations (L/t^2), three per body
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static float[] accelerationsTreeBh86(float[] mu, float[] pos, float softening, float theta) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long cells = Math.max(1L, 65L * n);
            MemorySegment nodes = arena.allocate(Math.multiplyExact(cells, treeNodeSizeF32()), treeNodeAlignF32());
            MemorySegment order = arena.allocate(Math.max(8L, 8L * n), 8L);
            MemorySegment out = Native.out(arena, n, 3, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_accelerations_tree_bh86_f32", muS, n, posS, posN, softening, theta, nodes, cells, order, n, out, n, detail);
            Native.check(code, detail);
            return Native.readF(out, 3 * n);
        }
    }

    /**
     * Computes Henon unit sizes without changing a system.
     * Calls {@code rm_nbody_henon_units_hm86_f32}; see the Java page for units and errors.
     * @param totalMass total mass (M)
     * @param virialRadius virial radius (L)
     * @param g gravity constant (L^3/M/t^2)
     * @return unit sizes [length, mass, time]
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static float[] henonUnitsHm86(float totalMass, float virialRadius, float g) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_henon_units_hm86_f32", totalMass, virialRadius, g, out, detail);
            Native.check(code, detail);
            return Native.readF(out, 3);
        }
    }

    /**
     * Moves into the center-of-mass frame and scales the system to Henon units.
     * Calls {@code rm_nbody_to_henon_hm86_f32}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @return unit sizes [length, mass, time]
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static float[] toHenonHm86(float[] mu, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment out = Native.out(arena, 3, 1, true);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_henon_hm86_f32", muS, n, posS, posN, velS, velN, out, detail);
            Native.copyBack(muS, mu);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
            return Native.readF(out, 3);
        }
    }

    /**
     * Converts positions and velocities in place using the supplied unit sizes.
     * Calls {@code rm_nbody_from_physical_f32}; see the Java page for units and errors.
     * @param length unit length (L)
     * @param mass unit mass (M)
     * @param time unit time (t)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void fromPhysical(float length, float mass, float time, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_from_physical_f32", length, mass, time, posS, posN, velS, velN, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Converts positions and velocities in place using the supplied unit sizes.
     * Calls {@code rm_nbody_to_physical_f32}; see the Java page for units and errors.
     * @param length unit length (L)
     * @param mass unit mass (M)
     * @param time unit time (t)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void toPhysical(float length, float mass, float time, float[] pos, float[] vel) {
        try (Arena arena = Arena.ofConfined()) {
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_to_physical_f32", length, mass, time, posS, posN, velS, velN, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Integrates central-body encounters with private work arrays.
     * Calls {@code rm_nbody_hybrid_c99_f32}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @param rCrit encounter radii (L)
     * @param dt time step (t)
     * @param steps step count in uint32 range
     * @param substeps inner step count in uint32 range
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void hybridC99(float[] mu, float[] pos, float[] vel, float[] rCrit, float dt, long steps, long substeps) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            Native.steps("substeps", substeps);
            MemorySegment rc = Native.in(arena, rCrit);
            MemorySegment q = Native.out(arena, n, 3, true);
            MemorySegment v = Native.out(arena, n, 3, true);
            MemorySegment close = arena.allocate(Math.max(1L, n));
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hybrid_c99_f32", muS, n, posS, posN, velS, velN, rc, (long) rCrit.length, q, n, v, n, close, n, dt, (int) steps, (int) substeps, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }

    /**
     * Integrates central-body encounters with private work arrays.
     * Calls {@code rm_nbody_hybrid_dll98_f32}; see the Java page for units and errors.
     * @param mu G times masses (L^3/t^2)
     * @param pos positions (L), changed in place for transforms and integrators
     * @param vel velocities (L/t), changed in place
     * @param rCrit encounter radii (L)
     * @param dt time step (t)
     * @param steps step count in uint32 range
     * @param substeps inner step count in uint32 range
     * @param levels shell count in 0..8
     * @param ratio dimensionless shell ratio
     * @throws NBodyException when input is invalid or no finite value exists
     */
    public static void hybridDll98(float[] mu, float[] pos, float[] vel, float[] rCrit, float dt, long steps, long substeps, int levels, float ratio) {
        try (Arena arena = Arena.ofConfined()) {
            long n = mu.length;
            MemorySegment muS = Native.in(arena, mu);
            long posN = Native.count("pos", pos.length, 3);
            MemorySegment posS = Native.in(arena, pos);
            long velN = Native.count("vel", vel.length, 3);
            MemorySegment velS = Native.in(arena, vel);
            Native.steps("steps", steps);
            Native.steps("substeps", substeps);
            if (substeps > 255) throw new NBodyException(ErrorKind.INVALID_INPUT, "substeps", "must fit uint8");
            if (levels < 0 || levels > 8) throw new NBodyException(ErrorKind.INVALID_INPUT, "levels", "must be in 0..8");
            MemorySegment rc = Native.in(arena, rCrit);
            MemorySegment q = Native.out(arena, n, 3, true);
            MemorySegment v = Native.out(arena, n, 3, true);
            MemorySegment close = arena.allocate(Math.max(1L, n));
            MemorySegment detail = Native.detail(arena);
            int code = Native.call("rm_nbody_hybrid_dll98_f32", muS, n, posS, posN, velS, velN, rc, (long) rCrit.length, q, n, v, n, close, n, dt, (int) steps, (byte) levels, (byte) substeps, ratio, detail);
            Native.copyBack(posS, pos);
            Native.copyBack(velS, vel);
            Native.check(code, detail);
        }
    }


    private static final String[] HILLRADIUS_NAMES = {"a", "e", "muBody", "muCentral"};

    /**
     * Hill radius, with a standard deviation for each input.
     * The value has the bits of the plain call {@link #hillRadius(double, double, double, double, double)}.
     * @param a the input a, a measured number
     * @param e the input e, a measured number
     * @param muBody the input muBody, a measured number
     * @param muCentral the input muCentral, a measured number
     * @return the uncertain result
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain hillRadius(Measured a, Measured e, Measured muBody, Measured muCentral) {
        Measured[] m = {a, e, muBody, muCentral};
        return hillRadiusPropagate(Propagation.values(m), Propagation.stdDevs(m), null);
    }

    /**
     * Lower-level form of {@code hillRadius}: arrays and an optional correlation matrix.
     *
     * @param values the nominal values, in the order of the plain function
     * @param stdDevs the standard deviations, same order
     * @param corr the correlation matrix (n x n) or null for the identity
     * @return the uncertain result with the gradient
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain hillRadiusPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagation.single("rm_nbody_hill_radius_propagate", HILLRADIUS_NAMES, values, stdDevs, corr);
    }

    private static final String[] CHANGEOVERWEIGHT_NAMES = {"r", "rCrit"};

    /**
     * Changeover weight, with a standard deviation for each input.
     * The value has the bits of the plain call {@link #changeoverWeight(double, double, double)}.
     * @param r the input r, a measured number
     * @param rCrit the input rCrit, a measured number
     * @return the uncertain result
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain changeoverWeight(Measured r, Measured rCrit) {
        Measured[] m = {r, rCrit};
        return changeoverWeightPropagate(Propagation.values(m), Propagation.stdDevs(m), null);
    }

    /**
     * Lower-level form of {@code changeoverWeight}: arrays and an optional correlation matrix.
     *
     * @param values the nominal values, in the order of the plain function
     * @param stdDevs the standard deviations, same order
     * @param corr the correlation matrix (n x n) or null for the identity
     * @return the uncertain result with the gradient
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain changeoverWeightPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagation.single("rm_nbody_changeover_weight_propagate", CHANGEOVERWEIGHT_NAMES, values, stdDevs, corr);
    }

    private static final String[] CHANGEOVERWEIGHTDERIVATIVE_NAMES = {"r", "rCrit"};

    /**
     * Derivative of the changeover weight, with a standard deviation for each input.
     * The value has the bits of the plain call {@link #changeoverWeightDerivative(double, double, double)}.
     * @param r the input r, a measured number
     * @param rCrit the input rCrit, a measured number
     * @return the uncertain result
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain changeoverWeightDerivative(Measured r, Measured rCrit) {
        Measured[] m = {r, rCrit};
        return changeoverWeightDerivativePropagate(Propagation.values(m), Propagation.stdDevs(m), null);
    }

    /**
     * Lower-level form of {@code changeoverWeightDerivative}: arrays and an optional correlation matrix.
     *
     * @param values the nominal values, in the order of the plain function
     * @param stdDevs the standard deviations, same order
     * @param corr the correlation matrix (n x n) or null for the identity
     * @return the uncertain result with the gradient
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain changeoverWeightDerivativePropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagation.single("rm_nbody_changeover_weight_derivative_propagate", CHANGEOVERWEIGHTDERIVATIVE_NAMES, values, stdDevs, corr);
    }

    private static final String[] MUTUALHILLRADIUS_NAMES = {"a1", "a2", "mu1", "mu2", "muCentral"};

    /**
     * Mutual Hill radius, with a standard deviation for each input.
     * The value has the bits of the plain call {@link #mutualHillRadius(double, double, double, double, double, double)}.
     * @param a1 the input a1, a measured number
     * @param a2 the input a2, a measured number
     * @param mu1 the input mu1, a measured number
     * @param mu2 the input mu2, a measured number
     * @param muCentral the input muCentral, a measured number
     * @return the uncertain result
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain mutualHillRadius(Measured a1, Measured a2, Measured mu1, Measured mu2, Measured muCentral) {
        Measured[] m = {a1, a2, mu1, mu2, muCentral};
        return mutualHillRadiusPropagate(Propagation.values(m), Propagation.stdDevs(m), null);
    }

    /**
     * Lower-level form of {@code mutualHillRadius}: arrays and an optional correlation matrix.
     *
     * @param values the nominal values, in the order of the plain function
     * @param stdDevs the standard deviations, same order
     * @param corr the correlation matrix (n x n) or null for the identity
     * @return the uncertain result with the gradient
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static Uncertain mutualHillRadiusPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagation.single("rm_nbody_mutual_hill_radius_propagate", MUTUALHILLRADIUS_NAMES, values, stdDevs, corr);
    }

    private static final String[] HENON_NAMES = {"totalMass", "virialRadius", "g"};

    /**
     * Henon unit sizes with a standard deviation for each input.
     * The values have the bits of the plain call {@link #henonUnitsHm86(double, double, double)}.
     * An output that is unavailable gives {@code isAvailable() == false}; when no output is left, this throws.
     *
     * @param totalMass total mass, measured
     * @param virialRadius virial radius, measured
     * @param g gravity constant, measured
     * @return the three units
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static UnitSystemUncertain henonUnitsHm86(Measured totalMass, Measured virialRadius, Measured g) {
        Measured[] m = {totalMass, virialRadius, g};
        return henonUnitsHm86Propagate(Propagation.values(m), Propagation.stdDevs(m), null);
    }

    /**
     * Lower-level form of {@code henonUnitsHm86}: arrays and an optional correlation matrix.
     *
     * @param values the nominal values (total mass, virial radius, g)
     * @param stdDevs the standard deviations, same order
     * @param corr the correlation matrix (3 x 3) or null for the identity
     * @return the three units
     * @throws NBodyException when the input is invalid, or no output is available
     */
    public static UnitSystemUncertain henonUnitsHm86Propagate(double[] values, double[] stdDevs, double[][] corr) {
        Uncertain[] r = Propagation.run("rm_nbody_henon_units_hm86_propagate", HENON_NAMES, 3, values, stdDevs, corr);
        return new UnitSystemUncertain(r[0], r[1], r[2]);
    }
}

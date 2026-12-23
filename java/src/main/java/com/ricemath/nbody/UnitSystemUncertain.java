package com.ricemath.nbody;

/**
 * Result of the uncertain Henon units call: one output for each unit.
 *
 * @param length the length unit
 * @param mass the mass unit
 * @param time the time unit
 */
public record UnitSystemUncertain(Uncertain length, Uncertain mass, Uncertain time) {
}

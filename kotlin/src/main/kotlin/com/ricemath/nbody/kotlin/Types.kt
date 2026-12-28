// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.nbody.kotlin

import com.ricemath.nbody.NBody as JavaNBody

/** The error of the library. Read `kind()`, `field()` and `reason()` for the detail. */
typealias NBodyException = com.ricemath.nbody.NBodyException

/** The kind of an error of the library. */
typealias ErrorKind = com.ricemath.nbody.ErrorKind

/** A number with a standard deviation, in the unit of the number. 0 means an exact input. */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    internal fun toJava(): com.ricemath.nbody.Measured =
        com.ricemath.nbody.Measured(value, stdDev)

    companion object {
        /** Makes an exact input (standard deviation 0). */
        fun exact(value: Double): Measured = Measured(value, 0.0)
    }
}

/** One output of an uncertain call: value, standard deviation, gradient and notes. */
data class UncertainValue(
    val available: Boolean,
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val warnings: List<String>,
    val reason: String?,
)

/** The three outputs of the uncertain Henon units call. */
data class UnitSystemValue(
    val length: UncertainValue,
    val mass: UncertainValue,
    val time: UncertainValue,
)

/** The unit sizes of a Henon system, in double precision. */
data class HenonUnits(val length: Double, val mass: Double, val time: Double)

/** The unit sizes of a Henon system, in single precision. */
data class HenonUnitsF32(val length: Float, val mass: Float, val time: Float)

internal fun DoubleArray.toHenonUnits(): HenonUnits = HenonUnits(this[0], this[1], this[2])

internal fun FloatArray.toHenonUnits(): HenonUnitsF32 = HenonUnitsF32(this[0], this[1], this[2])

internal fun com.ricemath.nbody.Uncertain.toKotlin(): UncertainValue {
    val note = warnings().toList()
    if (isAvailable()) {
        return UncertainValue(true, value(), stdDev(), gradient(), note, null)
    }
    val why = try {
        value()
        null
    } catch (e: com.ricemath.nbody.NBodyException) {
        e.reason()
    }
    return UncertainValue(false, Double.NaN, Double.NaN, DoubleArray(0), note, why)
}

internal fun com.ricemath.nbody.UnitSystemUncertain.toKotlin(): UnitSystemValue =
    UnitSystemValue(length().toKotlin(), mass().toKotlin(), time().toKotlin())

/** The closest pair of bodies. */
data class ClosestPair(val first: Long, val second: Long, val distance: Double)

internal fun JavaNBody.ClosestPair.toKotlin(): ClosestPair =
    ClosestPair(first(), second(), distance())

/** The closest approach on straight lines. */
data class ClosestApproach(val time: Double, val distance: Double)

internal fun JavaNBody.ClosestApproach.toKotlin(): ClosestApproach =
    ClosestApproach(time(), distance())

/** The result of a collision test on straight lines. */
data class CollisionTime(val hit: Boolean, val time: Double)

internal fun JavaNBody.CollisionTime.toKotlin(): CollisionTime =
    CollisionTime(hit(), time())

/** The center of mass in double precision. */
data class CenterOfMass(val position: DoubleArray, val velocity: DoubleArray)

internal fun JavaNBody.CenterOfMass.toKotlin(): CenterOfMass =
    CenterOfMass(position(), velocity())

/** The center of mass in single precision. */
data class CenterOfMassF32(val position: FloatArray, val velocity: FloatArray)

internal fun JavaNBody.CenterOfMassF32.toKotlin(): CenterOfMassF32 =
    CenterOfMassF32(position(), velocity())

/** Coordinates after a Jacobi transform, in double precision. */
data class JacobiResult(val position: DoubleArray, val velocity: DoubleArray)

internal fun JavaNBody.JacobiResult.toKotlin(): JacobiResult =
    JacobiResult(position(), velocity())

/** Coordinates after a Jacobi transform, in single precision. */
data class JacobiResultF32(val position: FloatArray, val velocity: FloatArray)

internal fun JavaNBody.JacobiResultF32.toKotlin(): JacobiResultF32 =
    JacobiResultF32(position(), velocity())

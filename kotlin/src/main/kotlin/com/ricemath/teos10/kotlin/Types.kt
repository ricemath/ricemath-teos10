// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
// Change the generator or the Java sources, then run the generator again.

package com.ricemath.teos10.kotlin

import com.ricemath.teos10.Measured as JavaMeasured
import com.ricemath.teos10.Result as JavaResult
import com.ricemath.teos10.Teos10 as JavaTeos10

/** The error of a call that fails. Read `kind()`, `field()` and `reason()`. */
typealias Teos10Exception = com.ricemath.teos10.Teos10Exception

/** The kind of an error. */
typealias ErrorKind = com.ricemath.teos10.ErrorKind

/** The statistics of a bulk call. */
typealias BulkStatistics = com.ricemath.teos10.BulkStatistics

/** The options of the statistics of a bulk call. */
typealias BulkOptions = com.ricemath.teos10.BulkOptions

/**
 * A measured number: a value and its standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation, 0 or more
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)
}

/**
 * A result with a standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation
 * @property gradient the derivative of the value with respect to each input
 * @property warnings the notes of the library, for example a value near a limit
 * @property available false when the library cannot give the output
 * @property reason the reason when `available` is false
 */
data class Uncertain(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val warnings: List<String>,
    val available: Boolean,
    val reason: String,
)

internal fun JavaResult.toKotlin(): Uncertain =
    if (isAvailable) {
        Uncertain(value(), stdDev(), gradient(), warnings(), true, reason())
    } else {
        Uncertain(Double.NaN, Double.NaN, DoubleArray(0), warnings(), false,
            reason())
    }

/**
 * The result of a function with 2 outputs.
 */
data class DoublePair(val first: Double, val second: Double)

internal fun JavaTeos10.Pair.toKotlin(): DoublePair =
    DoublePair(first(), second())

/**
 * The result of a function with 2 outputs.
 */
data class FloatPair(val first: Float, val second: Float)

internal fun JavaTeos10.PairF32.toKotlin(): FloatPair =
    FloatPair(first(), second())

/**
 * The result of a function with 3 outputs.
 */
data class DoubleTriple(val first: Double, val second: Double, val third: Double)

internal fun JavaTeos10.Triple.toKotlin(): DoubleTriple =
    DoubleTriple(first(), second(), third())

/**
 * The result of a function with 3 outputs.
 */
data class FloatTriple(val first: Float, val second: Float, val third: Float)

internal fun JavaTeos10.TripleF32.toKotlin(): FloatTriple =
    FloatTriple(first(), second(), third())

/**
 * The result of a function with 2 outputs.
 */
data class Profile(val n2: DoubleArray, val pMid: DoubleArray)

internal fun JavaTeos10.Profile.toKotlin(): Profile =
    Profile(n2(), pMid())

/**
 * The result of a function with 2 outputs.
 */
data class FloatProfile(val n2: FloatArray, val pMid: FloatArray)

internal fun JavaTeos10.ProfileF32.toKotlin(): FloatProfile =
    FloatProfile(n2(), pMid())

/**
 * The result of a function with 3 outputs.
 */
data class TurnerProfile(val tu: DoubleArray, val rsubrho: DoubleArray, val pMid: DoubleArray)

internal fun JavaTeos10.TurnerProfile.toKotlin(): TurnerProfile =
    TurnerProfile(tu(), rsubrho(), pMid())

/**
 * The result of a function with 3 outputs.
 */
data class FloatTurnerProfile(val tu: FloatArray, val rsubrho: FloatArray, val pMid: FloatArray)

internal fun JavaTeos10.TurnerProfileF32.toKotlin(): FloatTurnerProfile =
    FloatTurnerProfile(tu(), rsubrho(), pMid())

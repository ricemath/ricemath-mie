// DO NOT EDIT: written by tools/gen_kotlin.py from the Java classes.
// Run `python3 tools/gen_kotlin.py` to write this file again.

package com.ricemath.mie.kotlin

import com.ricemath.mie.Mie

/** A complex number with `double` parts: fields `re` and `im`. */
typealias Complex = Mie.Complex

/** A complex number with `float` parts: fields `re` and `im`. */
typealias ComplexF32 = Mie.ComplexF32

/** A value with its standard deviation: fields `value` and `stdDev`. */
typealias Measured = com.ricemath.mie.Measured

/** A complex input with a standard deviation for each part: fields `re` and `im`. */
typealias MeasuredComplex = com.ricemath.mie.MeasuredComplex

/** The result of a call with measured inputs: value, standard deviation, gradient. */
typealias MeasuredResult = com.ricemath.mie.MeasuredResult

/** The error of a failed call: fields `kind`, `field` and `reason`. */
typealias MieException = com.ricemath.mie.MieException

/**
 * An exact input.
 *
 * @param x the value
 * @return the value with standard deviation zero
 */
fun exact(x: Double): Measured = Measured.exact(x)

/**
 * An exact complex input.
 *
 * @param value the value
 * @return the value with both standard deviations zero
 */
fun exact(value: Complex): MeasuredComplex = MeasuredComplex.exact(value)

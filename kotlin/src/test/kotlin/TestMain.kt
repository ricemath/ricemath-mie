import com.ricemath.mie.kotlin.Complex
import com.ricemath.mie.kotlin.ComplexF32
import com.ricemath.mie.kotlin.Measured
import com.ricemath.mie.kotlin.MeasuredComplex
import com.ricemath.mie.kotlin.MeasuredResult
import com.ricemath.mie.MieException
import com.ricemath.mie.kotlin.coefficients
import com.ricemath.mie.kotlin.errorKind
import com.ricemath.mie.kotlin.errorKindName
import com.ricemath.mie.kotlin.qExt
import com.ricemath.mie.kotlin.sizeParameter
import com.ricemath.mie.kotlin.version
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.sqrt

private val WRAPPER_DIR = Path.of("kotlin/src/main/kotlin/com/ricemath/mie/kotlin")
private val HEADERS = listOf("capi/include/ricemath_mie.h", "capi/include/ricemath_mie_uncertain.h")

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String =
    Regex("_([a-z0-9])").replace(name) { it.groupValues[1].uppercase() }

private fun headerNames(): List<String> {
    val found = sortedSetOf<String>()
    for (header in HEADERS) {
        Regex("\\b(rm_[a-z0-9_]+)\\s*\\(").findAll(Files.readString(Path.of(header)))
            .forEach { found.add(it.groupValues[1]) }
    }
    return found.toList()
}

private fun wrapperText(): String =
    Files.list(WRAPPER_DIR).use { files ->
        files.filter { it.toString().endsWith(".kt") }.sorted().map { Files.readString(it) }.toList()
    }.joinToString("\n")

private fun functionNames(): List<String> =
    Regex("(?m)^fun (\\w+)\\(").findAll(Files.readString(WRAPPER_DIR.resolve("Functions.kt"))).map { it.groupValues[1] }.distinct().toList()

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function name found in the C headers")
    val text = wrapperText()
    val lines = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
    val listed = lines.associate { line ->
        val parts = line.split("\t")
        check(parts.size == 2 && parts[1].isNotBlank(), "bad line in not-in-this-package.tsv: $line")
        parts[0] to parts[1]
    }
    val missing = names.filter { !text.contains("`$it`") && it !in listed }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val stale = listed.keys.filter { it !in names || text.contains("`$it`") }
    check(stale.isEmpty(), "not-in-this-package.tsv names a function that is absent or wrapped: $stale")
    println("coverage: ${names.size - listed.size} C functions have a Kotlin call, " +
        "${listed.size} are listed with a reason")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("package: in preparation"), "the page says that the package is in preparation")
    check(text.contains("## Release notes") && text.contains("<!-- user-page -->"), "page structure")
    for (name in functionNames()) {
        check(text.contains("### $name\n"), "page has no section for $name")
        check(text.contains("| `$name` |"), "page has no table line for $name")
    }
    for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }) {
        val name = line.split("\t")[0]
        check(text.contains("`$name`"), "page does not name $name")
    }
    println("page: sections and table lines for ${functionNames().size} functions")
}

private fun errors() {
    try {
        qExt(0.0, Complex(1.33, 0.0))
        throw AssertionError("invalid x accepted")
    } catch (error: MieException) {
        check(error.kind == MieException.Kind.INVALID_INPUT && error.field == "x", "invalid input detail")
        check(error.message!!.contains(error.reason), "error message")
    }
    val sentinel = doubleArrayOf(17.0, 19.0)
    try {
        coefficients(2.0, Complex(1.5, 0.0), sentinel, DoubleArray(0))
        throw AssertionError("short buffer accepted")
    } catch (error: MieException) {
        check(sentinel[0] == 17.0 && sentinel[1] == 19.0, "failed call changed the output")
    }
    check(errorKind(257) == MieException.Kind.INVALID_INPUT, "errorKind")
    check(errorKindName(257) == "invalid_input", "errorKindName")
    check(version().isNotBlank(), "version")
    check(sizeParameter(radius = 0.5, wavelength = 0.55) == sizeParameter(0.5, 0.55, 1.0), "default")
    check(sizeParameter(radius = 0.5f, wavelength = 0.55f) == sizeParameter(0.5f, 0.55f, 1.0f), "float")
    val r = sizeParameter(Measured(0.5, 0.01), com.ricemath.mie.kotlin.exact(0.55))
    check(r.isAvailable && r.stdDev() > 0.0 && r.value() == sizeParameter(0.5, 0.55), "measured")
    try {
        Measured(1.0, -1.0)
        throw AssertionError("negative standard deviation accepted")
    } catch (error: MieException) {
        check(error.field == "std_dev", "std_dev field")
    }
    println("errors: OK")
}

private val functions: List<Method> by lazy {
    Class.forName("com.ricemath.mie.kotlin.FunctionsKt").declaredMethods.filter { !it.isSynthetic }
}

private fun method(name: String, single: Boolean): Method =
    functions.firstOrNull {
        it.name == camel(name) && it.parameterCount > 0 && it.parameterTypes[0] in
            (if (single) listOf(Float::class.javaPrimitiveType, FloatArray::class.java, ComplexF32::class.java)
            else listOf(Double::class.javaPrimitiveType, DoubleArray::class.java, Complex::class.java))
    } ?: throw AssertionError("missing overload $name $single")

private fun number(bits: String): Double = java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(bits, 16))

private fun scalar(v: Double, single: Boolean): Any = if (single) v.toFloat() else v

private fun array(v: DoubleArray, single: Boolean): Any = if (single) FloatArray(v.size) { v[it].toFloat() } else v

private fun complex(re: Double, im: Double, single: Boolean): Any =
    if (single) ComplexF32(re.toFloat(), im.toFloat()) else Complex(re, im)

private fun element(a: Any, i: Int): Double = if (a is FloatArray) a[i].toDouble() else (a as DoubleArray)[i]

private fun fixtureArgs(f: Method, name: String, input: DoubleArray, single: Boolean): List<Any> {
    val args = mutableListOf<Any>()
    if (name.startsWith("mean_")) {
        val n = input[2].toInt()
        args.add(array(input.copyOfRange(3, 3 + n), single))
        args.add(array(input.copyOfRange(3 + n, input.size), single))
        args.add(complex(input[0], input[1], single))
        return args
    }
    var at = 0
    for (type in f.parameterTypes) {
        if (type == Double::class.javaPrimitiveType || type == Float::class.javaPrimitiveType) {
            args.add(scalar(input[at++], single))
        } else if (type == Complex::class.java || type == ComplexF32::class.java) {
            args.add(complex(input[at], input[at + 1], single))
            at += 2
        } else {
            val count = try { (if (single) com.ricemath.mie.kotlin.terms(input[0].toFloat())
                else com.ricemath.mie.kotlin.terms(input[0])).toInt() } catch (e: MieException) { 0 }
            args.add(array(DoubleArray(2 * count), single))
        }
    }
    return args
}

private fun fixtureActual(result: Any?, args: List<Any>, select: String): DoubleArray {
    if (select != "") {
        val parts = select.split(":")
        val output = args[if (parts[1] == "a" || parts[1] == "c") 2 else 3]
        val index = 2 * (parts[0].toInt() - 1)
        return doubleArrayOf((result as Number).toDouble(), element(output, index), element(output, index + 1))
    }
    return when (result) {
        is Complex -> doubleArrayOf(result.re(), result.im())
        is ComplexF32 -> doubleArrayOf(result.re().toDouble(), result.im().toDouble())
        else -> doubleArrayOf((result as Number).toDouble())
    }
}

private fun replayRow(row: List<String>) {
    val single = row[1] == "f32"
    val name = row[2]
    val f = method(name.removeSuffix("_f32"), single)
    val input = row[4].split(",").map { number(it) }.toDoubleArray()
    val args = fixtureArgs(f, name, input, single)
    val code = row[6].toInt()
    val result: Any?
    try {
        result = f.invoke(null, *args.toTypedArray())
    } catch (failure: InvocationTargetException) {
        val error = failure.cause as? MieException ?: throw failure
        check(code != 0, "unexpected native error $error")
        check(error.kind == errorKind(code), "error kind")
        check(error.field == (if (row[8] == "-") "" else row[8]), "error field ${error.field}")
        return
    }
    check(code == 0, "missing native error $code")
    val select = if (name.endsWith("coefficients") && row[5] != "-") row[5] else ""
    val actual = if (name.endsWith("coefficients") && row[5] == "-") {
        val n = (result as Number).toInt()
        DoubleArray(1 + 4 * n) { i ->
            when {
                i == 0 -> n.toDouble()
                i <= 2 * n -> element(args[2], i - 1)
                else -> element(args[3], i - 1 - 2 * n)
            }
        }
    } else fixtureActual(result, args, select)
    val expected = row[7].split(",")
    check(actual.size == expected.size, "result length")
    for (i in actual.indices) {
        check(java.lang.Double.doubleToLongBits(actual[i]) == java.lang.Double.doubleToLongBits(number(expected[i])),
            "bits at $i: ${actual[i]} expected ${number(expected[i])}")
    }
}

private fun replayFixtures(path: String, covered: MutableSet<String>) {
    var count = 0
    var end = false
    for (line in Files.readAllLines(Path.of(path))) {
        check(!end, "record after END")
        if (line.startsWith("END ")) {
            check(count == line.substring(4).toInt(), "END count")
            end = true
            continue
        }
        val row = line.split("\t")
        check(row.size == 9 && row[0] == "R", "invalid replay record")
        try { replayRow(row) } catch (e: Throwable) { throw AssertionError("${row[1]} ${row[2]} ${row[3]}", e) }
        covered.add(camel(row[2].removeSuffix("_f32")))
        count++
    }
    check(end && count > 0, "incomplete replay stream")
    println("replay: $path: $count rows, identical result bits and errors, double and float")
}

private fun measuredCall(name: String, v: DoubleArray, u: DoubleArray, propagate: Boolean): List<MeasuredResult> {
    val m = v.indices.map { Measured(v[it], u[it]) }
    val base = camel(name.removeSuffix("_re").removeSuffix("_im"))
    val all = Class.forName("com.ricemath.mie.kotlin.FunctionsKt").declaredMethods.filter { !it.isSynthetic }
    val method: Method
    val args: List<Any?>
    if (propagate) {
        method = all.first { it.name == base + "Propagate" }
        args = listOf(v, u, null)
    } else {
        method = all.first { it.name == base && it.parameterTypes.firstOrNull() in
            listOf(Measured::class.java, MeasuredComplex::class.java) }
        var at = 0
        args = method.parameterTypes.map { type ->
            if (type == MeasuredComplex::class.java) { at += 2; MeasuredComplex(m[at - 2], m[at - 1]) } else m[at++]
        }
    }
    val out = method.invoke(null, *args.toTypedArray())
    @Suppress("UNCHECKED_CAST")
    return if (out is Array<*>) (out as Array<MeasuredResult>).toList() else listOf(out as MeasuredResult)
}

private fun replayUncertain(path: String, covered: MutableSet<String>) {
    var rows = 0
    for (line in Files.readAllLines(Path.of(path))) {
        if (line.isEmpty() || line.startsWith("#")) continue
        val f = line.split("\t")
        val v = f[1].split(";").map { it.toDouble() }.toDoubleArray()
        val index = f[2].toInt()
        val want = f[3].toDouble()
        val u = DoubleArray(v.size) { 0.01 * abs(v[it]) }
        for (propagate in listOf(false, true)) {
            val all = measuredCall(f[0], v, u, propagate)
            val result = if (f[0] == "relative_index_im") all[1] else all[0]
            check(result.isAvailable, "$line available")
            val g = result.gradient()
            check(abs(g[index] - want) <= 1e-9 * max(abs(want), 1e-12), "$line gradient ${g[index]}")
            var variance = 0.0
            for (i in g.indices) variance += g[i] * g[i] * u[i] * u[i]
            check(abs(result.stdDev() - sqrt(variance)) <= 1e-9 * max(sqrt(variance), 1e-300),
                "$line stdDev ${result.stdDev()}")
            check(result.value().isFinite(), "$line value")
        }
        covered.add(camel(f[0].removeSuffix("_re").removeSuffix("_im")))
        rows++
    }
    check(rows > 40, "rows $rows")
    println("replay: $path: $rows reference rows agree through the measured calls and the Propagate calls")
}

private fun replay(files: List<String>) {
    check(files.size == 3, "usage: replay <fixture_results> <extended_results> <uncertain_reference>")
    val covered = mutableSetOf<String>()
    replayFixtures(files[0], covered)
    replayFixtures(files[1], covered)
    replayUncertain(files[2], covered)
    val without = functionNames().filter {
        it !in covered && it.removeSuffix("Propagate") !in covered
    }
    for (name in without) println("no replay data: $name (no row in the replay files for this function)")
    println("replay: ${functionNames().size - without.size} functions replayed, ${without.size} without data")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("usage: TestMainKt coverage|replay|errors|page")
    }
}

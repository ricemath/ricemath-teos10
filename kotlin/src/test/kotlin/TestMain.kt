import com.ricemath.teos10.kotlin.Bulk
import com.ricemath.teos10.kotlin.ErrorKind
import com.ricemath.teos10.kotlin.Measured
import com.ricemath.teos10.kotlin.Teos10
import com.ricemath.teos10.kotlin.Teos10Exception
import com.ricemath.teos10.kotlin.Uncertain
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.pow
import kotlin.math.sqrt

private const val SPREAD = 0.01
private const val AIR_ROWS = 110
private val HEADERS = listOf(
    "ricemath_teos10.h", "ricemath_teos10_bulk.h", "ricemath_teos10_measured.h",
    "ricemath_teos10_propagate.h", "ricemath_teos10_uncertain.h",
)
private val seen = mutableSetOf<String>()

private fun fail(what: String): Nothing = throw IllegalStateException(what)

private fun camel(s: String): String {
    val parts = s.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun num(s: String): Double = when (s.lowercase()) {
    "nan" -> Double.NaN
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun wrapperMethods(): List<Method> = Teos10::class.java.declaredMethods.filter {
    java.lang.reflect.Modifier.isPublic(it.modifiers) && java.lang.reflect.Modifier.isStatic(it.modifiers)
}

// Reads the function names from the C headers, as they are now.
private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    val pattern = Regex("\\b(rm_teos10_[a-z0-9_]+)\\(")
    for (h in HEADERS) {
        for (line in Files.readAllLines(Path.of("capi/include", h))) {
            if (line.trimStart().startsWith("*") || line.trimStart().startsWith("/*") ||
                line.trimStart().startsWith("//") || line.trimStart().startsWith("#")
            ) {
                continue
            }
            pattern.findAll(line).forEach { names.add(it.groupValues[1]) }
        }
    }
    return names.toList()
}

private fun coverage() {
    val dir = Path.of("kotlin/src/main/kotlin/com/ricemath/teos10/kotlin")
    val source = Files.list(dir).use { files ->
        files.filter { it.toString().endsWith(".kt") }.map { Files.readString(it) }
            .toList().joinToString("\n")
    }
    val reasons = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { it.substringBefore('\t') to it.substringAfter('\t', "") }
    val names = headerNames()
    if (names.isEmpty()) fail("coverage: no function found in the C headers")
    val missing = names.filter { n ->
        !Regex("\\b" + Regex.escape(n) + "\\b").containsMatchIn(source) &&
            reasons[n].isNullOrBlank()
    }
    val stale = reasons.keys.filter { it !in names }
    println("coverage: ${names.size} C functions, ${reasons.size} with a reason, " +
        "${missing.size} missing")
    if (missing.isNotEmpty()) fail("coverage: no Kotlin call and no reason for " + missing.joinToString())
    if (stale.isNotEmpty()) fail("coverage: the reason file names unknown functions " + stale.joinToString())
}

private fun find(name: String, f32: Boolean, args: Int): Method? {
    val want = if (f32) Float::class.javaPrimitiveType else Double::class.javaPrimitiveType
    return wrapperMethods().firstOrNull { m ->
        m.name == name && m.parameterCount == args && m.returnType == want &&
            m.parameterTypes.all { it == want || it == Int::class.javaPrimitiveType }
    }
}

private fun replayFile(file: String, f32: Boolean, failures: MutableList<String>): Int {
    val col = HashMap<String, Int>()
    val eps = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
    var rows = 0
    for (line in Files.readAllLines(Path.of("tests/fixtures", file))) {
        if (line.startsWith("#")) continue
        val c = line.split("\t")
        if (c[0] == "function") {
            c.forEachIndexed { i, n -> col[n] = i }
            continue
        }
        rows++
        val variant = c[col.getValue("variant")]
        val args = ArrayList<Any>()
        if (variant != "-") variant.split(",").forEach { args.add(it.toInt()) }
        for (i in 1..7) {
            val s = c[col.getValue("a$i")]
            if (s != "-") args.add(if (f32) num(s).toFloat() else num(s))
        }
        val at = "$file ${c[0]} $variant $args"
        val m = find(camel(c[0]), f32, args.size)
        if (m == null) {
            failures.add("$at: no Kotlin function")
            continue
        }
        seen.add(m.name)
        checkRow(at, m, args, c, col, f32 to eps, failures)
    }
    return rows
}

private fun checkRow(
    at: String,
    m: Method,
    args: List<Any>,
    c: List<String>,
    col: Map<String, Int>,
    form: Pair<Boolean, Double>,
    failures: MutableList<String>,
) {
    var result: Any? = null
    var thrown: Teos10Exception? = null
    try {
        result = m.invoke(null, *args.toTypedArray())
    } catch (e: InvocationTargetException) {
        thrown = e.cause as? Teos10Exception
        if (thrown == null) {
            failures.add("$at: ${e.cause}")
            return
        }
    }
    val error = c[col.getValue("error")]
    if (error != "-") {
        val want = if (error == "NoValue") ErrorKind.NO_VALUE else ErrorKind.INVALID_INPUT
        if (thrown == null || thrown.kind() != want) {
            failures.add("$at: expected $error got ${thrown ?: result}")
        }
        return
    }
    if (thrown != null) {
        failures.add("$at: unexpected $thrown")
        return
    }
    val y = (result as Number).toDouble()
    val o = num(c[col.getValue("o")])
    val unit = num(c[col.getValue("k")]) * form.second * num(c[col.getValue("scale")])
    if (!(abs(y - o) <= unit)) failures.add("$at: y=$y o=$o bound=$unit")
    val xs = c[col.getValue("x")]
    if (xs != "-") {
        val x = num(xs)
        if (!(abs(y - x) <= unit + abs(x - o))) failures.add("$at: y=$y x=$x (route X)")
    }
}

private fun replayAir(f32: Boolean, failures: MutableList<String>): Int {
    val file = Path.of("tests/data", if (f32) "freezing_air_f32.tsv" else "freezing_air.tsv")
    val eps = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
    var rows = 0
    for (line in Files.readAllLines(file)) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val c = line.split("\t")
        val m = find(camel(c[0]), f32, 3) ?: fail("no Kotlin function for ${c[0]}")
        seen.add(m.name)
        val args: List<Any> = (1..3).map { if (f32) num(c[it]).toFloat() else num(c[it]) }
        rows++
        try {
            val y = (m.invoke(null, *args.toTypedArray()) as Number).toDouble()
            if (c[4] != "-" || !(abs(y - num(c[5])) <= num(c[7]) * eps * num(c[6]))) {
                failures.add("$line: got $y")
            }
        } catch (e: InvocationTargetException) {
            val t = e.cause as? Teos10Exception
            if (t == null || c[4] != "InvalidInput:" + t.field() || t.kind() != ErrorKind.INVALID_INPUT) {
                failures.add("$line: ${e.cause}")
            }
        }
    }
    if (rows != AIR_ROWS) failures.add("$file: expected $AIR_ROWS rows, got $rows")
    return rows
}

private fun findMeasured(name: String, measured: Int, ints: Int): Method? =
    wrapperMethods().firstOrNull { m ->
        m.name == name && m.returnType == Uncertain::class.java &&
            m.parameterCount == measured + ints &&
            m.parameterTypes.count { it == Measured::class.java } == measured &&
            m.parameterTypes.count { it == Int::class.javaPrimitiveType } == ints
    }

private fun uncertainReference(): Int {
    val lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))
    var count = 0
    for (line in lines.drop(2)) {
        val f = line.split("\t")
        var fn = f[0]
        val sw = fn.startsWith("sw:")
        var orders = listOf<Int>()
        if (sw) {
            fn = fn.substring(3)
        } else if (fn.startsWith("gibbs_ice_")) {
            orders = fn.substring(10).split("_").map { it.toInt() }
            fn = "gibbs_ice"
        }
        val nIn = if (sw || fn == "pt_from_t_ice") 3 else 2
        val m = findMeasured(camel(fn), nIn, orders.size) ?: fail("no Measured function for ${f[0]}")
        seen.add(m.name)
        val want = DoubleArray(nIn) { f[5 + it].toDouble() }
        val scale = want.maxOf { abs(it) }
        val call = ArrayList<Any>(orders)
        for (i in 0 until nIn) call.add(Measured(f[1 + i].toDouble(), SPREAD))
        val r = m.invoke(null, *call.toTypedArray()) as Uncertain
        var variance = 0.0
        for (i in 0 until nIn) {
            if (abs(r.gradient[i] - want[i]) > 1e-9 * abs(want[i]) + 1e-11 * scale) {
                fail("$line: gradient ${r.gradient[i]} against ${want[i]}")
            }
            variance += want[i] * want[i] * SPREAD * SPREAD
        }
        val wantValue = f[4].toDouble()
        if (abs(r.value - wantValue) > 1e-9 * abs(wantValue) + 1e-12) {
            fail("$line: value ${r.value} against $wantValue")
        }
        val wantStd = sqrt(variance)
        if (abs(r.stdDev - wantStd) > 1e-9 * wantStd + 1e-11 * scale * SPREAD) {
            fail("$line: stdDev ${r.stdDev} against $wantStd")
        }
        count++
    }
    if (count == 0) fail("uncertain reference: no row")
    return count
}

private fun replay() {
    val failures = mutableListOf<String>()
    val rows = replayFile("values.tsv", false, failures) + replayFile("values_f32.tsv", true, failures) +
        replayAir(false, failures) + replayAir(true, failures)
    failures.take(20).forEach { println("FAIL $it") }
    println("replay: $rows rows, ${failures.size} failures")
    if (failures.isNotEmpty() || rows == 0) fail("replay: ${failures.size} failures")
    val measured = uncertainReference()
    println("replay: uncertain reference $measured rows")
    val names = wrapperMethods().map { it.name }.filter { !it.contains('$') }.toSortedSet()
    val without = names - seen - setOf("version", "rhoTPropagate")
    println("replay: ${seen.size} functions replayed")
    for (n in without) println("NO-REPLAY-DATA $n: no row in the replay files")
}

private fun errors() {
    try {
        Teos10.rhoT(sa = -1.0, t = 10.0, p = 0.0)
        fail("errors: a negative salinity gave a value")
    } catch (e: Teos10Exception) {
        if (e.kind() != ErrorKind.INVALID_INPUT || e.field() != "sa") fail("errors: wrong error $e")
        println("errors: ${e.kind()} in ${e.field()}: ${e.reason()}")
    }
    try {
        Measured(35.0, -1.0).let { Teos10.rhoT(it, Measured(10.0), Measured(0.0)) }
        fail("errors: a negative standard deviation gave a value")
    } catch (e: Teos10Exception) {
        if (e.kind() != ErrorKind.INVALID_STD_DEV) fail("errors: wrong kind ${e.kind()}")
    }
}

private fun calls() {
    val plain = Teos10.rhoT(sa = 35.0, t = 10.0, p = 1000.0)
    val u = Teos10.rhoT(Measured(35.0, 0.01), Measured(10.0), Measured(1000.0))
    if (u.value != plain || !u.available || u.gradient.size != 3) fail("calls: Measured form differs")
    val sa = doubleArrayOf(35.0, 34.0)
    val out = DoubleArray(2)
    Bulk.call("rho_t", arrayOf(sa, doubleArrayOf(10.0), doubleArrayOf(1000.0)), out, IntArray(2))
    if (out[0] != plain) fail("calls: bulk row 0 ${out[0]} against $plain")
    val a = Teos10.ptFromT(sa = 35.0, t = 10.0, p = 1000.0)
    if (a != Teos10.ptFromT(35.0, 10.0, 1000.0, 0.0)) fail("calls: default pRef is not 0")
    if (Teos10.version().isEmpty()) fail("calls: empty version")
    println("calls: ok")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    if (text.contains("<!-- package: in preparation -->")) fail("page: still marked in preparation")
    if (!text.contains("## Release notes")) fail("page: no Release notes")
    val names = wrapperMethods().map { it.name }.filter { !it.contains('$') }.toSortedSet()
    val absent = names.filter { !text.contains("| `$it` |") }
    if (absent.isNotEmpty()) fail("page: no table line for " + absent.joinToString())
    for (needed in listOf("`Bulk.call`", "`Bulk.callWithStats`", "not-in-this-package.tsv")) {
        if (!text.contains(needed)) fail("page: missing $needed")
    }
    println("page: ok, ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "calls" -> calls()
        "page" -> page()
        else -> fail("unknown test: $name (coverage, replay, errors, calls, page)")
    }
}

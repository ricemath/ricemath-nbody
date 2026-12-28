// Tests of the Kotlin package. Run from the repository root: TestMain <coverage|replay|errors|page>.
// A failure throws an exception, so the exit code of the process is not 0.
import com.ricemath.nbody.kotlin.CenterOfMass
import com.ricemath.nbody.kotlin.CenterOfMassF32
import com.ricemath.nbody.kotlin.ClosestApproach
import com.ricemath.nbody.kotlin.ClosestPair
import com.ricemath.nbody.kotlin.ErrorKind
import com.ricemath.nbody.kotlin.HenonUnits
import com.ricemath.nbody.kotlin.HenonUnitsF32
import com.ricemath.nbody.kotlin.JacobiResult
import com.ricemath.nbody.kotlin.JacobiResultF32
import com.ricemath.nbody.kotlin.Measured
import com.ricemath.nbody.kotlin.NBodyException
import com.ricemath.nbody.kotlin.UncertainValue
import com.ricemath.nbody.kotlin.UnitSystemValue
import com.ricemath.nbody.kotlin.accelerations
import com.ricemath.nbody.kotlin.changeoverWeight
import com.ricemath.nbody.kotlin.changeoverWeightDerivative
import com.ricemath.nbody.kotlin.closestPair
import com.ricemath.nbody.kotlin.henonUnitsHm86
import com.ricemath.nbody.kotlin.henonUnitsHm86Propagate
import com.ricemath.nbody.kotlin.hillRadius
import com.ricemath.nbody.kotlin.hillRadiusPropagate
import com.ricemath.nbody.kotlin.mutualHillRadius
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier

private val facade = Class.forName("com.ricemath.nbody.kotlin.Functions")
private val called = sortedSetOf<String>()

private fun must(ok: Boolean, message: () -> String) {
    if (!ok) throw AssertionError(message())
}

private fun number(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun numbers(s: String): DoubleArray =
    if (s == "-" || s.isEmpty()) DoubleArray(0) else s.split(",").map(::number).toDoubleArray()

private fun precision(values: DoubleArray, single: Boolean): Any =
    if (single) FloatArray(values.size) { values[it].toFloat() } else values.clone()

private fun scalar(value: Double, single: Boolean): Any = if (single) value.toFloat() else value

private fun state(pos: DoubleArray, vel: DoubleArray): DoubleArray {
    val out = DoubleArray(pos.size + vel.size)
    for (j in 0 until pos.size / 3) {
        for (c in 0 until 3) {
            out[6 * j + c] = pos[3 * j + c]
            out[6 * j + 3 + c] = vel[3 * j + c]
        }
    }
    return out
}

private fun flatten(value: Any?): DoubleArray = when (value) {
    is DoubleArray -> value
    is FloatArray -> DoubleArray(value.size) { value[it].toDouble() }
    is Number -> doubleArrayOf(value.toDouble())
    is ClosestPair -> doubleArrayOf(value.first.toDouble(), value.second.toDouble(), value.distance)
    is ClosestApproach -> doubleArrayOf(value.time, value.distance)
    is CenterOfMass -> value.position + value.velocity
    is CenterOfMassF32 -> flatten(value.position) + flatten(value.velocity)
    is JacobiResult -> state(value.position, value.velocity)
    is JacobiResultF32 -> state(flatten(value.position), flatten(value.velocity))
    is HenonUnits -> doubleArrayOf(value.length, value.mass, value.time)
    is HenonUnitsF32 -> doubleArrayOf(value.length.toDouble(), value.mass.toDouble(), value.time.toDouble())
    else -> throw AssertionError("unknown result $value")
}

private fun typeOf(a: Any): Class<*> = when (a) {
    is Double -> Double::class.javaPrimitiveType!!
    is Float -> Float::class.javaPrimitiveType!!
    is Long -> Long::class.javaPrimitiveType!!
    is Int -> Int::class.javaPrimitiveType!!
    else -> a.javaClass
}

/** Calls a function of the Kotlin package by its name, with the exact argument types. */
private fun invoke(name: String, vararg args: Any): Any? {
    called.add(name)
    try {
        return facade.getMethod(name, *args.map(::typeOf).toTypedArray()).invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun camel(snake: String): String =
    Regex("_([a-z0-9])").replace(snake) { it.groupValues[1].uppercase() }

private fun replayCall(function: String, label: String, arguments: String, system: DoubleArray, single: Boolean): DoubleArray {
    val n = system.size / 7
    val mu = DoubleArray(n) { system[7 * it] }
    var pos = DoubleArray(3 * n) { system[7 * (it / 3) + 1 + it % 3] }
    var vel = DoubleArray(3 * n) { system[7 * (it / 3) + 4 + it % 3] }
    if (label == "short_pos") pos = pos.copyOf(maxOf(0, pos.size - 3))
    if (label == "short_vel") vel = vel.copyOf(maxOf(0, vel.size - 3))
    val m = precision(mu, single)
    val p = precision(pos, single)
    val v = precision(vel, single)
    val args = numbers(arguments)
    val name = camel(function)
    fun s(i: Int) = scalar(args[i], single)
    fun part(from: Int) = precision(args.copyOfRange(from, from + 3), single)
    return when (function) {
        "accelerations" -> flatten(invoke(name, m, p, s(0)))
        "energy", "virial_ratio" -> flatten(invoke(name, m, p, v, s(0)))
        "momentum" -> flatten(invoke(name, m, v))
        "angular_momentum", "center_of_mass", "to_jacobi", "from_jacobi" -> flatten(invoke(name, m, p, v))
        "to_center_of_mass_frame" -> {
            invoke(name, m, p, v)
            state(flatten(p), flatten(v))
        }
        "min_free_fall_time" -> flatten(invoke(name, m, p))
        "min_crossing_time" -> flatten(invoke(name, p, v))
        "closest_pair" -> flatten(invoke(name, p))
        "hill_radius" -> flatten(invoke(name, s(0), s(1), s(2), s(3)))
        "linear_closest_approach" -> flatten(invoke(name, part(0), part(3), part(6), part(9), s(12)))
        "leapfrog_kdk", "leapfrog_dkd", "yoshida4", "yoshida6", "triple_jump6", "triple_jump8" -> {
            invoke(name, m, p, v, s(0), s(1), args[2].toLong())
            state(flatten(p), flatten(v))
        }
        else -> throw AssertionError("unhandled reference function $function")
    }
}

private fun fixtureReplay(skipped: MutableList<String>) {
    val systems = HashMap<String, DoubleArray>()
    for (line in File("tests/fixtures/systems.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("system")) continue
        val f = line.split("\t")
        systems[f[0]] = numbers(f[2])
    }
    var checked = 0
    for (single in listOf(false, true)) {
        val files = if (single) listOf("cases_f32.tsv", "yoshida6_f32.tsv") else listOf("cases.tsv", "yoshida6.tsv")
        val lines = files.flatMap { File("tests/fixtures/$it").readLines() }
        var previous = ""
        var result: DoubleArray? = null
        var fault: NBodyException? = null
        var skip = false
        for (line in lines) {
            if (line.startsWith("#") || line.startsWith("function")) continue
            val f = line.split("\t")
            val key = listOf(f[0], f[1], f[2], f[3]).joinToString("/")
            if (key != previous) {
                result = null
                fault = null
                skip = f[1] == "short_acc" || f[1] == "short_out"
                if (!skip) {
                    try {
                        result = replayCall(f[0], f[1], f[2], systems[f[3]] ?: DoubleArray(0), single)
                    } catch (e: NBodyException) {
                        fault = e
                    }
                }
                previous = key
            }
            if (skip) {
                skipped.add("$key: the work array is private in the public API")
                continue
            }
            if (f[5] != "-") {
                must(fault != null) { "$key expected ${f[5]}" }
                if (f[5].startsWith("InvalidInput:")) {
                    must(fault!!.kind() == ErrorKind.INVALID_INPUT && fault.field() == f[5].substring(13)) { "$key: $fault" }
                } else {
                    must(fault!!.kind() == ErrorKind.NO_VALUE) { "$key: $fault" }
                }
            } else {
                must(fault == null && result != null) { "$key: $fault" }
                val got = result!![f[4].toInt()]
                val want = number(f[6])
                val bound = number(f[8]) * Math.scalb(1.0, if (single) -23 else -52) * number(f[7])
                must(got.isFinite() && Math.abs(got - want) <= bound) { "$key[${f[4]}] $got != $want bound $bound" }
                if (f[9] != "-") {
                    must(Math.abs(got - number(f[9])) <= bound + Math.abs(number(f[9]) - want)) { "$key route X" }
                }
            }
            checked++
        }
    }
    println("fixtureReplay: PASS ($checked O/X and error rows)")
}

private fun data(name: String): List<DoubleArray> =
    File("tests/data/$name.tsv").readLines().filter { !it.startsWith("#") && it.isNotBlank() }
        .map { numbers(it.replace('\t', ',')) }

private fun close(got: Double, want: Double, bound: Double, label: String) {
    must(got.isFinite() && Math.abs(got - want) <= bound) { "$label: $got != $want" }
}

private fun treeReference() {
    val rows = data("tree")
    val mu = DoubleArray(rows.size) { rows[it][0] }
    val pos = DoubleArray(3 * rows.size) { rows[it / 3][1 + it % 3] }
    for (single in listOf(false, true)) {
        val m = precision(mu, single)
        val p = precision(pos, single)
        val eps = scalar(0.05, single)
        for (method in listOf("accelerationsTiledNhp07", "accelerationsTreeBh86")) {
            for (tile in listOf(1, 5, 48, 1000)) {
                val last: Any = if (method.contains("Tiled")) tile.toLong() else scalar(1e-10, single)
                val got = flatten(invoke(method, m, p, eps, last))
                for (j in rows.indices) {
                    val r = rows[j]
                    val norm = Math.sqrt(r[4] * r[4] + r[5] * r[5] + r[6] * r[6])
                    var error = 0.0
                    for (c in 0 until 3) error = Math.hypot(error, got[3 * j + c] - r[4 + c])
                    must(error / norm < (if (single) 2e-5 else 1e-12)) { "$method reference body $j" }
                }
            }
        }
    }
    val size = invoke("treeNodeSize") as Long
    val align = invoke("treeNodeAlign") as Long
    must(size % align == 0L) { "f64 tree layout" }
    val sizeF = invoke("treeNodeSizeF32") as Long
    val alignF = invoke("treeNodeAlignF32") as Long
    must(sizeF % alignF == 0L) { "f32 tree layout" }
    println("treeReference: PASS")
}

private fun unitReference() {
    val rows = data("units")
    val n = rows.size - 1
    val mu = DoubleArray(n) { rows[it][0] }
    val pos = DoubleArray(3 * n) { rows[it / 3][1 + it % 3] }
    val vel = DoubleArray(3 * n) { rows[it / 3][4 + it % 3] }
    for (single in listOf(false, true)) {
        val m = precision(mu, single)
        val p = precision(pos, single)
        val v = precision(vel, single)
        val unit = flatten(invoke("toHenonHm86", m, p, v))
        val tol = if (single) 2e-5 else 1e-12
        val ref = rows[n]
        val order = intArrayOf(1, 0, 2)
        for (j in 0 until 3) close(unit[j], ref[order[j]], tol * Math.abs(unit[j]), "unit size")
        val scaledMu = flatten(m).clone()
        val scaledPos = flatten(p).clone()
        val scaledVel = flatten(v).clone()
        for (j in 0 until n) {
            close(scaledMu[j], rows[j][7], tol * maxOf(1e-3, Math.abs(rows[j][7])), "scaled mass")
            for (c in 0 until 3) {
                close(scaledPos[3 * j + c], rows[j][8 + c], tol * maxOf(1e-3, Math.abs(rows[j][8 + c])), "scaled position")
                close(scaledVel[3 * j + c], rows[j][11 + c], tol * maxOf(1e-3, Math.abs(rows[j][11 + c])), "scaled velocity")
            }
        }
        val length = scalar(unit[0], single)
        val mass = scalar(unit[1], single)
        val time = scalar(unit[2], single)
        val computed = flatten(invoke("henonUnitsHm86", mass, length, scalar(1.0, single)))
        for (j in 0 until 3) close(computed[j], unit[j], tol * Math.abs(unit[j]), "Henon constructor")
        invoke("toPhysical", length, mass, time, p, v)
        invoke("fromPhysical", length, mass, time, p, v)
        for (j in pos.indices) {
            close(flatten(p)[j], scaledPos[j], tol * maxOf(1e-3, Math.abs(scaledPos[j])), "position round trip")
            close(flatten(v)[j], scaledVel[j], tol * maxOf(1e-3, Math.abs(scaledVel[j])), "velocity round trip")
        }
    }
    println("unitReference: PASS")
}

private fun hybridReference() {
    val rows = data("hybrid")
    val n = rows.size
    val mu = DoubleArray(n) { rows[it][1] }
    val pos = DoubleArray(3 * n)
    val vel = DoubleArray(3 * n)
    for (j in 0 until n) {
        pos[3 * j] = rows[j][2]
        pos[3 * j + 1] = rows[j][3]
        vel[3 * j] = rows[j][4]
        vel[3 * j + 1] = rows[j][5]
    }
    val rc = DoubleArray(n) { 0.08 }
    for (single in listOf(false, true)) {
        for (name in listOf("hybridC99", "hybridDll98")) {
            val m = precision(mu, single)
            val p = precision(pos, single)
            val v = precision(vel, single)
            val r = precision(rc, single)
            if (name == "hybridC99") {
                invoke(name, m, p, v, r, scalar(0.1, single), 60L, 8L)
            } else {
                invoke(name, m, p, v, r, scalar(0.1, single), 60L, 3L, 4, scalar(0.5, single))
            }
            val got = flatten(p) + flatten(v)
            val bound = if (single) 1e-4 else 5e-5
            for (j in 0 until n) {
                for (c in 0 until 2) {
                    close(got[3 * j + c], rows[j][6 + c], bound, "$name pos")
                    close(got[3 * n + 3 * j + c], rows[j][8 + c], bound, "$name vel")
                }
            }
        }
    }
    println("hybridReference: PASS")
}

private fun measured(v: DoubleArray, u: DoubleArray) = List(v.size) { Measured(v[it], u[it]) }

private fun relClose(got: Double, want: Double, what: String) {
    val scale = maxOf(Math.abs(want), java.lang.Double.MIN_NORMAL)
    must(Math.abs(got - want) <= 1e-9 * scale) { "$what: got $got, want $want" }
}

private fun uncertainFor(function: String, m: List<Measured>): UncertainValue = when (function) {
    "hill_radius" -> hillRadius(m[0], m[1], m[2], m[3])
    "changeover_weight" -> changeoverWeight(m[0], m[1])
    "changeover_weight_derivative" -> changeoverWeightDerivative(m[0], m[1])
    "mutual_hill_radius" -> mutualHillRadius(m[0], m[1], m[2], m[3], m[4])
    else -> {
        val s: UnitSystemValue = henonUnitsHm86(m[0], m[1], m[2])
        when (function) {
            "henon_units_hm86_length" -> s.length
            "henon_units_hm86_mass" -> s.mass
            else -> s.time
        }
    }
}

private fun plainFor(function: String, v: DoubleArray): Double = when (function) {
    "hill_radius" -> com.ricemath.nbody.kotlin.hillRadius(v[0], v[1], v[2], v[3])
    "changeover_weight" -> com.ricemath.nbody.kotlin.changeoverWeight(v[0], v[1])
    "changeover_weight_derivative" -> com.ricemath.nbody.kotlin.changeoverWeightDerivative(v[0], v[1])
    "mutual_hill_radius" -> com.ricemath.nbody.kotlin.mutualHillRadius(v[0], v[1], v[2], v[3], v[4])
    else -> {
        val p = com.ricemath.nbody.kotlin.henonUnitsHm86(v[0], v[1], v[2])
        when (function) {
            "henon_units_hm86_length" -> p.length
            "henon_units_hm86_mass" -> p.mass
            else -> p.time
        }
    }
}

private fun uncertainReference() {
    called.addAll(listOf("hillRadius", "changeoverWeight", "changeoverWeightDerivative", "mutualHillRadius", "henonUnitsHm86"))
    var rows = 0
    val lines = File("tests/data/uncertain_reference.tsv").readLines()
    for (line in lines.drop(2)) {
        if (line.isBlank()) continue
        val f = line.split("\t")
        val v = numbers(f[2])
        val u = numbers(f[3])
        val grad = numbers(f[5])
        val what = "${f[0]} case ${f[1]}"
        val r = uncertainFor(f[0], measured(v, u))
        val plain = plainFor(f[0], v)
        must(r.available) { "$what: unavailable" }
        must(r.value.toRawBits() == plain.toRawBits()) { "$what: bits" }
        relClose(r.value, f[4].toDouble(), what)
        relClose(r.stdDev, f[6].toDouble(), what)
        must(r.gradient.size == grad.size) { "$what: gradient length" }
        for (i in grad.indices) {
            if (grad[i] == 0.0) must(r.gradient[i] == 0.0) { "$what gradient $i" } else relClose(r.gradient[i], grad[i], "$what gradient $i")
        }
        rows++
    }
    must(rows > 0) { "no row of the uncertain reference" }
    println("uncertainReference: PASS ($rows rows)")
}

private fun listReplayGaps(skipped: List<String>) {
    val wrapped = wrapperNames()
    val covered = called.map { it }.toSet()
    val gaps = wrapped.filter { it.first !in covered }.map { it.first }.distinct()
    for (name in gaps) println("no replay data: $name (no row in the replay files of the Java tests)")
    if (skipped.isNotEmpty()) {
        println("skipped ${skipped.size} rows: the work array is private in the public API (first: ${skipped.first()})")
    }
}

private fun replay() {
    val skipped = ArrayList<String>()
    fixtureReplay(skipped)
    treeReference()
    unitReference()
    hybridReference()
    uncertainReference()
    listReplayGaps(skipped)
}

private fun cName(m: Method): String {
    var name = m.name
    var suffix = ""
    val types = m.parameterTypes
    if (name.endsWith("Propagate")) {
        name = name.dropLast("Propagate".length)
        suffix = "_propagate"
    } else if (types.any { it == Measured::class.java }) {
        suffix = "_u"
    }
    var base = Regex("([a-z0-9])([A-Z])").replace(name, "$1_$2").lowercase()
    val single = base.endsWith("_f32") ||
        types.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java }
    if (single && !base.endsWith("_f32") && suffix.isEmpty()) base += "_f32"
    return "rm_nbody_$base$suffix"
}

private fun wrapperNames(): List<Pair<String, String>> =
    facade.declaredMethods
        .filter { Modifier.isPublic(it.modifiers) && Modifier.isStatic(it.modifiers) && !it.name.contains('$') }
        .map { it.name to cName(it) }

private fun headerNames(): Set<String> {
    val pattern = Regex("\\b(rm_nbody_\\w+)\\s*\\([^;]*\\);")
    val out = sortedSetOf<String>()
    for (file in File("capi/include").listFiles { f -> f.name.endsWith(".h") }!!) {
        pattern.findAll(file.readText()).forEach { out.add(it.groupValues[1]) }
    }
    return out
}

private fun coverage() {
    val expected = headerNames()
    must(expected.isNotEmpty()) { "no C function found in capi/include" }
    val wrapped = wrapperNames().map { it.second }.toSet()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { line ->
            val f = line.split("\t")
            must(f.size == 2 && f[1].isNotBlank()) { "line of not-in-this-package.tsv needs a function and a reason: $line" }
            f[0] to f[1]
        }
    val missing = expected - wrapped - listed.keys
    must(missing.isEmpty()) { "C functions with no Kotlin call and no line in not-in-this-package.tsv: ${missing.sorted()}" }
    val extra = wrapped - expected
    must(extra.isEmpty()) { "Kotlin calls with no C function in the headers: ${extra.sorted()}" }
    val stale = listed.keys.filter { it in wrapped || it !in expected }
    must(stale.isEmpty()) { "lines of not-in-this-package.tsv that are wrong: $stale" }
    println("coverage: PASS (${expected.size} C functions: ${wrapped.size} wrapped, ${listed.size} listed with a reason)")
}

private inline fun <reified T : Throwable> fails(what: String, block: () -> Unit): T {
    try {
        block()
    } catch (e: Throwable) {
        if (e is T) return e
        throw e
    }
    throw AssertionError("$what: no error")
}

private fun errors() {
    val one = doubleArrayOf(1.0, 1.0)
    val pos = doubleArrayOf(0.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    val e1 = fails<NBodyException>("negative mu") { accelerations(mu = doubleArrayOf(1.0, -1.0), pos = pos) }
    must(e1.kind() == ErrorKind.INVALID_INPUT && e1.field() == "mu") { "negative mu: $e1" }
    val e2 = fails<NBodyException>("short pos") { accelerations(one, doubleArrayOf(0.0, 0.0, 0.0, 1.0, 0.0)) }
    must(e2.kind() == ErrorKind.INVALID_INPUT) { "short pos: $e2" }
    val e3 = fails<NBodyException>("negative std_dev") {
        hillRadius(Measured(1.0, -1.0), Measured.exact(0.1), Measured.exact(1e-3), Measured.exact(1.0))
    }
    must(e3.kind() == ErrorKind.BAD_STD_DEV) { "negative std_dev: $e3" }
    val e4 = fails<NBodyException>("infinite std_dev") {
        hillRadiusPropagate(doubleArrayOf(1.0, 0.1, 1e-3, 1.0), doubleArrayOf(0.0, 0.0, Double.POSITIVE_INFINITY, 0.0))
    }
    must(e4.kind() == ErrorKind.BAD_STD_DEV) { "infinite std_dev: $e4" }
    val e5 = fails<NBodyException>("bad correlation") {
        henonUnitsHm86Propagate(
            values = doubleArrayOf(1.0, 1.0, 1.0),
            stdDevs = doubleArrayOf(0.0, 0.0, 0.0),
            corr = arrayOf(doubleArrayOf(1.0, 2.0, 0.0), doubleArrayOf(2.0, 1.0, 0.0), doubleArrayOf(0.0, 0.0, 1.0)),
        )
    }
    must(e5.kind() == ErrorKind.BAD_CORRELATION) { "bad correlation: $e5" }
    val e6 = fails<NBodyException>("e out of range") {
        hillRadius(Measured.exact(1.0), Measured.exact(1.5), Measured.exact(1e-3), Measured.exact(1.0))
    }
    must(e6.kind() == ErrorKind.INVALID_INPUT && e6.field() == "e") { "e out of range: $e6" }
    val near = hillRadius(Measured.exact(1.0), Measured(0.95, 0.05), Measured.exact(1e-3), Measured.exact(1.0))
    must(near.available && near.warnings.size == 1 && near.warnings[0].contains("near_limit")) { "near_limit: ${near.warnings}" }
    val far = hillRadius(Measured.exact(1.0), Measured.exact(0.5), Measured.exact(1e-3), Measured.exact(1.0))
    must(far.warnings.isEmpty()) { "warning inside the range" }
    must(accelerations(one, pos).contentEquals(accelerations(one, pos, softening = 0.0))) { "default softening" }
    val pair = closestPair(doubleArrayOf(0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0))
    must(pair.distance == 1.0 && setOf(pair.first, pair.second) == setOf(0L, 2L)) { "closest pair: $pair" }
    println("errors: PASS")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    must(!text.contains("<!-- package: in preparation -->")) { "the page is still in preparation" }
    for (heading in listOf("## Install", "## Example", "## How to read an error", "## Release notes")) {
        must(text.contains(heading)) { "the page has no section $heading" }
    }
    for (word in listOf("Maven Central", "Packagist", "NuGet")) {
        val bad = text.lines().filter { it.contains(word) && !it.contains("not on") }
        must(bad.isEmpty()) { "the page says a package is on $word" }
    }
    val table = text.substringAfter("<!-- generated:functions begin -->").substringBefore("<!-- generated:functions end -->")
    var rows = 0
    for ((name, _) in wrapperNames().distinct()) {
        must(table.contains("| `$name` |")) { "the table of the page has no line for $name" }
        rows++
    }
    println("page: PASS ($rows functions in the table)")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give a test name: coverage, replay, errors or page")
    }
}

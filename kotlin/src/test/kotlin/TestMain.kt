import com.ricemath.quad.kotlin.ErrorKind
import com.ricemath.quad.kotlin.QuadException
import com.ricemath.quad.kotlin.OptionsF32
import java.lang.foreign.Arena
import java.lang.foreign.FunctionDescriptor
import java.lang.foreign.Linker
import java.lang.foreign.SymbolLookup
import java.lang.foreign.ValueLayout
import java.lang.reflect.InvocationTargetException
import java.nio.file.Files
import java.nio.file.Path

// Tests of the Kotlin package. Run: TestMainKt <coverage|replay|errors|page> [input file].
// Each test fails with an exception.

private val api: Class<*> = Class.forName("com.ricemath.quad.kotlin.QuadKt")

private fun camel(text: String): String {
    val parts = text.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercaseChar() } }
}

private fun isSingle(m: java.lang.reflect.Method): Boolean =
    m.parameterTypes.any { it == java.lang.Float.TYPE || it == FloatArray::class.java || it == OptionsF32::class.java }

private fun headerNames(): List<String> {
    val header = Files.readString(Path.of("capi/include/ricemath_quad.h")).replace(Regex("(?s)/\\*.*?\\*/"), "")
    val names = Regex("\\b(rm_quad_\\w+)\\s*\\(").findAll(header).map { it.groupValues[1] }.toList()
    check(names.isNotEmpty()) { "no function found in the C header" }
    return names
}

private fun coverage() {
    val source = Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/quad/kotlin/Quad.kt"))
    val table = Path.of("docs/language-coverage.md").let { if (Files.exists(it)) Files.readAllLines(it) else emptyList() }
    var called = 0
    var reasons = 0
    for (c in headerNames()) {
        val single = c.endsWith("_f32")
        val base = c.removePrefix("rm_quad_").removeSuffix("_f32")
        val name = camel(base) + if (c == "rm_quad_options_default_f32") "F32" else ""
        val exists = api.methods.any { it.name == name && (c == "rm_quad_options_default_f32" || !single || isSingle(it)) }
        if (exists && source.contains("J.$name(")) { called++; continue }
        val line = table.firstOrNull { it.contains("Kotlin") && it.contains(c) }
        val reason = line?.split("|")?.map { it.trim() }?.filter { it.isNotEmpty() }?.getOrNull(2)
        check(!reason.isNullOrEmpty()) { "$c has no Kotlin call and no reason in docs/language-coverage.md" }
        reasons++
    }
    println("Kotlin coverage OK: $called functions with a call, $reasons with a reason")
}

private fun bits(v: Any?): List<String> = when (v) {
    is Double -> listOf("%016x".format(java.lang.Double.doubleToRawLongBits(v)))
    is Float -> listOf("%08x".format(java.lang.Float.floatToRawIntBits(v)))
    is Enum<*> -> listOf(v.ordinal.toString())
    is Number -> listOf(v.toString())
    else -> {
        val out = ArrayList<String>()
        var i = 1
        while (true) {
            val m = try { v!!.javaClass.getMethod("component$i") } catch (_: NoSuchMethodException) { break }
            out += bits(m.invoke(v)); i++
        }
        out
    }
}

private fun bitsOf(v: Any?): List<String> =
    if (v is DoubleArray) v.flatMap { bits(it) } else if (v is FloatArray) v.flatMap { bits(it) } else bits(v)

private fun number(bits: String, single: Boolean): Double =
    if (single) java.lang.Float.intBitsToFloat(java.lang.Long.parseUnsignedLong(bits, 16).toInt()).toDouble()
    else java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(bits, 16))

private fun scalar(x: Double, single: Boolean): Any = if (single) x.toFloat() else x

private fun array(text: String, single: Boolean): Any {
    val parts = if (text == "-") emptyList() else text.split(",")
    return if (single) FloatArray(parts.size) { number(parts[it], true).toFloat() }
    else DoubleArray(parts.size) { number(parts[it], false) }
}

private fun invoke(name: String, single: Boolean, args: List<Any>): Any? {
    for (m in api.methods) {
        if (m.name != name || m.parameterCount != args.size || isSingle(m) != single) continue
        try { return m.invoke(null, *args.toTypedArray()) } catch (e: InvocationTargetException) { throw e.cause!! }
    }
    throw AssertionError("missing function $name")
}

private fun replay(file: String) {
    val problems = HashMap<String, List<String>>()
    var count = 0
    var expectedCount = -1
    val routines = HashSet<String>()
    Arena.ofConfined().use { arena ->
        val lib = SymbolLookup.libraryLookup(Path.of(System.getProperty("ricemath.quad.lib")), arena)
        val linker = Linker.nativeLinker()
        val f64 = linker.downcallHandle(lib.find("rm_quad_catalog_f").orElseThrow(),
            FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS))
        val f32 = linker.downcallHandle(lib.find("rm_quad_catalog_f_f32").orElseThrow(),
            FunctionDescriptor.of(ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS))
        val context = arena.allocate(ValueLayout.JAVA_INT)
        val callback: (Double) -> Double = { x -> f64.invokeWithArguments(x, context) as Double }
        val callbackF32: (Float) -> Float = { x -> f32.invokeWithArguments(x, context) as Float }
        for (line in Files.readAllLines(Path.of(file))) {
            check(expectedCount < 0) { "data after END" }
            val row = line.split("\t")
            if (row[0] == "P") { problems[row[1]] = row; continue }
            if (row[0] == "END") { expectedCount = row[1].toInt(); continue }
            val single = row[1] == "f32"
            val values = ArrayList<Any>()
            val name: String
            val codeIndex: Int
            when (row[0]) {
                "C" -> {
                    val p = problems.getValue(row[2])
                    context.set(ValueLayout.JAVA_INT, 0, row[2].toInt())
                    name = row[3]
                    values.add(if (single) callbackF32 else callback)
                    if (name != "sinh_sinh") {
                        values.add(scalar(number(p[4], false), single))
                        values.add(scalar(number(p[5], false), single))
                    }
                    if (name == "qag") values.add(2)
                    if (name in setOf("qag", "qags", "qagi")) values.add(50)
                    val ea = number(row[4], single)
                    val er = number(row[5], single)
                    val budget = row[6].toInt()
                    values.add(if (single) com.ricemath.quad.kotlin.OptionsF32(ea.toFloat(), er.toFloat(), budget)
                        else com.ricemath.quad.kotlin.Options(ea, er, budget))
                    codeIndex = 7
                }
                "S" -> {
                    name = row[2]
                    if (name == "trapezoid_x") values.add(array(row[4], single))
                    values.add(array(row[5], single))
                    if (name != "trapezoid_x") values.add(scalar(number(row[3], single), single))
                    codeIndex = 6
                }
                "Q" -> { name = "epsilon_limit"; values.add(array(row[2], single)); codeIndex = 3 }
                else -> throw AssertionError("unknown row ${row[0]}")
            }
            routines.add(name + single)
            var code = 0
            var actual = emptyList<String>()
            try { actual = bitsOf(invoke(camel(name), single, values)) } catch (e: QuadException) { code = e.kind.ordinal }
            check(code == row[codeIndex].toInt()) { "code: $line got $code" }
            val expected = row.subList(codeIndex + 1, row.size)
            check(code != 0 || actual == expected) { "$line got $actual" }
            count++
        }
    }
    check(count > 0 && count == expectedCount) { "incomplete replay $count of $expectedCount" }
    check(routines.size > 1) { "too few routines: ${routines.size}" }
    println("Kotlin replay OK: $count compared results, exact bits, ${routines.size} routines")
}

private class Stop : RuntimeException("stop from the callback")

private fun errors() {
    val o = com.ricemath.quad.kotlin.Options.default()
    val e1 = runCatching { com.ricemath.quad.kotlin.qag({ x -> x }, 0.0, 1.0, pair = 0) }.exceptionOrNull()
    check(e1 is QuadException && e1.kind == ErrorKind.INVALID_INPUT && e1.field == "pair") { "invalid input: $e1" }
    val e2 = runCatching { com.ricemath.quad.kotlin.qags({ Double.NaN }, 0.0, 1.0, options = o) }.exceptionOrNull()
    check(e2 is QuadException && e2.kind == ErrorKind.NON_FINITE_VALUE && e2.field == "f") { "non finite: $e2" }
    val e3 = runCatching { com.ricemath.quad.kotlin.qags({ throw Stop() }, 0.0, 1.0) }.exceptionOrNull()
    check(e3 is Stop) { "callback exception: $e3" }
    val e4 = runCatching { com.ricemath.quad.kotlin.trapezoidX(doubleArrayOf(0.0, 1.0), doubleArrayOf(1.0)) }.exceptionOrNull()
    check(e4 is IllegalArgumentException) { "length: $e4" }
    val e5 = runCatching { com.ricemath.quad.kotlin.qags({ x: Float -> x }, 0f, 1f, limit = 7) }.exceptionOrNull()
    check(e5 is QuadException && e5.kind == ErrorKind.INVALID_INPUT) { "float limit: $e5" }
    val ok = com.ricemath.quad.kotlin.qags({ x -> x * x }, 0.0, 2.0)
    check(Math.abs(ok.value - 8.0 / 3.0) < 1e-9) { "call after errors: ${ok.value}" }
    println("Kotlin errors OK: kind, field and callback exception reach the caller; the process goes on")
}

private fun run(vararg command: String): String {
    val p = ProcessBuilder(*command).redirectError(ProcessBuilder.Redirect.INHERIT).start()
    val out = String(p.inputStream.readAllBytes(), Charsets.UTF_8)
    check(p.waitFor() == 0) { "command failed: ${command.joinToString(" ")}" }
    return out
}

private fun page() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    check(page.contains("<!-- user-page -->") && page.contains("## Release notes")) { "page structure" }
    for (c in headerNames()) {
        val base = c.removePrefix("rm_quad_").removeSuffix("_f32")
        check(page.contains("`${camel(base)}`")) { "undocumented: $c" }
    }
    val blocks = Regex("(?s)```kotlin\\n(.*?)```").findAll(page).map { it.groupValues[1] }.toList()
    check(blocks.size == 2) { "need the example and the error example, found ${blocks.size}" }
    val outputs = Regex("(?s)Output:\\n\\n```text\\n(.*?)```").findAll(page).map { it.groupValues[1] }.toList()
    check(outputs.size == 2) { "need two outputs" }
    val dir = Path.of("target/kotlin/example")
    Files.createDirectories(dir)
    Files.writeString(dir.resolve("Example.kt"), blocks[0])
    Files.writeString(dir.resolve("ErrorExample.kt"), blocks[1])
    val classpath = System.getProperty("java.class.path")
    run("kotlinc", "-Werror", "-jvm-target", "22", "-cp", classpath, "-d", dir.resolve("classes").toString(),
        dir.resolve("Example.kt").toString(), dir.resolve("ErrorExample.kt").toString())
    val java = Path.of(System.getProperty("java.home"), "bin", "java").toString()
    val lib = System.getProperty("ricemath.quad.lib")
    for ((i, main) in listOf("ExampleKt", "ErrorExampleKt").withIndex()) {
        val out = run(java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.quad.lib=$lib",
            "-cp", dir.resolve("classes").toString() + ":" + classpath, main)
        check(out.trim() == outputs[i].trim()) { "output of $main differs from the page: $out" }
    }
    println("Kotlin page OK: every function, and both programs give the output of the page")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.getOrElse(1) { "target/java/catalog_results.tsv" })
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}

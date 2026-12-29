// Exemple généré depuis examples/hello.mlog (mlc kotlin).
// En usage réel, le générateur Android produit ce fichier à partir du .mlog.

package com.mathlog.app


// --- Runtime Mathlog / Kotlin ------------------------------------------------
// La sortie de `print` est accumulée dans __out ; `runMathlog()` la renvoie en
// chaîne (l'activité Android l'affiche, un test JVM peut l'égaler à l'interpreteur).
var __out = StringBuilder()

private fun __fmt(v: Double): String {
    if (v.isNaN()) return "NaN"
    if (v.isInfinite()) return if (v > 0.0) "inf" else "-inf"
    if (v == Math.floor(v) && Math.abs(v) < 1.0e15) return (v.toLong()).toString()
    return v.toString()
}

fun print(v: String) { __out.append(v); __out.append('\n') }
fun print(v: Boolean) { __out.append(if (v) "true" else "false"); __out.append('\n') }
fun print(v: Long) { __out.append(v); __out.append('\n') }
fun print(v: Double) { __out.append(__fmt(v)); __out.append('\n') }

fun print_raw(v: String) { __out.append(v) }
fun print_raw(v: Boolean) { __out.append(if (v) "true" else "false") }
fun print_raw(v: Long) { __out.append(v) }
fun print_raw(v: Double) { __out.append(__fmt(v)) }

// --- chaînes -----------------------------------------------------------------
fun kt_len(s: String): Long = s.length.toLong()
fun kt_len(a: LongArray): Long = a.size.toLong()
fun kt_len(a: DoubleArray): Long = a.size.toLong()
fun kt_len(a: BooleanArray): Long = a.size.toLong()
fun kt_len(a: Array<*>): Long = a.size.toLong()

fun kt_char_at(s: String, i: Long): String =
    if (i < 0L || i >= s.length) "" else s.substring(i.toInt(), i.toInt() + 1)

fun kt_str_slice(s: String, a: Long, b: Long): String {
    val n = s.length.toLong()
    val x = if (a < 0L) 0L else a
    val y = if (b > n) n else b
    if (y <= x) return ""
    return s.substring(x.toInt(), y.toInt())
}

fun kt_str_contains(h: String, n: String): Boolean = h.contains(n)

fun kt_format_hm(minutes: Double): String {
    var m = Math.floor(minutes).toLong() % 1440L
    if (m < 0L) m += 1440L
    return String.format("%02d:%02d", m / 60, m % 60)
}

// --- maths (surchargees Long/Double : le compilateur choisit la bonne forme) --
fun kt_abs(v: Long): Long = kotlin.math.abs(v)
fun kt_abs(v: Double): Double = Math.abs(v)
fun kt_sqrt(v: Long): Double = Math.sqrt(v.toDouble())
fun kt_sqrt(v: Double): Double = Math.sqrt(v)
fun kt_sin(v: Long): Double = Math.sin(v.toDouble())
fun kt_sin(v: Double): Double = Math.sin(v)
fun kt_cos(v: Long): Double = Math.cos(v.toDouble())
fun kt_cos(v: Double): Double = Math.cos(v)
fun kt_tan(v: Long): Double = Math.tan(v.toDouble())
fun kt_tan(v: Double): Double = Math.tan(v)
fun kt_atan(v: Long): Double = Math.atan(v.toDouble())
fun kt_atan(v: Double): Double = Math.atan(v)
fun kt_asin(v: Long): Double = Math.asin(v.toDouble())
fun kt_asin(v: Double): Double = Math.asin(v)
fun kt_acos(v: Long): Double = Math.acos(v.toDouble())
fun kt_acos(v: Double): Double = Math.acos(v)
fun kt_atan2(y: Long, x: Long): Double = Math.atan2(y.toDouble(), x.toDouble())
fun kt_atan2(y: Double, x: Double): Double = Math.atan2(y, x)
fun kt_atan2(y: Long, x: Double): Double = Math.atan2(y.toDouble(), x)
fun kt_atan2(y: Double, x: Long): Double = Math.atan2(y, x.toDouble())
fun kt_pow(a: Long, b: Long): Long = Math.pow(a.toDouble(), b.toDouble()).toLong()
fun kt_pow(a: Double, b: Double): Double = Math.pow(a, b)
fun kt_pow(a: Long, b: Double): Double = Math.pow(a.toDouble(), b)
fun kt_pow(a: Double, b: Long): Double = Math.pow(a, b.toDouble())
fun kt_exp(v: Long): Double = Math.exp(v.toDouble())
fun kt_exp(v: Double): Double = Math.exp(v)
fun kt_log(v: Long): Double = Math.log(v.toDouble())
fun kt_log(v: Double): Double = Math.log(v)
fun kt_log2(v: Long): Double = Math.log(v.toDouble()) / Math.log(2.0)
fun kt_log2(v: Double): Double = Math.log(v) / Math.log(2.0)
fun kt_log10(v: Long): Double = Math.log10(v.toDouble())
fun kt_log10(v: Double): Double = Math.log10(v)
fun kt_fmod(a: Long, b: Long): Long = a % b
fun kt_fmod(a: Double, b: Double): Double = a - b * (if (a / b >= 0) Math.floor(a / b) else Math.ceil(a / b))
fun kt_fmod(a: Long, b: Double): Double = a.toDouble() - b * (if (a.toDouble() / b >= 0) Math.floor(a.toDouble() / b) else Math.ceil(a.toDouble() / b))
fun kt_fmod(a: Double, b: Long): Double = a - b.toDouble() * (if (a / b.toDouble() >= 0) Math.floor(a / b.toDouble()) else Math.ceil(a / b.toDouble()))
fun kt_min(a: Long, b: Long): Long = if (a < b) a else b
fun kt_min(a: Double, b: Double): Double = if (a < b) a else b
fun kt_min(a: Long, b: Double): Double = if (a.toDouble() < b) a.toDouble() else b
fun kt_min(a: Double, b: Long): Double = if (a < b.toDouble()) a else b.toDouble()
fun kt_max(a: Long, b: Long): Long = if (a > b) a else b
fun kt_max(a: Double, b: Double): Double = if (a > b) a else b
fun kt_max(a: Long, b: Double): Double = if (a.toDouble() > b) a.toDouble() else b
fun kt_max(a: Double, b: Long): Double = if (a > b.toDouble()) a else b.toDouble()
fun kt_floor(v: Long): Long = Math.floor(v.toDouble()).toLong()
fun kt_floor(v: Double): Double = Math.floor(v)
fun kt_ceil(v: Long): Long = Math.ceil(v.toDouble()).toLong()
fun kt_ceil(v: Double): Double = Math.ceil(v)
fun kt_round(v: Long): Long = if (v >= 0L) Math.floor(v.toDouble() + 0.5).toLong() else Math.ceil(v.toDouble() - 0.5).toLong()
fun kt_round(v: Double): Double = kotlin.math.round(v)

// --- copies de tableaux (sémantique valeur, comme le C) -------------------------
fun kt_copy(a: LongArray): LongArray = a.copyOf()
fun kt_copy(a: DoubleArray): DoubleArray = a.copyOf()
fun kt_copy(a: BooleanArray): BooleanArray = a.copyOf()
fun <T> kt_copy(a: Array<T>): Array<T> = a.copyOf()
fun mathlogMain() : Long {
    var x : Double = 0.0;
    var y : Double = 0.0;
    var t0 : Double = 0.0;
    var t1 : Long = 0L;
    var __state = 0
    loop@ while (true) {
        when (__state) {
        0 -> {
        x = 25.5;
        y = 10.5;
        t0 = (x * y);
        t1 = 0;
        print(t0);
        return 0;
        }
    }
    }
    return 0L
}


fun runMathlog(): String {
    __out.setLength(0)
    mathlogMain()
    return __out.toString()
}

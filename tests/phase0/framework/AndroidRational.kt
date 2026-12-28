package android.util

open class Rational(numerator: Int, denominator: Int) {
    private var num: Int = numerator
    private var den: Int = denominator
    fun getNumerator(): Int = num
    fun getDenominator(): Int = den
    override fun toString(): String = "$num/$den"
    override fun equals(other: Any?): Boolean = other is Rational && other.num == num && other.den == den
    override fun hashCode(): Int = num * 31 + den
}

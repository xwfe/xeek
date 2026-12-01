package dev.keex.k007

object FillTargetTest {
    @JvmStatic
    fun main(args: Array<String>) {
        val provider = "dev.keex.k007"
        check(!isExternalFillTarget(provider, provider))
        check(isExternalFillTarget("$provider.browser", provider))
        check(isExternalFillTarget("org.example.app", provider))
        println("JVM Autofill target package: 3 cases passed")
    }
}

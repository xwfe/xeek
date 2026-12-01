package dev.keex.k007

object WebCallerTest {
    @JvmStatic
    fun main(args: Array<String>) {
        val origins = listOf(
            "https://example.com", "https://EXAMPLE.COM", "https://bücher.example",
            "https://xn--bcher-kva.example", "https://example.com:443",
            "https://example.com:8443", "https://user@example.com", "https://example.com.",
            "https://%65xample.com", "https://exa mple.com", "https://example.com ",
            "http://example.com", "",
        )
        for (origin in origins) {
            check(webCaller(origin).origin == origin) { "Source changed before Rust validation" }
        }
        println("JVM caller forwarding: ${origins.size} cases passed; policy enforced in Rust")
    }
}

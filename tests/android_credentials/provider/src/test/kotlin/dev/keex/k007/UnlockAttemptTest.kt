package dev.keex.k007

object UnlockAttemptTest {
    @JvmStatic
    fun main(args: Array<String>) {
        val failures = mutableListOf<String>()
        for (cancelAt in listOf("never", "before", "during", "after")) {
            val attempt = UnlockAttempt()
            var opened = false
            var responses = 0
            if (cancelAt == "before") attempt.cancel()
            val success = attempt.unlock({
                opened = true
                if (cancelAt == "during") attempt.cancel()
            }, { opened = false })
            if (cancelAt == "after") attempt.cancel()
            if (success) attempt.complete({ responses++; true }, { opened = false })
            val accepted = cancelAt == "never"
            if (opened != accepted || responses != if (accepted) 1 else 0) {
                failures.add("$cancelAt: opened=$opened responses=$responses")
            }
        }
        check(failures.isEmpty()) { "Cancelled unlock restored authorization: $failures" }
        println("JVM unlock cancellation: 4 cases passed")
    }
}

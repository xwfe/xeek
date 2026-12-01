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
        for (revokeAt in listOf("never", "before", "during", "after")) {
            var epoch = 0L
            val expected = epoch
            val attempt = UnlockAttempt { epoch == expected }
            var opened = false
            var responses = 0
            if (revokeAt == "before") epoch++
            val success = attempt.unlock({
                opened = true
                if (revokeAt == "during") epoch++
            }, { opened = false })
            if (revokeAt == "after") epoch++
            if (success) attempt.complete({ responses++; true }, { opened = false })
            val accepted = revokeAt == "never"
            check(opened == accepted && responses == if (accepted) 1 else 0) {
                "Revoked unlock restored authorization: $revokeAt opened=$opened responses=$responses"
            }
        }
        println("JVM unlock revocation: 4 cases passed")
    }
}

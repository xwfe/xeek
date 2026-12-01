package dev.keex.k007

import java.util.concurrent.atomic.AtomicBoolean

internal class UnlockAttempt(private val authorized: () -> Boolean = { true }) {
    private val cancelled = AtomicBoolean(false)

    fun cancel() { cancelled.set(true) }

    fun unlock(open: () -> Unit, lock: () -> Unit): Boolean {
        if (cancelled.get() || !authorized()) return false
        open()
        if (cancelled.get() || !authorized()) {
            lock()
            return false
        }
        return true
    }

    fun complete(respond: () -> Boolean, lock: () -> Unit): Boolean {
        if (cancelled.get() || !authorized()) {
            lock()
            return false
        }
        return respond()
    }
}

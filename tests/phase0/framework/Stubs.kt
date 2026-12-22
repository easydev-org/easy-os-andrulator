// Our own `android.*` framework API surface, Phase 0 subset.
// Compiled by kotlinc to DEX and loaded as the andrulator boot framework.
// Native operations cross into Rust via `external` VM native hooks.
package android.util

object Log {
    fun i(tag: String, msg: String) { nativeLog(tag, msg) }
    external fun nativeLog(tag: String, msg: String)
}

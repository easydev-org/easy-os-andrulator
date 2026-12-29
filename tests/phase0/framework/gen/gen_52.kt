package android.text.util

import andru.stub.Stub

open class Linkify {
    constructor()
    @JvmField var sUrlMatchFilter: android.text.util.Linkify.MatchFilter = MatchFilter()
    companion object {
        const val WEB_URLS = 1
        const val EMAIL_ADDRESSES = 2
        const val PHONE_NUMBERS = 4
        const val ALL = 15
        private val URL_RE = Regex("(?i)(https?://|www\\.)[a-z0-9\\-._~:/?#\\[\\]@!$&'()*+,;=%]+")
        private val EMAIL_RE = Regex("(?i)[a-z0-9._%+\\-]+@[a-z0-9.\\-]+\\.[a-z]{2,}")
        private val PHONE_RE = Regex("\\+?[0-9][0-9 ()-]{5,}[0-9]")
        @JvmStatic fun addLinks(text: android.text.Spannable?, mask: Int): Boolean {
            if (text == null) return false
            var any = false
            if ((mask and WEB_URLS) != 0) any = addUrlLinks(text) or any
            if ((mask and EMAIL_ADDRESSES) != 0) any = addEmailLinks(text) or any
            if ((mask and PHONE_NUMBERS) != 0) any = addPhoneLinks(text) or any
            return any
        }
        private fun addUrlLinks(text: android.text.Spannable): Boolean {
            var found = false
            for (m in URL_RE.findAll(text.toString())) {
                val s = m.range.first; val e = m.range.last + 1
                if (text.getSpans(s, e, android.text.style.URLSpan::class.java).isNotEmpty()) continue
                var url = m.value
                if (url.startsWith("www.", ignoreCase = true)) url = "http://" + url
                text.setSpan(android.text.style.URLSpan(url), s, e, android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                found = true
            }
            return found
        }
        private fun addEmailLinks(text: android.text.Spannable): Boolean {
            var found = false
            for (m in EMAIL_RE.findAll(text.toString())) {
                val s = m.range.first; val e = m.range.last + 1
                if (text.getSpans(s, e, android.text.style.URLSpan::class.java).isNotEmpty()) continue
                text.setSpan(android.text.style.URLSpan("mailto:" + m.value), s, e, android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                found = true
            }
            return found
        }
        private fun addPhoneLinks(text: android.text.Spannable): Boolean {
            var found = false
            for (m in PHONE_RE.findAll(text.toString())) {
                val s = m.range.first; val e = m.range.last + 1
                if (text.getSpans(s, e, android.text.style.URLSpan::class.java).isNotEmpty()) continue
                text.setSpan(android.text.style.URLSpan("tel:" + m.value.trim()), s, e, android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                found = true
            }
            return found
        }
        @JvmStatic fun addLinks(text: android.text.Spannable?, pattern: java.util.regex.Pattern?, scheme: String?): Boolean = addLinks(text, pattern, scheme, null, null, null)
        @JvmStatic fun addLinks(text: android.text.Spannable?, pattern: java.util.regex.Pattern?, scheme: String?, matchFilter: MatchFilter?, transformFilter: TransformFilter?): Boolean = addLinks(text, pattern, scheme, null, matchFilter, transformFilter)
        @JvmStatic fun addLinks(text: android.text.Spannable?, pattern: java.util.regex.Pattern?, scheme: String?, matchFilter: MatchFilter?, transformFilter: TransformFilter?, ignoreCase: Boolean): Boolean = addLinks(text, pattern, scheme, null, matchFilter, transformFilter)
        @JvmStatic fun addLinks(text: android.text.Spannable?, pattern: java.util.regex.Pattern?, scheme: String?, schemes: Array<String?>?, matchFilter: MatchFilter?, transformFilter: TransformFilter?): Boolean {
            if (text == null || pattern == null) return false
            val src = text.toString()
            var found = false
            val matcher = pattern.matcher(src)
            while (matcher.find()) {
                val s = matcher.start(); val e = matcher.end()
                if (matchFilter != null && !matchFilter.acceptMatch(src, s, e)) continue
                var url = matcher.group()
                if (transformFilter != null) url = transformFilter.transformUrl(matcher, url)
                val full = (scheme ?: "") + url
                text.setSpan(android.text.style.URLSpan(full), s, e, android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                found = true
            }
            return found
        }
    }

    open class MatchFilter {
        constructor()
        open fun acceptMatch(s: CharSequence?, start: Int, end: Int): Boolean = true
    }

    open class TransformFilter {
        constructor()
        open fun transformUrl(match: java.util.regex.Matcher?, url: String?): String = url ?: ""
    }
}

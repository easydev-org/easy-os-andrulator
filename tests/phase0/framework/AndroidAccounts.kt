package android.accounts

import android.content.Context
import android.os.Bundle
import android.os.Handler

open class Account(var name: String?, var type: String?) {
    constructor() : this(null, null)
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Account) return false
        return name == other.name && type == other.type
    }
    override fun hashCode(): Int {
        val n = name?.hashCode() ?: 0
        val t = type?.hashCode() ?: 0
        return n * 31 + t
    }
    override fun toString(): String = "Account {name=$name, type=$type}"
}

open class AccountsException : Exception {
    constructor() : super()
    constructor(message: String?) : super(message)
    constructor(message: String?, cause: Throwable?) : super(message, cause)
    constructor(cause: Throwable?) : super(cause)
}

open class AuthenticatorException : AccountsException {
    constructor() : super()
    constructor(message: String?) : super(message)
    constructor(message: String?, cause: Throwable?) : super(message, cause)
    constructor(cause: Throwable?) : super(cause)
}

open class OperationCanceledException : AccountsException {
    constructor() : super()
    constructor(message: String?) : super(message)
    constructor(message: String?, cause: Throwable?) : super(message, cause)
    constructor(cause: Throwable?) : super(cause)
}

open class NetworkErrorException : AccountsException {
    constructor() : super()
    constructor(message: String?) : super(message)
    constructor(message: String?, cause: Throwable?) : super(message, cause)
    constructor(cause: Throwable?) : super(cause)
}


interface AccountManagerCallback<V> {
    fun run(future: AccountManagerFuture<V>?)
}

interface AccountManagerFuture<V> {
    fun cancel(interruptIfRunning: Boolean): Boolean
    fun isCancelled(): Boolean
    fun isDone(): Boolean
    fun getResult(): V
    fun getResult(timeout: Long, unit: java.util.concurrent.TimeUnit): V
}

open class OnAccountsUpdateListener {
    private var updateCount: Int = 0
    private var lastAccounts: Array<Account>? = null
    open fun onAccountsUpdated(accounts: Array<Account>?) { updateCount++; lastAccounts = accounts }
    fun getUpdateCount(): Int = updateCount
    fun getLastAccounts(): Array<Account>? = lastAccounts
}

open class AuthenticatorDescription {
    var type: String? = null
    var packageName: String? = null
    var labelId: Int = 0
    var iconId: Int = 0
    var smallIconId: Int = 0
    var accountPreferencesId: Int = 0
    var customTokens: Boolean = false
    constructor(type: String?, packageName: String?, labelId: Int, iconId: Int, smallIconId: Int, accountPreferencesId: Int, customTokens: Boolean) {
        this.type = type; this.packageName = packageName; this.labelId = labelId
        this.iconId = iconId; this.smallIconId = smallIconId
        this.accountPreferencesId = accountPreferencesId; this.customTokens = customTokens
    }
    constructor() { }
    companion object {
        @JvmStatic fun newKey(type: String?, packageName: String?): String = "$packageName/$type"
    }
}

internal class SimpleAccountManagerFuture<V>(private val result: V) : AccountManagerFuture<V> {
    private var cancelled: Boolean = false
    private var cancelCount: Int = 0
    private var lastInterrupt: Boolean = false
    override fun cancel(interruptIfRunning: Boolean): Boolean {
        lastInterrupt = interruptIfRunning
        if (cancelled) return false
        cancelled = true; cancelCount++
        return true
    }
    override fun isCancelled(): Boolean = cancelled
    override fun isDone(): Boolean = true
    override fun getResult(): V = result
    override fun getResult(timeout: Long, unit: java.util.concurrent.TimeUnit): V = result
    fun getCancelCount(): Int = cancelCount
    fun wasInterrupted(): Boolean = lastInterrupt
}

open class AccountManager {
    private var accountsValue: ArrayList<Account> = ArrayList()
    private var userData: HashMap<String, String> = HashMap()
    private var passwords: HashMap<String, String> = HashMap()
    private var tokens: HashMap<String, String> = HashMap()
    private var ctx: Context? = null
    private var loaded: Boolean = false

    constructor() { }
    constructor(context: Context?) : this() { ctx = context }

    // On-disk persistence (A3): Android keeps accounts in the AccountManager service database,
    // which survives process restarts.  We persist to the app's SharedPreferences store
    // ("accounts" name), which the host maps to ANDR_DATA_DIR/shared_prefs.
    private fun sp(): android.content.SharedPreferences? {
        val c = ctx ?: return null
        return try { c.getSharedPreferences("accounts", 0) } catch (e: Throwable) { null }
    }
    private fun esc(s: String): String = s.replace("\\", "\\\\").replace("\n", "\\n").replace("|", "\\p")
    private fun unesc(s: String): String {
        val b = StringBuilder(); var i = 0
        while (i < s.length) {
            val ch = s[i]
            if (ch == '\\' && i + 1 < s.length) {
                when (s[i + 1]) { 'n' -> b.append('\n'); 'p' -> b.append('|'); '\\' -> b.append('\\'); else -> b.append(s[i + 1]) }
                i += 2
            } else { b.append(ch); i++ }
        }
        return b.toString()
    }
    private fun ensureLoaded() {
        if (loaded) return
        loaded = true
        if (accountsValue.isNotEmpty()) return
        val p = sp() ?: return
        val raw = p.getString("accounts", "") ?: ""
        if (raw.isEmpty()) return
        for (line in raw.split("\n")) {
            if (line.isEmpty()) continue
            val f = line.split("|")
            if (f.size < 2) continue
            val name = unesc(f[0]); val type = unesc(f[1])
            val a = Account(name, type)
            if (!accountsValue.contains(a)) accountsValue.add(a)
            if (f.size > 2) passwords["$name|$type"] = unesc(f[2])
            if (f.size > 3 && f[3].isNotEmpty()) {
                for (pair in f[3].split("\u0001")) {
                    val kv = pair.split("\u0002")
                    if (kv.size == 2) userData[key(a, unesc(kv[0]))] = unesc(kv[1])
                }
            }
        }
    }
    private fun persist() {
        val p = sp() ?: return
        val b = StringBuilder()
        for (a in accountsValue) {
            b.append(esc(a.name ?: "")).append('|').append(esc(a.type ?: "")).append('|')
            b.append(esc(passwords["${a.name}|${a.type}"] ?: "")).append('|')
            var first = true
            for ((k, v) in userData) {
                if (k.startsWith("${a.name}|${a.type}|")) {
                    if (!first) b.append('\u0001')
                    b.append(esc(k.substring("${a.name}|${a.type}|".length))).append('\u0002').append(esc(v))
                    first = false
                }
            }
            b.append('\n')
        }
        p.edit().putString("accounts", b.toString()).commit()
    }

    private fun key(account: Account?, k: String?): String = "${account?.name}|${account?.type}|$k"

    open fun getAccounts(): Array<Account> { ensureLoaded(); return accountsValue.toTypedArray() }
    open fun getAccountsByType(type: String?): Array<Account> { ensureLoaded(); return accountsValue.filter { it.type == type }.toTypedArray() }
    private var accountFeatures: HashMap<String, HashSet<String>> = HashMap()
    private var defaultFeatures: HashSet<String> = HashSet()
    fun setAccountFeatures(account: Account?, features: Array<String>?) {
        if (account == null) return
        val set = HashSet<String>()
        if (features != null) for (f in features) set.add(f)
        accountFeatures["${account.name}|${account.type}"] = set
    }
    fun addFeatureForAllAccounts(f: String) { defaultFeatures.add(f) }
    private fun featuresOf(account: Account): HashSet<String> {
        val set = HashSet<String>(defaultFeatures)
        val own = accountFeatures["${account.name}|${account.type}"]
        if (own != null) set.addAll(own)
        return set
    }
    open fun getAccountsByTypeAndFeatures(type: String?, features: Array<String>?, callback: AccountManagerCallback<Array<Account>>?, handler: Handler?) {
        val matches = ArrayList<Account>()
        for (a in accountsValue) {
            if (type != null && a.type != type) continue
            val fs = featuresOf(a)
            var ok = true
            if (features != null) for (f in features) if (!fs.contains(f)) { ok = false; break }
            if (ok) matches.add(a)
        }
        val future = SimpleAccountManagerFuture<Array<Account>>(matches.toTypedArray())
        try { callback?.run(future) } catch (e: Throwable) { }
    }
    open fun addAccountExplicitlyWithVisibility(account: Account?, password: String?, extras: Bundle?, visibility: java.util.Map<*, *>?): Boolean = addAccountExplicitly(account, password, extras)
    open fun addAccountExplicitly(account: Account?, password: String?, userdata: Bundle?): Boolean {
        if (account == null) return false
        ensureLoaded()
        if (!accountsValue.contains(account)) accountsValue.add(account)
        if (password != null) setPassword(account, password)
        if (userdata != null) {
            for (k in userdata.keySet()) {
                val v = userdata.get(k)
                if (v is String) userData[key(account, k)] = v
            }
        }
        persist()
        return true
    }
    open fun getUserData(account: Account?, key: String?): String? { ensureLoaded(); return userData[key(account, key)] }
    open fun setUserData(account: Account?, key: String?, value: String?) {
        if (account == null || key == null) return
        ensureLoaded()
        if (value == null) userData.remove(key(account, key)) else userData[key(account, key)] = value
        persist()
    }
    open fun blockingGetAuthToken(account: Account?, authTokenType: String?, notifyAuthFailure: Boolean): String? = tokens[key(account, authTokenType)]
    open fun peekAuthToken(account: Account?, authTokenType: String?): String? = tokens[key(account, authTokenType)]
    private var invalidatedTokens: ArrayList<String?> = ArrayList()
    open fun invalidateAuthToken(accountType: String?, authToken: String?) {
        invalidatedTokens.add(authToken)
        val type = accountType ?: return
        val tok = authToken ?: return
        val keysToRemove = tokens.keys.filter { it.startsWith("$type|") && tokens[it] == tok }
        for (k in keysToRemove) tokens.remove(k)
    }
    fun getInvalidatedTokenCount(): Int = invalidatedTokens.size
    fun getLastInvalidatedToken(): String? = invalidatedTokens.lastOrNull()
    open fun getPassword(account: Account?): String? { ensureLoaded(); return passwords[account?.let { "${it.name}|${it.type}" }] }
    open fun setPassword(account: Account?, password: String?) { if (account != null) { ensureLoaded(); passwords["${account.name}|${account.type}"] = password ?: ""; persist() } }
    open fun clearPassword(account: Account?) { if (account != null) { ensureLoaded(); passwords.remove("${account.name}|${account.type}"); persist() } }
    open fun removeAccount(account: Account?, callback: AccountManagerCallback<Boolean>?, handler: Handler?): AccountManagerFuture<Boolean> {
        ensureLoaded()
        if (account != null) { accountsValue.remove(account); passwords.remove("${account.name}|${account.type}") }
        persist()
        return SimpleAccountManagerFuture(true)
    }
    open fun removeAccount(account: Account?, activity: android.app.Activity?, callback: AccountManagerCallback<Boolean>?, handler: Handler?): AccountManagerFuture<Boolean> =
        removeAccount(account, callback, handler)
    open fun getAuthToken(account: Account?, authTokenType: String?, options: Bundle?, notifyAuthFailure: Boolean, callback: AccountManagerCallback<Bundle>?, handler: Handler?): AccountManagerFuture<Bundle> {
        val b = Bundle()
        return SimpleAccountManagerFuture(b)
    }
    open fun getAuthToken(account: Account?, authTokenType: String?, options: Bundle?, activity: android.app.Activity?, callback: AccountManagerCallback<Bundle>?, handler: Handler?): AccountManagerFuture<Bundle> {
        val b = Bundle()
        return SimpleAccountManagerFuture(b)
    }
    private val accountsListeners: ArrayList<OnAccountsUpdateListener?> = ArrayList()
    private var notifyAuthCount: Int = 0
    private var lastAuthenticatedAccount: Account? = null
    open fun addOnAccountsUpdatedListener(listener: OnAccountsUpdateListener?, handler: Handler?, updateImmediately: Boolean) {
        if (listener != null && !accountsListeners.contains(listener)) accountsListeners.add(listener)
        if (listener != null && updateImmediately) { try { listener.onAccountsUpdated(getAccounts()) } catch (e: Throwable) { } }
    }
    open fun removeOnAccountsUpdatedListener(listener: OnAccountsUpdateListener?) { accountsListeners.remove(listener) }
    fun getAccountsUpdatedListenerCount(): Int = accountsListeners.size
    fun notifyAccountsUpdatedListeners() { for (l in ArrayList(accountsListeners)) try { l?.onAccountsUpdated(getAccounts()) } catch (e: Throwable) { } }
    open fun notifyAccountAuthenticated(account: Account?): Boolean { notifyAuthCount++; lastAuthenticatedAccount = account; return true }
    fun getNotifyAuthenticatedCount(): Int = notifyAuthCount
    fun getLastAuthenticatedAccount(): Account? = lastAuthenticatedAccount
    open fun getAuthenticatorTypes(): Array<AuthenticatorDescription> = emptyArray()
    private var hasFeaturesCalls: Int = 0
    open fun hasFeatures(account: Account?, features: Array<String>?, callback: AccountManagerCallback<Boolean>?, handler: Handler?) {
        hasFeaturesCalls++
        var result = account != null
        if (account != null && features != null) {
            val fs = featuresOf(account)
            for (f in features) if (!fs.contains(f)) { result = false; break }
        }
        val future = SimpleAccountManagerFuture<Boolean>(result)
        try { callback?.run(future) } catch (e: Throwable) { }
    }
    fun getHasFeaturesCallCount(): Int = hasFeaturesCalls
    open fun getAccountsByTypeForPackage(type: String?, packageName: String?): Array<Account> = getAccountsByType(type)

    companion object {
        private var instance: AccountManager? = null
        @JvmStatic fun get(context: Context?): AccountManager {
            var a = instance
            if (a == null) { a = AccountManager(context); instance = a }
            return a
        }
        /** Test/reset hook: clear the process-local singleton between apps in one VM. */
        @JvmStatic fun resetForTests() { instance = null }
    }
}

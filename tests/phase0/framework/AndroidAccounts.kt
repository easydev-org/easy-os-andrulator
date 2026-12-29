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
    open fun onAccountsUpdated(accounts: Array<Account>?) { }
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
    override fun cancel(interruptIfRunning: Boolean): Boolean = false
    override fun isCancelled(): Boolean = false
    override fun isDone(): Boolean = true
    override fun getResult(): V = result
    override fun getResult(timeout: Long, unit: java.util.concurrent.TimeUnit): V = result
}

open class AccountManager {
    private var accountsValue: ArrayList<Account> = ArrayList()
    private var userData: HashMap<String, String> = HashMap()
    private var passwords: HashMap<String, String> = HashMap()
    private var tokens: HashMap<String, String> = HashMap()

    constructor() { }
    constructor(context: Context?) : this() { }

    private fun key(account: Account?, k: String?): String = "${account?.name}|${account?.type}|$k"

    open fun getAccounts(): Array<Account> = accountsValue.toTypedArray()
    open fun getAccountsByType(type: String?): Array<Account> = accountsValue.filter { it.type == type }.toTypedArray()
    open fun getAccountsByTypeAndFeatures(type: String?, features: Array<String>?, callback: AccountManagerCallback<Array<Account>>?, handler: Handler?) { }
    open fun addAccountExplicitlyWithVisibility(account: Account?, password: String?, extras: Bundle?, visibility: java.util.Map<*, *>?): Boolean = addAccountExplicitly(account, password, extras)
    open fun addAccountExplicitly(account: Account?, password: String?, userdata: Bundle?): Boolean {
        if (account == null) return false
        if (!accountsValue.contains(account)) accountsValue.add(account)
        if (password != null) setPassword(account, password)
        if (userdata != null) {
            for (k in userdata.keySet()) {
                val v = userdata.get(k)
                if (v is String) userData[key(account, k)] = v
            }
        }
        return true
    }
    open fun getUserData(account: Account?, key: String?): String? = userData[key(account, key)]
    open fun setUserData(account: Account?, key: String?, value: String?) {
        if (account == null || key == null) return
        if (value == null) userData.remove(key(account, key)) else userData[key(account, key)] = value
    }
    open fun blockingGetAuthToken(account: Account?, authTokenType: String?, notifyAuthFailure: Boolean): String? = tokens[key(account, authTokenType)]
    open fun peekAuthToken(account: Account?, authTokenType: String?): String? = tokens[key(account, authTokenType)]
    open fun invalidateAuthToken(accountType: String?, authToken: String?) { }
    open fun getPassword(account: Account?): String? = passwords[account?.let { "${it.name}|${it.type}" }]
    open fun setPassword(account: Account?, password: String?) { if (account != null) passwords["${account.name}|${account.type}"] = password ?: "" }
    open fun clearPassword(account: Account?) { if (account != null) passwords.remove("${account.name}|${account.type}") }
    open fun removeAccount(account: Account?, callback: AccountManagerCallback<Boolean>?, handler: Handler?): AccountManagerFuture<Boolean> {
        if (account != null) accountsValue.remove(account)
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
    open fun addOnAccountsUpdatedListener(listener: OnAccountsUpdateListener?, handler: Handler?, updateImmediately: Boolean) { }
    open fun removeOnAccountsUpdatedListener(listener: OnAccountsUpdateListener?) { }
    open fun notifyAccountAuthenticated(account: Account?): Boolean = true
    open fun getAuthenticatorTypes(): Array<AuthenticatorDescription> = emptyArray()
    open fun hasFeatures(account: Account?, features: Array<String>?, callback: AccountManagerCallback<Boolean>?, handler: Handler?) { }
    open fun getAccountsByTypeForPackage(type: String?, packageName: String?): Array<Account> = getAccountsByType(type)

    companion object {
        private var instance: AccountManager? = null
        @JvmStatic fun get(context: Context?): AccountManager {
            var a = instance
            if (a == null) { a = AccountManager(context); instance = a }
            return a
        }
    }
}

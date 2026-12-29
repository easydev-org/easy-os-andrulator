// ABI client: android.accounts real state through the public SDK surface
// (AccountManager accounts, OnAccountsUpdateListener immediate delivery,
// getAccountsByTypeAndFeatures callback, hasFeatures callback, future cancel /
// isCancelled, invalidateAuthToken).
fun main() {
    val ctx = android.app.Application()
    val am = android.accounts.AccountManager.get(ctx)
    val a = android.accounts.Account("alice@example.com", "com.google")
    am.addAccountExplicitly(a, "pw", android.os.Bundle())
    println("am.accounts=" + am.getAccounts().size + " type=" + am.getAccountsByType("com.google").size)

    // OnAccountsUpdateListener
    var updates = 0; var lastCount = -1
    val listener = object : android.accounts.OnAccountsUpdateListener {
        override fun onAccountsUpdated(accounts: Array<android.accounts.Account>?) { updates++; lastCount = accounts?.size ?: -1 }
    }
    am.addOnAccountsUpdatedListener(listener, null, true)
    println("listener=" + updates + "," + lastCount)
    am.removeOnAccountsUpdatedListener(listener)

    // getAccountsByTypeAndFeatures
    var results: Array<android.accounts.Account>? = null
    am.getAccountsByTypeAndFeatures("com.google", arrayOf("f1"), object : android.accounts.AccountManagerCallback<Array<android.accounts.Account>> {
        override fun run(future: android.accounts.AccountManagerFuture<Array<android.accounts.Account>>?) { results = future?.getResult() }
    }, null)
    println("am.byFeatures=" + results?.size)
    am.getAccountsByTypeAndFeatures("com.google", arrayOf("missing"), object : android.accounts.AccountManagerCallback<Array<android.accounts.Account>> {
        override fun run(future: android.accounts.AccountManagerFuture<Array<android.accounts.Account>>?) { results = future?.getResult() }
    }, null)
    println("am.byFeaturesMissing=" + results?.size)

    // hasFeatures
    var hasF: Boolean? = null
    am.hasFeatures(a, arrayOf("f1"), object : android.accounts.AccountManagerCallback<Boolean> {
        override fun run(future: android.accounts.AccountManagerFuture<Boolean>?) { hasF = future?.getResult() }
    }, null)
    println("am.hasF=" + hasF)

    // invalidateAuthToken (void, no token set -> must not crash)
    am.invalidateAuthToken("com.google", "tok")
    println("am.invalidate=ok")

    // futures
    val f = am.removeAccount(a, null, null)
    val cancelled = f.cancel(true)
    println("future.cancel=" + cancelled + " isCancelled=" + f.isCancelled() + " done=" + f.isDone())

    println("END")
}

package android.telephony.mbms

import andru.stub.Stub

open class ServiceInfo {
    constructor()
    open fun getNameForLocale(ljavautillocale: Any?): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getNamedContentLocales(): MutableSet<Any?> = Stub.make("Ljava/util/Set;", 2) as MutableSet<Any?>
}

package android.view.translation

import andru.stub.Stub

open class TranslationRequestValue {
    constructor()
    companion object {
        @JvmStatic fun forText(ljavalangcharsequence: CharSequence): android.view.translation.TranslationRequestValue = Stub.make("Landroid/view/translation/TranslationRequestValue;", 3) as android.view.translation.TranslationRequestValue
    }
}

open class TranslationResponseValue {
    constructor()
    open fun getText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
}

open class ViewTranslationCallback {
    constructor()
}

open class ViewTranslationRequest {
    constructor()

    open class Builder {
        constructor(landroidviewautofillautofillid: Any?, j: Long)
        open fun build(): android.view.translation.ViewTranslationRequest = Stub.make("Landroid/view/translation/ViewTranslationRequest;", 2) as android.view.translation.ViewTranslationRequest
        open fun setValue(ljavalangstring: String, landroidviewtranslationtranslationrequestvalue: android.view.translation.TranslationRequestValue): android.view.translation.ViewTranslationRequest.Builder = Stub.make("Landroid/view/translation/ViewTranslationRequest\$Builder;", 2) as android.view.translation.ViewTranslationRequest.Builder
    }
}

open class ViewTranslationResponse {
    constructor()
    open fun getValue(ljavalangstring: String): android.view.translation.TranslationResponseValue = Stub.make("Landroid/view/translation/TranslationResponseValue;", 2) as android.view.translation.TranslationResponseValue
}

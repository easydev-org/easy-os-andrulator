package android.view.textclassifier

import andru.stub.Stub

open class TextLinks {
    constructor()
}

open class TextClassification {
    constructor()
    open fun getText(): String = ""
    open fun getEntityCount(): Int = 0
    open fun getEntity(index: Int): String = ""
    open fun getConfidenceScore(entity: String?): Float = 0f
    open fun getActions(): MutableList<Any?> = ArrayList()
    open fun getIcon(): android.graphics.drawable.Drawable? = null
    open fun getLabel(): CharSequence? = null
    open fun getIntent(): android.content.Intent? = null
    open fun getOnClickListener(): android.view.View.OnClickListener? = null
    open fun getId(): String = ""
    open fun getExtras(): android.os.Bundle = android.os.Bundle()
    override fun toString(): String = "TextClassification"
    override fun hashCode(): Int = 0
    open fun describeContents(): Int = 0
    open fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
}

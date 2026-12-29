package android.view.textclassifier

import andru.stub.Stub

open class TextLinks {
    constructor()
}

open class TextClassification {
    private var textValue: String = ""
    private var entities: HashMap<String, Float> = HashMap()
    private var actions: MutableList<Any?> = ArrayList()
    private var iconValue: android.graphics.drawable.Drawable? = null
    private var labelValue: CharSequence? = null
    private var intentValue: android.content.Intent? = null
    private var onClickListenerValue: android.view.View.OnClickListener? = null
    private var idValue: String = ""
    private var extrasValue: android.os.Bundle = android.os.Bundle()
    constructor()
    constructor(text: String?) { textValue = text ?: "" }
    open fun getText(): String = textValue
    open fun getEntityCount(): Int = entities.size
    open fun getEntity(index: Int): String {
        if (index < 0 || index >= entities.size) return ""
        val keys = ArrayList(entities.keys)
        return keys[index]
    }
    open fun getConfidenceScore(entity: String?): Float = entities[entity ?: ""] ?: 0f
    open fun addEntity(entity: String, score: Float) { entities[entity] = score }
    open fun getActions(): MutableList<Any?> = actions
    open fun getIcon(): android.graphics.drawable.Drawable? = iconValue
    open fun setIcon(d: android.graphics.drawable.Drawable?) { iconValue = d }
    open fun getLabel(): CharSequence? = labelValue
    open fun setLabel(l: CharSequence?) { labelValue = l }
    open fun getIntent(): android.content.Intent? = intentValue
    open fun setIntent(i: android.content.Intent?) { intentValue = i }
    open fun getOnClickListener(): android.view.View.OnClickListener? = onClickListenerValue
    open fun setOnClickListener(l: android.view.View.OnClickListener?) { onClickListenerValue = l }
    open fun getId(): String = idValue
    open fun setId(id: String?) { idValue = id ?: "" }
    open fun getExtras(): android.os.Bundle = extrasValue
    override fun toString(): String = "TextClassification{text=" + textValue + ", entities=" + entities.size + "}"
    override fun hashCode(): Int = textValue.hashCode() * 31 + entities.hashCode()
    open fun describeContents(): Int = 0
    open fun writeToParcel(dest: android.os.Parcel?, flags: Int) {
        if (dest == null) return
        dest.writeString(textValue)
        dest.writeInt(entities.size)
        for (k in entities.keys) { dest.writeString(k); dest.writeFloat(entities[k] ?: 0f) }
        dest.writeString(idValue)
        dest.writeValue(labelValue?.toString())
    }
    open class Builder {
        private val result: TextClassification = TextClassification()
        open fun setText(text: String?): Builder { result.textValue = text ?: ""; return this }
        open fun setEntityType(type: String?, confidence: Float): Builder { if (type != null) result.entities[type] = confidence; return this }
        open fun addAction(action: Any?): Builder { if (action != null) result.actions.add(action); return this }
        open fun setIcon(d: android.graphics.drawable.Drawable?): Builder { result.iconValue = d; return this }
        open fun setLabel(l: CharSequence?): Builder { result.labelValue = l; return this }
        open fun setIntent(i: android.content.Intent?): Builder { result.intentValue = i; return this }
        open fun setOnClickListener(l: android.view.View.OnClickListener?): Builder { result.onClickListenerValue = l; return this }
        open fun setId(id: String?): Builder { result.idValue = id ?: ""; return this }
        open fun setExtras(b: android.os.Bundle?): Builder { if (b != null) result.extrasValue = b; return this }
        open fun build(): TextClassification = result
    }
    companion object {
        @JvmStatic fun create(text: String?, entities: HashMap<String, Float>): TextClassification {
            val c = TextClassification(text); c.entities.putAll(entities); return c
        }
    }
}

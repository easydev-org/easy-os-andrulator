package android.view.inputmethod

import andru.stub.Stub

open class BaseInputConnection {
    constructor(landroidviewview: android.view.View, z: Boolean)
    open fun sendKeyEvent(landroidviewkeyevent: android.view.KeyEvent): Boolean = false
}

open class CompletionInfo {
    constructor()
    open fun getText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
}

open class CorrectionInfo {
    constructor()
}

open class CursorAnchorInfo {
    constructor()

    open class Builder {
        constructor()
        open fun addCharacterBounds(i: Int, f: Float, f2: Float, f3: Float, f4: Float, i2: Int): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun addVisibleLineBounds(f: Float, f2: Float, f3: Float, f4: Float): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun build(): android.view.inputmethod.CursorAnchorInfo = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo;", 2) as android.view.inputmethod.CursorAnchorInfo
        open fun reset(): Unit { }
        open fun setComposingText(i: Int, ljavalangcharsequence: CharSequence): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setEditorBoundsInfo(landroidviewinputmethodeditorboundsinfo: android.view.inputmethod.EditorBoundsInfo): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setInsertionMarkerLocation(f: Float, f2: Float, f3: Float, f4: Float, i: Int): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setMatrix(landroidgraphicsmatrix: android.graphics.Matrix): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setSelectionRange(i: Int, i2: Int): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
    }
}

open class DeleteGesture {
    constructor()
    open fun getDeletionArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
    open fun getGranularity(): Int = 0
}

open class DeleteRangeGesture {
    constructor()
    open fun getDeletionEndArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
    open fun getDeletionStartArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
    open fun getGranularity(): Int = 0
}

open class EditorBoundsInfo {
    constructor()

    open class Builder {
        constructor()
        open fun build(): android.view.inputmethod.EditorBoundsInfo = Stub.make("Landroid/view/inputmethod/EditorBoundsInfo;", 2) as android.view.inputmethod.EditorBoundsInfo
        open fun setEditorBounds(landroidgraphicsrectf: android.graphics.RectF): android.view.inputmethod.EditorBoundsInfo.Builder = Stub.make("Landroid/view/inputmethod/EditorBoundsInfo\$Builder;", 2) as android.view.inputmethod.EditorBoundsInfo.Builder
        open fun setHandwritingBounds(landroidgraphicsrectf: android.graphics.RectF): android.view.inputmethod.EditorBoundsInfo.Builder = Stub.make("Landroid/view/inputmethod/EditorBoundsInfo\$Builder;", 2) as android.view.inputmethod.EditorBoundsInfo.Builder
    }
}

open class EditorInfo {
    constructor()
    @JvmField var contentMimeTypes: Array<Any?> = Stub.make("[Ljava/lang/String;", 1) as Array<Any?>
    @JvmField var extras: android.os.Bundle = Stub.make("Landroid/os/Bundle;", 1) as android.os.Bundle
    @JvmField var hintLocales: android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 1) as android.os.LocaleList
    @JvmField var imeOptions: Int = 0
    @JvmField var initialSelEnd: Int = 0
    @JvmField var initialSelStart: Int = 0
    @JvmField var inputType: Int = 0
    @JvmField var privateImeOptions: String = ""
    open fun getInitialSelectedText(i: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getInitialTextAfterCursor(i: Int, i2: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getInitialTextBeforeCursor(i: Int, i2: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun setInitialSurroundingSubText(ljavalangcharsequence: CharSequence, i: Int): Unit { }
    open fun setSupportedHandwritingGesturePreviews(ljavautilset: MutableSet<Any?>): Unit { }
    open fun setSupportedHandwritingGestures(ljavautillist: MutableList<Any?>): Unit { }
}

open class ExtractedText {
    constructor()
    @JvmField var flags: Int = 0
    @JvmField var partialEndOffset: Int = 0
    @JvmField var partialStartOffset: Int = 0
    @JvmField var selectionEnd: Int = 0
    @JvmField var selectionStart: Int = 0
    @JvmField var startOffset: Int = 0
    @JvmField var text: CharSequence = Stub.make("Ljava/lang/CharSequence;", 1) as CharSequence
}

open class ExtractedTextRequest {
    constructor()
    @JvmField var token: Int = 0
}

open class HandwritingGesture {
    constructor()
    open fun getFallbackText(): String = ""
}

open class InputConnection {
    constructor()
    open fun beginBatchEdit(): Boolean = false
    open fun clearMetaKeyStates(i: Int): Boolean = false
    open fun closeConnection(): Unit { }
    open fun commitCompletion(landroidviewinputmethodcompletioninfo: android.view.inputmethod.CompletionInfo): Boolean = false
    open fun commitContent(landroidviewinputmethodinputcontentinfo: android.view.inputmethod.InputContentInfo, i: Int, landroidosbundle: android.os.Bundle): Boolean = false
    open fun commitCorrection(landroidviewinputmethodcorrectioninfo: android.view.inputmethod.CorrectionInfo): Boolean = false
    open fun commitText(ljavalangcharsequence: CharSequence, i: Int): Boolean = false
    open fun deleteSurroundingText(i: Int, i2: Int): Boolean = false
    open fun deleteSurroundingTextInCodePoints(i: Int, i2: Int): Boolean = false
    open fun endBatchEdit(): Boolean = false
    open fun finishComposingText(): Boolean = false
    open fun getCursorCapsMode(i: Int): Int = 0
    open fun getExtractedText(landroidviewinputmethodextractedtextrequest: android.view.inputmethod.ExtractedTextRequest, i: Int): android.view.inputmethod.ExtractedText = Stub.make("Landroid/view/inputmethod/ExtractedText;", 2) as android.view.inputmethod.ExtractedText
    open fun getHandler(): android.os.Handler = Stub.make("Landroid/os/Handler;", 2) as android.os.Handler
    open fun getSelectedText(i: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTextAfterCursor(i: Int, i2: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTextBeforeCursor(i: Int, i2: Int): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun performContextMenuAction(i: Int): Boolean = false
    open fun performEditorAction(i: Int): Boolean = false
    open fun performHandwritingGesture(landroidviewinputmethodhandwritinggesture: android.view.inputmethod.HandwritingGesture, ljavautilconcurrentexecutor: java.util.concurrent.Executor, ljavautilfunctionintconsumer: Any?): Unit { }
    open fun performPrivateCommand(ljavalangstring: String, landroidosbundle: android.os.Bundle): Boolean = false
    open fun previewHandwritingGesture(landroidviewinputmethodpreviewablehandwritinggesture: android.view.inputmethod.PreviewableHandwritingGesture, landroidoscancellationsignal: android.os.CancellationSignal): Boolean = false
    open fun reportFullscreenMode(z: Boolean): Boolean = false
    open fun requestCursorUpdates(i: Int): Boolean = false
    open fun sendKeyEvent(landroidviewkeyevent: android.view.KeyEvent): Boolean = false
    open fun setComposingRegion(i: Int, i2: Int): Boolean = false
    open fun setComposingText(ljavalangcharsequence: CharSequence, i: Int): Boolean = false
    open fun setSelection(i: Int, i2: Int): Boolean = false
}

open class InputConnectionWrapper {
    constructor(landroidviewinputmethodinputconnection: android.view.inputmethod.InputConnection, z: Boolean)
    open fun commitContent(landroidviewinputmethodinputcontentinfo: android.view.inputmethod.InputContentInfo, i: Int, landroidosbundle: android.os.Bundle): Boolean = false
    open fun performPrivateCommand(ljavalangstring: String, landroidosbundle: android.os.Bundle): Boolean = false
}

open class InputContentInfo {
    constructor(landroidneturi: android.net.Uri, landroidcontentclipdescription: android.content.ClipDescription, landroidneturi2: android.net.Uri)
    open fun getContentUri(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    open fun getDescription(): android.content.ClipDescription = Stub.make("Landroid/content/ClipDescription;", 2) as android.content.ClipDescription
    open fun getLinkUri(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    open fun releasePermission(): Unit { }
    open fun requestPermission(): Unit { }
}

open class InputMethodManager {
    constructor()
    open fun acceptStylusHandwritingDelegation(landroidviewview: android.view.View): Boolean = false
    open fun dispatchKeyEventFromInputMethod(landroidviewview: android.view.View, landroidviewkeyevent: android.view.KeyEvent): Unit { }
    open fun hideSoftInputFromWindow(landroidosibinder: android.os.IBinder, i: Int): Boolean = false
    open fun isActive(): Boolean = false
    open fun isActive(landroidviewview: android.view.View): Boolean = false
    open fun prepareStylusHandwritingDelegation(landroidviewview: android.view.View): Unit { }
    open fun restartInput(landroidviewview: android.view.View): Unit { }
    open fun showSoftInput(landroidviewview: android.view.View, i: Int): Boolean = false
    open fun startStylusHandwriting(landroidviewview: android.view.View): Unit { }
    open fun updateCursorAnchorInfo(landroidviewview: android.view.View, landroidviewinputmethodcursoranchorinfo: android.view.inputmethod.CursorAnchorInfo): Unit { }
    open fun updateExtractedText(landroidviewview: android.view.View, i: Int, landroidviewinputmethodextractedtext: android.view.inputmethod.ExtractedText): Unit { }
    open fun updateSelection(landroidviewview: android.view.View, i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun getEnabledInputMethodList(): MutableList<Any?> = ArrayList()
    open fun getInputMethodList(): MutableList<Any?> = ArrayList()
}

open class InsertGesture {
    constructor()
    open fun getInsertionPoint(): android.graphics.PointF = Stub.make("Landroid/graphics/PointF;", 2) as android.graphics.PointF
    open fun getTextToInsert(): String = ""
}

open class JoinOrSplitGesture {
    constructor()
    open fun getJoinOrSplitPoint(): android.graphics.PointF = Stub.make("Landroid/graphics/PointF;", 2) as android.graphics.PointF
}

open class PreviewableHandwritingGesture {
    constructor()
}

open class RemoveSpaceGesture {
    constructor()
    open fun getEndPoint(): android.graphics.PointF = Stub.make("Landroid/graphics/PointF;", 2) as android.graphics.PointF
    open fun getStartPoint(): android.graphics.PointF = Stub.make("Landroid/graphics/PointF;", 2) as android.graphics.PointF
}

open class SelectGesture {
    constructor()
    open fun getGranularity(): Int = 0
    open fun getSelectionArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
}

open class SelectRangeGesture {
    constructor()
    open fun getGranularity(): Int = 0
    open fun getSelectionEndArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
    open fun getSelectionStartArea(): android.graphics.RectF = Stub.make("Landroid/graphics/RectF;", 2) as android.graphics.RectF
}

open class TextAttribute {
    constructor()
    open fun getTextConversionSuggestions(): MutableList<String> = ArrayList()
    open fun getExtras(): android.os.PersistableBundle = android.os.PersistableBundle()
    open fun isTextSuggestionSelected(): Boolean = false
    open fun describeContents(): Int = 0
    open fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
    companion object { @JvmField val CREATOR: android.os.Parcelable.Creator<TextAttribute>? = null }
}

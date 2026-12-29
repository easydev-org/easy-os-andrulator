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
    private val text = StringBuilder()
    private var selectionStart: Int = 0
    private var selectionEnd: Int = 0
    private var composingStart: Int = -1
    private var composingEnd: Int = -1
    private var batchDepth: Int = 0
    private var lastEditorAction: Int = 0
    private var lastMetaState: Int = 0
    private var lastKeyEvent: android.view.KeyEvent? = null
    private var lastPrivateCommand: String? = null
    private var closed: Boolean = false
    private var fullscreen: Boolean = false
    constructor()
    open fun beginBatchEdit(): Boolean { batchDepth += 1; return true }
    open fun clearMetaKeyStates(states: Int): Boolean { lastMetaState = lastMetaState and states.inv(); return true }
    open fun closeConnection() { closed = true }
    open fun commitCompletion(info: android.view.inputmethod.CompletionInfo?): Boolean = true
    open fun commitContent(info: android.view.inputmethod.InputContentInfo?, flags: Int, opts: android.os.Bundle?): Boolean = true
    open fun commitCorrection(info: android.view.inputmethod.CorrectionInfo?): Boolean = true
    open fun commitText(t: CharSequence?, newCursorPosition: Int): Boolean {
        val s = t?.toString() ?: ""
        val a = selectionStart.coerceIn(0, text.length); val b = selectionEnd.coerceIn(0, text.length)
        val lo = minOf(a, b); val hi = maxOf(a, b)
        text.replace(lo, hi, s)
        selectionStart = lo + s.length; selectionEnd = selectionStart
        return true
    }
    open fun deleteSurroundingText(before: Int, after: Int): Boolean {
        val a = selectionStart.coerceIn(0, text.length); val b = selectionEnd.coerceIn(0, text.length)
        val lo = minOf(a, b); val hi = maxOf(a, b)
        val from = (lo - before).coerceAtLeast(0); val to = (hi + after).coerceAtMost(text.length)
        text.delete(from, to)
        selectionStart = from; selectionEnd = from
        return true
    }
    open fun deleteSurroundingTextInCodePoints(before: Int, after: Int): Boolean = deleteSurroundingText(before, after)
    open fun endBatchEdit(): Boolean { if (batchDepth > 0) batchDepth -= 1; return true }
    open fun finishComposingText(): Boolean { composingStart = -1; composingEnd = -1; return true }
    open fun getCursorCapsMode(reqModes: Int): Int = 0
    open fun getExtractedText(request: android.view.inputmethod.ExtractedTextRequest?, flags: Int): android.view.inputmethod.ExtractedText? {
        val et = android.view.inputmethod.ExtractedText()
        et.text = text.toString(); et.startOffset = 0; et.selectionStart = selectionStart; et.selectionEnd = selectionEnd
        return et
    }
    open fun getHandler(): android.os.Handler = android.os.Handler(android.os.Looper.getMainLooper())
    open fun getSelectedText(flags: Int): CharSequence? {
        val a = minOf(selectionStart, selectionEnd).coerceIn(0, text.length); val b = maxOf(selectionStart, selectionEnd).coerceIn(0, text.length)
        return text.substring(a, b)
    }
    open fun getTextAfterCursor(n: Int, flags: Int): CharSequence? {
        val pos = maxOf(selectionStart, selectionEnd).coerceIn(0, text.length)
        return text.substring(pos, (pos + n).coerceAtMost(text.length))
    }
    open fun getTextBeforeCursor(n: Int, flags: Int): CharSequence? {
        val pos = minOf(selectionStart, selectionEnd).coerceIn(0, text.length)
        return text.substring((pos - n).coerceAtLeast(0), pos)
    }
    open fun performContextMenuAction(id: Int): Boolean = true
    open fun performEditorAction(actionCode: Int): Boolean { lastEditorAction = actionCode; return true }
    open fun performHandwritingGesture(gesture: android.view.inputmethod.HandwritingGesture?, executor: java.util.concurrent.Executor?, consumer: Any?) { }
    open fun performPrivateCommand(action: String?, data: android.os.Bundle?): Boolean { lastPrivateCommand = action; return true }
    open fun previewHandwritingGesture(gesture: android.view.inputmethod.PreviewableHandwritingGesture?, cancellationSignal: android.os.CancellationSignal?): Boolean = false
    open fun reportFullscreenMode(enabled: Boolean): Boolean { fullscreen = enabled; return true }
    open fun requestCursorUpdates(cursorUpdateMode: Int): Boolean = true
    open fun sendKeyEvent(event: android.view.KeyEvent?): Boolean { lastKeyEvent = event; return true }
    open fun setComposingRegion(start: Int, end: Int): Boolean { composingStart = start; composingEnd = end; return true }
    open fun setComposingText(t: CharSequence?, newCursorPosition: Int): Boolean { val ok = commitText(t, newCursorPosition); composingStart = 0; composingEnd = text.length; return ok }
    open fun setSelection(start: Int, end: Int): Boolean { selectionStart = start.coerceIn(0, text.length); selectionEnd = end.coerceIn(0, text.length); return true }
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
    private var activeValue: Boolean = false
    private var activeView: android.view.View? = null
    private var shown: Boolean = false
    private var lastShownView: android.view.View? = null
    private var lastRestartedView: android.view.View? = null
    private var lastSelection: IntArray? = null
    private var lastExtracted: android.view.inputmethod.ExtractedText? = null
    private var lastCursorAnchor: android.view.inputmethod.CursorAnchorInfo? = null
    private var lastDispatchedKey: android.view.KeyEvent? = null
    private var handwritingStarted: Boolean = false
    constructor()
    open fun acceptStylusHandwritingDelegation(view: android.view.View?): Boolean = true
    open fun dispatchKeyEventFromInputMethod(view: android.view.View?, event: android.view.KeyEvent?) { lastDispatchedKey = event }
    open fun hideSoftInputFromWindow(windowToken: android.os.IBinder?, flags: Int): Boolean { shown = false; return true }
    open fun isActive(): Boolean = activeValue
    open fun isActive(view: android.view.View?): Boolean = activeValue && (view == null || view === activeView)
    open fun prepareStylusHandwritingDelegation(view: android.view.View?) { }
    open fun restartInput(view: android.view.View?) { lastRestartedView = view }
    open fun showSoftInput(view: android.view.View?, flags: Int): Boolean { shown = true; lastShownView = view; return true }
    open fun startStylusHandwriting(view: android.view.View?) { handwritingStarted = true }
    open fun updateCursorAnchorInfo(view: android.view.View?, info: android.view.inputmethod.CursorAnchorInfo?) { lastCursorAnchor = info }
    open fun updateExtractedText(view: android.view.View?, token: Int, text: android.view.inputmethod.ExtractedText?) { lastExtracted = text }
    open fun updateSelection(view: android.view.View?, selStart: Int, selEnd: Int, compStart: Int, compEnd: Int) { lastSelection = intArrayOf(selStart, selEnd, compStart, compEnd) }
    open fun getEnabledInputMethodList(): MutableList<Any?> = ArrayList()
    open fun getInputMethodList(): MutableList<Any?> = ArrayList()
    internal fun setActive(v: Boolean, view: android.view.View? = null) { activeValue = v; activeView = view }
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

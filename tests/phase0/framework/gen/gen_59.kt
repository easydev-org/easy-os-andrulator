package android.view.inputmethod

import andru.stub.Stub

open class BaseInputConnection {
    private var lastKeyEvent: android.view.KeyEvent? = null
    private var keyEventCount: Int = 0
    private var targetView: android.view.View? = null
    private var fullEditor: Boolean = false
    private var editableValue: android.text.Editable? = null
    private var textValue: StringBuilder = StringBuilder()
    private var selectionStart: Int = 0
    private var selectionEnd: Int = 0
    constructor()
    constructor(targetView: android.view.View?, fullEditor: Boolean) { this.targetView = targetView; this.fullEditor = fullEditor }
    open fun sendKeyEvent(event: android.view.KeyEvent?): Boolean {
        if (event == null) return false
        lastKeyEvent = event; keyEventCount++
        return true
    }
    fun getLastKeyEvent(): android.view.KeyEvent? = lastKeyEvent
    fun getKeyEventCount(): Int = keyEventCount
    open fun getEditable(): android.text.Editable? = editableValue
    fun setEditable(e: android.text.Editable?) { editableValue = e }
    open fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
        val s = text?.toString() ?: return false
        val lo = minOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        val hi = maxOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        textValue.replace(lo, hi, s)
        selectionStart = lo + s.length; selectionEnd = selectionStart
        return true
    }
    open fun deleteSurroundingText(beforeLength: Int, afterLength: Int): Boolean {
        val lo = minOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        val hi = maxOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        val from = (lo - beforeLength).coerceAtLeast(0); val to = (hi + afterLength).coerceAtMost(textValue.length)
        textValue.delete(from, to)
        selectionStart = from; selectionEnd = from
        return true
    }
    open fun finishComposingText(): Boolean = true
    open fun getTextBeforeCursor(length: Int, flags: Int): CharSequence {
        val pos = minOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        return textValue.substring((pos - length).coerceAtLeast(0), pos)
    }
    open fun getTextAfterCursor(length: Int, flags: Int): CharSequence {
        val pos = maxOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        return textValue.substring(pos, (pos + length).coerceAtMost(textValue.length))
    }
    open fun getSelectedText(flags: Int): CharSequence {
        val lo = minOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        val hi = maxOf(selectionStart, selectionEnd).coerceIn(0, textValue.length)
        return textValue.substring(lo, hi)
    }
    fun setSelection(start: Int, end: Int) { selectionStart = start; selectionEnd = end }
    fun getText(): String = textValue.toString()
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
        private var resetCount: Int = 0
        private var selectionStart: Int = -1
        private var selectionEnd: Int = -1
        private var composingText: CharSequence? = null
        open fun reset() { resetCount++; selectionStart = -1; selectionEnd = -1; composingText = null }
        open fun getResetCount(): Int = resetCount
        open fun getSelectionStart(): Int = selectionStart
        open fun getSelectionEnd(): Int = selectionEnd
        open fun getComposingText(): CharSequence? = composingText
        open fun setComposingText(i: Int, ljavalangcharsequence: CharSequence): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setEditorBoundsInfo(landroidviewinputmethodeditorboundsinfo: android.view.inputmethod.EditorBoundsInfo): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setInsertionMarkerLocation(f: Float, f2: Float, f3: Float, f4: Float, i: Int): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setMatrix(landroidgraphicsmatrix: android.graphics.Matrix): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
        open fun setSelectionRange(i: Int, i2: Int): android.view.inputmethod.CursorAnchorInfo.Builder = Stub.make("Landroid/view/inputmethod/CursorAnchorInfo\$Builder;", 2) as android.view.inputmethod.CursorAnchorInfo.Builder
    }
}

open class DeleteGesture {
    private var deletionAreaValue: android.graphics.RectF? = null
    private var granularityValue: Int = 0
    constructor()
    constructor(area: android.graphics.RectF?, granularity: Int) { deletionAreaValue = area; granularityValue = granularity }
    open fun getDeletionArea(): android.graphics.RectF? = deletionAreaValue
    open fun getGranularity(): Int = granularityValue
}

open class DeleteRangeGesture {
    private var startArea: android.graphics.RectF? = null
    private var endArea: android.graphics.RectF? = null
    private var granularityValue: Int = 0
    constructor()
    constructor(startArea: android.graphics.RectF?, endArea: android.graphics.RectF?, granularity: Int) { this.startArea = startArea; this.endArea = endArea; granularityValue = granularity }
    open fun getDeletionEndArea(): android.graphics.RectF? = endArea
    open fun getDeletionStartArea(): android.graphics.RectF? = startArea
    open fun getGranularity(): Int = granularityValue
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
    private var initialSurroundingText: CharSequence? = null
    private var initialSurroundingStart: Int = 0
    private var handwritingGestures: MutableList<Any?> = ArrayList()
    private var handwritingPreviews: MutableSet<Any?> = HashSet()
    open fun getInitialSelectedText(flags: Int): CharSequence? {
        val t = initialSurroundingText ?: return null
        val a = minOf(initialSelStart, initialSelEnd).coerceIn(0, t.length); val b = maxOf(initialSelStart, initialSelEnd).coerceIn(0, t.length)
        return t.subSequence(a, b)
    }
    open fun getInitialTextAfterCursor(length: Int, flags: Int): CharSequence? {
        val t = initialSurroundingText ?: return null
        val pos = maxOf(initialSelStart, initialSelEnd).coerceIn(0, t.length)
        return t.subSequence(pos, (pos + length).coerceAtMost(t.length))
    }
    open fun getInitialTextBeforeCursor(length: Int, flags: Int): CharSequence? {
        val t = initialSurroundingText ?: return null
        val pos = minOf(initialSelStart, initialSelEnd).coerceIn(0, t.length)
        return t.subSequence((pos - length).coerceAtLeast(0), pos)
    }
    open fun setInitialSurroundingSubText(subject: CharSequence?, subTextStart: Int) { initialSurroundingText = subject; initialSurroundingStart = subTextStart }
    open fun setSupportedHandwritingGesturePreviews(set: MutableSet<Any?>?) { if (set != null) handwritingPreviews = set }
    open fun setSupportedHandwritingGestures(list: MutableList<Any?>?) { if (list != null) handwritingGestures = list }
    open fun getSupportedHandwritingGestures(): MutableList<Any?> = handwritingGestures
    open fun getSupportedHandwritingGesturePreviews(): MutableSet<Any?> = handwritingPreviews
    open fun getInitialSurroundingText(): CharSequence? = initialSurroundingText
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
    private var fallbackTextValue: String = ""
    constructor()
    constructor(fallbackText: String?) { fallbackTextValue = fallbackText ?: "" }
    open fun getFallbackText(): String = fallbackTextValue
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
    private var lastHandwritingGesture: android.view.inputmethod.HandwritingGesture? = null
    private var lastHandwritingExecutor: java.util.concurrent.Executor? = null
    private var lastHandwritingConsumer: Any? = null
    private var lastPreviewGesture: android.view.inputmethod.PreviewableHandwritingGesture? = null
    open fun getCursorCapsMode(reqModes: Int): Int {
        // MODE_AT_START (1): capitalize at position 0; MODE_AT_END (2): after a sentence terminator.
        var caps = 0
        val pos = minOf(selectionStart, selectionEnd).coerceIn(0, text.length)
        if ((reqModes and 1) != 0 && pos == 0) caps = caps or 1
        if ((reqModes and 2) != 0) {
            val before = if (pos > 0) text[pos - 1] else ' '
            if (before == '.' || before == '!' || before == '?' || before == '\n') caps = caps or 2
        }
        return caps
    }
    fun getLastHandwritingGesture(): android.view.inputmethod.HandwritingGesture? = lastHandwritingGesture
    fun getLastPreviewGesture(): android.view.inputmethod.PreviewableHandwritingGesture? = lastPreviewGesture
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
    open fun performHandwritingGesture(gesture: android.view.inputmethod.HandwritingGesture?, executor: java.util.concurrent.Executor?, consumer: Any?) {
        lastHandwritingGesture = gesture; lastHandwritingExecutor = executor; lastHandwritingConsumer = consumer
    }
    open fun performPrivateCommand(action: String?, data: android.os.Bundle?): Boolean { lastPrivateCommand = action; return true }
    open fun previewHandwritingGesture(gesture: android.view.inputmethod.PreviewableHandwritingGesture?, cancellationSignal: android.os.CancellationSignal?): Boolean {
        if (cancellationSignal != null && cancellationSignal.isCanceled()) return false
        lastPreviewGesture = gesture
        return gesture != null
    }
    open fun reportFullscreenMode(enabled: Boolean): Boolean { fullscreen = enabled; return true }
    open fun requestCursorUpdates(cursorUpdateMode: Int): Boolean = true
    open fun sendKeyEvent(event: android.view.KeyEvent?): Boolean { lastKeyEvent = event; return true }
    open fun setComposingRegion(start: Int, end: Int): Boolean { composingStart = start; composingEnd = end; return true }
    open fun setComposingText(t: CharSequence?, newCursorPosition: Int): Boolean { val ok = commitText(t, newCursorPosition); composingStart = 0; composingEnd = text.length; return ok }
    open fun setSelection(start: Int, end: Int): Boolean { selectionStart = start.coerceIn(0, text.length); selectionEnd = end.coerceIn(0, text.length); return true }
}

open class InputConnectionWrapper {
    private var target: android.view.inputmethod.InputConnection? = null
    private var mutableValue: Boolean = false
    private var lastCommitContent: android.view.inputmethod.InputContentInfo? = null
    private var lastPrivateCommand: String? = null
    constructor()
    constructor(target: android.view.inputmethod.InputConnection?, mutable: Boolean) { this.target = target; mutableValue = mutable }
    open fun setTarget(target: android.view.inputmethod.InputConnection?) { if (!mutableValue) throw UnsupportedOperationException("not mutable"); this.target = target }
    open fun getTarget(): android.view.inputmethod.InputConnection? = target
    open fun commitContent(inputContentInfo: android.view.inputmethod.InputContentInfo?, flags: Int, opts: android.os.Bundle?): Boolean {
        lastCommitContent = inputContentInfo
        val t = target
        return if (t != null) t.commitContent(inputContentInfo, flags, opts) else inputContentInfo != null
    }
    open fun performPrivateCommand(action: String?, data: android.os.Bundle?): Boolean {
        lastPrivateCommand = action
        val t = target
        return if (t != null) t.performPrivateCommand(action, data) else action != null
    }
    fun getLastCommitContent(): android.view.inputmethod.InputContentInfo? = lastCommitContent
    fun getLastPrivateCommand(): String? = lastPrivateCommand
}

open class InputContentInfo {
    private var contentUriValue: android.net.Uri? = null
    private var descriptionValue: android.content.ClipDescription? = null
    private var linkUriValue: android.net.Uri? = null
    private var permissionRequested: Boolean = false
    private var permissionReleased: Boolean = false
    constructor()
    constructor(contentUri: android.net.Uri?, description: android.content.ClipDescription?, linkUri: android.net.Uri?) {
        contentUriValue = contentUri; descriptionValue = description; linkUriValue = linkUri
    }
    open fun getContentUri(): android.net.Uri? = contentUriValue
    open fun getDescription(): android.content.ClipDescription? = descriptionValue
    open fun getLinkUri(): android.net.Uri? = linkUriValue
    open fun requestPermission() { permissionRequested = true; permissionReleased = false }
    open fun releasePermission() { permissionReleased = true; permissionRequested = false }
    fun isPermissionRequested(): Boolean = permissionRequested
    fun isPermissionReleased(): Boolean = permissionReleased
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
    private var delegationView: android.view.View? = null
    open fun prepareStylusHandwritingDelegation(view: android.view.View?) { delegationView = view }
    open fun getDelegationView(): android.view.View? = delegationView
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
    private var insertionPoint: android.graphics.PointF? = null
    private var textToInsert: String = ""
    constructor()
    constructor(point: android.graphics.PointF?, text: String?) { insertionPoint = point; textToInsert = text ?: "" }
    open fun getInsertionPoint(): android.graphics.PointF? = insertionPoint
    open fun getTextToInsert(): String = textToInsert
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
    private var selectionArea: android.graphics.RectF? = null
    private var granularityValue: Int = 0
    constructor()
    constructor(area: android.graphics.RectF?, granularity: Int) { selectionArea = area; granularityValue = granularity }
    open fun getGranularity(): Int = granularityValue
    open fun getSelectionArea(): android.graphics.RectF? = selectionArea
}

open class SelectRangeGesture {
    private var startArea: android.graphics.RectF? = null
    private var endArea: android.graphics.RectF? = null
    private var granularityValue: Int = 0
    constructor()
    constructor(startArea: android.graphics.RectF?, endArea: android.graphics.RectF?, granularity: Int) { this.startArea = startArea; this.endArea = endArea; granularityValue = granularity }
    open fun getGranularity(): Int = granularityValue
    open fun getSelectionEndArea(): android.graphics.RectF? = endArea
    open fun getSelectionStartArea(): android.graphics.RectF? = startArea
}

open class TextAttribute {
    private var suggestionSelected: Boolean = false
    private var suggestions: MutableList<String> = ArrayList()
    private var extrasValue: android.os.PersistableBundle = android.os.PersistableBundle()
    constructor()
    constructor(suggestionSelected: Boolean) { this.suggestionSelected = suggestionSelected }
    open fun getTextConversionSuggestions(): MutableList<String> = suggestions
    open fun getExtras(): android.os.PersistableBundle = extrasValue
    open fun isTextSuggestionSelected(): Boolean = suggestionSelected
    open fun setTextSuggestionSelected(b: Boolean) { suggestionSelected = b }
    open fun describeContents(): Int = 0
    open fun writeToParcel(dest: android.os.Parcel?, flags: Int) {
        if (dest == null) return
        dest.writeInt(if (suggestionSelected) 1 else 0)
        dest.writeInt(suggestions.size)
        for (s in suggestions) dest.writeString(s)
    }
    companion object { @JvmField val CREATOR: android.os.Parcelable.Creator<TextAttribute>? = null }
}

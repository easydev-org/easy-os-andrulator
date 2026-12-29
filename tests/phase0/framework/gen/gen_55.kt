package android.view.accessibility

import andru.stub.Stub

open class AccessibilityEvent : android.view.accessibility.AccessibilityRecord {
    private var eventTypeValue: Int = 0
    private var actionValue: Int = 0
    private var contentChangeTypesValue: Int = 0
    private var movementGranularityValue: Int = 0
    private var textChangeTypes: Int = 0
    private var accessibilityDataSensitiveValue: Boolean = false
    private var packageNameValue: CharSequence? = null
    private val records = ArrayList<android.view.accessibility.AccessibilityRecord>()
    constructor() : super()
    internal constructor(eventType: Int) : super() { eventTypeValue = eventType }
    open fun appendRecord(record: android.view.accessibility.AccessibilityRecord) { records.add(record) }
    open fun getAction(): Int = actionValue
    override open fun getContentChangeTypes(): Int = contentChangeTypesValue
    open fun getTextChangeTypes(): Int = textChangeTypes
    open fun setTextChangeTypes(types: Int) { textChangeTypes = types }
    open fun getEventType(): Int = eventTypeValue
    open fun getMovementGranularity(): Int = movementGranularityValue
    open fun getRecord(i: Int): android.view.accessibility.AccessibilityRecord? = if (i in 0 until records.size) records[i] else null
    open fun getRecordCount(): Int = records.size
    open fun getPackageName(): CharSequence? = packageNameValue
    open fun isAccessibilityDataSensitive(): Boolean = accessibilityDataSensitiveValue
    open fun setAccessibilityDataSensitive(z: Boolean) { accessibilityDataSensitiveValue = z }
    open fun setAction(i: Int) { actionValue = i }
    override open fun setContentChangeTypes(i: Int) { contentChangeTypesValue = i }
    open fun setEventType(i: Int) { eventTypeValue = i }
    open fun setMovementGranularity(i: Int) { movementGranularityValue = i }
    open fun setPackageName(packageName: CharSequence?) { packageNameValue = packageName }
    companion object {
        private val pool = ArrayList<AccessibilityEvent>()
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityEvent = AccessibilityEvent()
        @JvmStatic fun obtain(eventType: Int): android.view.accessibility.AccessibilityEvent = AccessibilityEvent(eventType)
    }
}

open class AccessibilityManager {
    private var enabledValue: Boolean = false
    private var touchExplorationValue: Boolean = false
    private var requestFromToolValue: Boolean = false
    private val stateListeners = java.util.ArrayList<AccessibilityStateChangeListener>()
    private val touchListeners = java.util.ArrayList<TouchExplorationStateChangeListener>()
    private val sentEvents = java.util.ArrayList<android.view.accessibility.AccessibilityEvent>()
    constructor()
    open fun addAccessibilityStateChangeListener(listener: AccessibilityStateChangeListener?): Boolean { if (listener == null || stateListeners.contains(listener)) return false; stateListeners.add(listener); return true }
    open fun addTouchExplorationStateChangeListener(listener: TouchExplorationStateChangeListener?): Boolean { if (listener == null || touchListeners.contains(listener)) return false; touchListeners.add(listener); return true }
    open fun getEnabledAccessibilityServiceList(i: Int): MutableList<Any?> = ArrayList()
    open fun getInstalledAccessibilityServiceList(): MutableList<Any?> = ArrayList()
    open fun getRecommendedTimeoutMillis(originalTimeout: Int, uiContentFlags: Int): Int = originalTimeout
    open fun isEnabled(): Boolean = enabledValue
    open fun setEnabled(enabled: Boolean) { enabledValue = enabled; for (l in stateListeners) { try { l.onAccessibilityStateChanged(enabled) } catch (e: Throwable) { } } }
    open fun isRequestFromAccessibilityTool(): Boolean = requestFromToolValue
    open fun setRequestFromAccessibilityTool(v: Boolean) { requestFromToolValue = v }
    open fun isTouchExplorationEnabled(): Boolean = touchExplorationValue
    open fun setTouchExplorationEnabled(v: Boolean) { touchExplorationValue = v; for (l in touchListeners) { try { l.onTouchExplorationStateChanged(v) } catch (e: Throwable) { } } }
    open fun removeAccessibilityStateChangeListener(listener: AccessibilityStateChangeListener?): Boolean = stateListeners.remove(listener)
    open fun removeTouchExplorationStateChangeListener(listener: TouchExplorationStateChangeListener?): Boolean = touchListeners.remove(listener)
    open fun sendAccessibilityEvent(event: android.view.accessibility.AccessibilityEvent?) { if (event != null && enabledValue) sentEvents.add(event) }

    open class AccessibilityStateChangeListener {
        constructor()
        open fun onAccessibilityStateChanged(enabled: Boolean) { }
    }

    open class TouchExplorationStateChangeListener {
        constructor()
        open fun onTouchExplorationStateChanged(enabled: Boolean) { }
    }
}

open class AccessibilityNodeInfo {
    private var actionMask: Int = 0
    private val actionList = ArrayList<AccessibilityAction>()
    private val children = ArrayList<AccessibilityNodeInfo>()
    private var canOpenPopupValue: Boolean = false
    private var boundsInParent: android.graphics.Rect? = null
    private var boundsInScreen: android.graphics.Rect? = null
    private var boundsInWindow: android.graphics.Rect? = null
    private var checkedValue: Int = 0
    private var expandedStateValue: Int = 0
    private var inputTypeValue: Int = 0
    private var liveRegionValue: Int = 0
    private var maxTextLengthValue: Int = 0
    private var minDurationBetweenContentChangesValue: Any? = null
    private var movementGranularitiesValue: Int = 0
    private var supplementalDescriptionValue: CharSequence? = null
    private var textSelectionStartValue: Int = 0
    private var textSelectionEndValue: Int = 0
    private var uniqueIdValue: String = ""
    private var viewIdResourceNameValue: String = ""
    private var windowIdValue: Int = -1
    private var requestInitialAccessibilityFocusValue: Boolean = false
    private var accessibilityDataSensitiveValue: Boolean = false
    private var accessibilityFocusedValue: Boolean = false
    private var checkableValue: Boolean = false
    private var checkedBool: Boolean = false
    private var clickableValue: Boolean = false
    private var contentInvalidValue: Boolean = false
    private var contextClickableValue: Boolean = false
    private var dismissableValue: Boolean = false
    private var editableValue: Boolean = false
    private var enabledValue: Boolean = true
    private var fieldRequiredValue: Boolean = false
    private var focusableValue: Boolean = false
    private var focusedValue: Boolean = false
    private var headingValue: Boolean = false
    private var importantForAccessibilityValue: Boolean = false
    private var longClickableValue: Boolean = false
    private var multiLineValue: Boolean = false
    private var passwordValue: Boolean = false
    private var screenReaderFocusableValue: Boolean = false
    private var scrollableValue: Boolean = false
    private var selectedValue: Boolean = false
    private var showingHintTextValue: Boolean = false
    private var textEntryKeyValue: Boolean = false
    private var textSelectableValue: Boolean = false
    private var visibleToUserValue: Boolean = false
    private var classNameValue: CharSequence? = null
    private var contentDescriptionValue: CharSequence? = null
    private var errorValue: CharSequence? = null
    private var hintTextValue: CharSequence? = null
    private var packageNameValue: CharSequence? = null
    private var paneTitleValue: CharSequence? = null
    private var stateDescriptionValue: CharSequence? = null
    private var textValue: CharSequence? = null
    private var tooltipTextValue: CharSequence? = null
    private var containerTitleValue: CharSequence? = null
    private var drawingOrderValue: Int = 0
    private var sourceView: android.view.View? = null
    private var sourceNode: AccessibilityNodeInfo? = null
    private var parentView: android.view.View? = null
    private var parentNode: AccessibilityNodeInfo? = null
    private var labelFor: AccessibilityNodeInfo? = null
    private var labeledBy: AccessibilityNodeInfo? = null
    private var traversalAfter: AccessibilityNodeInfo? = null
    private var traversalBefore: AccessibilityNodeInfo? = null
    private var collectionInfoValue: CollectionInfo? = null
    private var collectionItemInfoValue: CollectionItemInfo? = null
    private var rangeInfoValue: RangeInfo? = null
    private var touchDelegateInfoValue: TouchDelegateInfo? = null
    private var availableExtraData = ArrayList<Any?>()
    private var windowValue: AccessibilityWindowInfo? = null
    constructor()
    internal constructor(view: android.view.View) { sourceView = view }
    open fun addAction(i: Int): Unit { actionMask = actionMask or i }
    open fun addChild(view: android.view.View) { children.add(AccessibilityNodeInfo(view)) }
    open fun addChild(view: android.view.View, virtualDescendantId: Int) { children.add(AccessibilityNodeInfo(view)) }
    open fun canOpenPopup(): Boolean = canOpenPopupValue
    open fun findAccessibilityNodeInfosByText(text: String): MutableList<Any?> {
        val out = ArrayList<Any?>()
        val t = textValue?.toString() ?: ""
        if (t.contains(text, ignoreCase = true)) out.add(this)
        return out
    }
    open fun findAccessibilityNodeInfosByViewId(id: String): MutableList<Any?> {
        val out = ArrayList<Any?>()
        if (viewIdResourceNameValue == id) out.add(this)
        return out
    }
    open fun getActionList(): MutableList<Any?> = ArrayList<Any?>(actionList)
    open fun getActions(): Int = actionMask
    open fun getAvailableExtraData(): MutableList<Any?> = availableExtraData
    open fun getBoundsInParent(outBounds: android.graphics.Rect) { boundsInParent?.let { outBounds.set(it) } }
    open fun getBoundsInScreen(outBounds: android.graphics.Rect) { boundsInScreen?.let { outBounds.set(it) } }
    open fun getBoundsInWindow(outBounds: android.graphics.Rect) { boundsInWindow?.let { outBounds.set(it) } }
    open fun getChild(index: Int): AccessibilityNodeInfo? = if (index in 0 until children.size) children[index] else null
    open fun getChild(index: Int, virtualDescendantId: Int): AccessibilityNodeInfo? = getChild(index)
    open fun getChildCount(): Int = children.size
    open fun getChecked(): Int = checkedValue
    open fun getExpandedState(): Int = expandedStateValue
    open fun getSupplementalDescription(): CharSequence? = supplementalDescriptionValue
    open fun isFieldRequired(): Boolean = fieldRequiredValue
    open fun getClassName(): CharSequence? = classNameValue
    open fun getCollectionInfo(): CollectionInfo? = collectionInfoValue
    open fun getCollectionItemInfo(): CollectionItemInfo? = collectionItemInfoValue
    open fun getContainerTitle(): CharSequence? = containerTitleValue
    open fun getContentDescription(): CharSequence? = contentDescriptionValue
    open fun getDrawingOrder(): Int = drawingOrderValue
    open fun getError(): CharSequence? = errorValue
    open fun getExtras(): android.os.Bundle = android.os.Bundle()
    open fun getHintText(): CharSequence? = hintTextValue
    open fun getInputType(): Int = inputTypeValue
    open fun getLabelFor(): AccessibilityNodeInfo? = labelFor
    open fun getLabeledBy(): AccessibilityNodeInfo? = labeledBy
    open fun getLiveRegion(): Int = liveRegionValue
    open fun getMaxTextLength(): Int = maxTextLengthValue
    open fun getMinDurationBetweenContentChanges(): Any? = minDurationBetweenContentChangesValue
    open fun getMovementGranularities(): Int = movementGranularitiesValue
    open fun getPackageName(): CharSequence? = packageNameValue
    open fun getPaneTitle(): CharSequence? = paneTitleValue
    open fun getParent(): AccessibilityNodeInfo? = parentNode
    open fun getParent(virtualDescendantId: Int): AccessibilityNodeInfo? = parentNode
    open fun getRangeInfo(): RangeInfo? = rangeInfoValue
    open fun getStateDescription(): CharSequence? = stateDescriptionValue
    open fun getText(): CharSequence? = textValue
    open fun getTextSelectionEnd(): Int = textSelectionEndValue
    open fun getTextSelectionStart(): Int = textSelectionStartValue
    open fun getTooltipText(): CharSequence? = tooltipTextValue
    open fun getTouchDelegateInfo(): TouchDelegateInfo? = touchDelegateInfoValue
    open fun getTraversalAfter(): AccessibilityNodeInfo? = traversalAfter
    open fun getTraversalBefore(): AccessibilityNodeInfo? = traversalBefore
    open fun getUniqueId(): String = uniqueIdValue
    open fun getViewIdResourceName(): String = viewIdResourceNameValue
    open fun getWindow(): AccessibilityWindowInfo? = windowValue
    open fun getWindowId(): Int = windowIdValue
    open fun hasRequestInitialAccessibilityFocus(): Boolean = requestInitialAccessibilityFocusValue
    open fun isAccessibilityDataSensitive(): Boolean = accessibilityDataSensitiveValue
    open fun isAccessibilityFocused(): Boolean = accessibilityFocusedValue
    open fun isCheckable(): Boolean = checkableValue
    open fun isChecked(): Boolean = checkedBool
    open fun isClickable(): Boolean = clickableValue
    open fun isContentInvalid(): Boolean = contentInvalidValue
    open fun isContextClickable(): Boolean = contextClickableValue
    open fun isDismissable(): Boolean = dismissableValue
    open fun isEditable(): Boolean = editableValue
    open fun isEnabled(): Boolean = enabledValue
    open fun isFocusable(): Boolean = focusableValue
    open fun isFocused(): Boolean = focusedValue
    open fun isHeading(): Boolean = headingValue
    open fun isImportantForAccessibility(): Boolean = importantForAccessibilityValue
    open fun isLongClickable(): Boolean = longClickableValue
    open fun isMultiLine(): Boolean = multiLineValue
    open fun isPassword(): Boolean = passwordValue
    open fun isScreenReaderFocusable(): Boolean = screenReaderFocusableValue
    open fun isScrollable(): Boolean = scrollableValue
    open fun isSelected(): Boolean = selectedValue
    open fun isShowingHintText(): Boolean = showingHintTextValue
    open fun isTextEntryKey(): Boolean = textEntryKeyValue
    open fun isTextSelectable(): Boolean = textSelectableValue
    open fun isVisibleToUser(): Boolean = visibleToUserValue
    open fun performAction(action: Int): Boolean = (actionMask and action) != 0 || action == 0
    open fun performAction(action: Int, arguments: android.os.Bundle?): Boolean = performAction(action)
    open fun refresh(): Boolean = sourceView != null
    open fun removeAction(action: AccessibilityAction?): Boolean { if (action == null) return false; val id = action.getId(); if ((actionMask and id) != 0) { actionMask = actionMask and id.inv(); actionList.remove(action); return true }; return false }
    open fun removeChild(view: android.view.View): Boolean = children.removeAll { it.sourceView === view }
    open fun removeChild(view: android.view.View, virtualDescendantId: Int): Boolean = removeChild(view)
    open fun setAccessibilityDataSensitive(z: Boolean) { accessibilityDataSensitiveValue = z }
    open fun setAccessibilityFocused(z: Boolean) { accessibilityFocusedValue = z }
    open fun setAvailableExtraData(data: MutableList<Any?>) { availableExtraData.clear(); availableExtraData.addAll(data) }
    open fun setBoundsInParent(rect: android.graphics.Rect) { boundsInParent = android.graphics.Rect(rect) }
    open fun setBoundsInScreen(rect: android.graphics.Rect) { boundsInScreen = android.graphics.Rect(rect) }
    open fun setBoundsInWindow(rect: android.graphics.Rect) { boundsInWindow = android.graphics.Rect(rect) }
    open fun setCanOpenPopup(z: Boolean) { canOpenPopupValue = z }
    open fun setCheckable(z: Boolean) { checkableValue = z }
    open fun setChecked(z: Boolean) { checkedBool = z; checkedValue = if (z) 1 else 0 }
    open fun setClassName(c: CharSequence?) { classNameValue = c }
    open fun setClickable(z: Boolean) { clickableValue = z }
    open fun setCollectionInfo(info: CollectionInfo?) { collectionInfoValue = info }
    open fun setCollectionItemInfo(info: CollectionItemInfo?) { collectionItemInfoValue = info }
    open fun setContainerTitle(c: CharSequence?) { containerTitleValue = c }
    open fun setContentDescription(c: CharSequence?) { contentDescriptionValue = c }
    open fun setContentInvalid(z: Boolean) { contentInvalidValue = z }
    open fun setContextClickable(z: Boolean) { contextClickableValue = z }
    open fun setDismissable(z: Boolean) { dismissableValue = z }
    open fun setDrawingOrder(i: Int) { drawingOrderValue = i }
    open fun setEditable(z: Boolean) { editableValue = z }
    open fun setEnabled(z: Boolean) { enabledValue = z }
    open fun setError(e: CharSequence?) { errorValue = e }
    open fun setFocusable(z: Boolean) { focusableValue = z }
    open fun setFocused(z: Boolean) { focusedValue = z }
    open fun setHeading(z: Boolean) { headingValue = z }
    open fun setHintText(t: CharSequence?) { hintTextValue = t }
    open fun setImportantForAccessibility(z: Boolean) { importantForAccessibilityValue = z }
    open fun setInputType(i: Int) { inputTypeValue = i }
    open fun setLabelFor(view: android.view.View) { labelFor = AccessibilityNodeInfo(view) }
    open fun setLabelFor(view: android.view.View, virtualDescendantId: Int) { labelFor = AccessibilityNodeInfo(view) }
    open fun setLabeledBy(view: android.view.View) { labeledBy = AccessibilityNodeInfo(view) }
    open fun setLabeledBy(view: android.view.View, virtualDescendantId: Int) { labeledBy = AccessibilityNodeInfo(view) }
    open fun setLiveRegion(i: Int) { liveRegionValue = i }
    open fun setLongClickable(z: Boolean) { longClickableValue = z }
    open fun setMaxTextLength(i: Int) { maxTextLengthValue = i }
    open fun setMinDurationBetweenContentChanges(d: Any?) { minDurationBetweenContentChangesValue = d }
    open fun setMovementGranularities(i: Int) { movementGranularitiesValue = i }
    open fun setMultiLine(z: Boolean) { multiLineValue = z }
    open fun setPackageName(c: CharSequence?) { packageNameValue = c }
    open fun setPaneTitle(c: CharSequence?) { paneTitleValue = c }
    open fun setParent(view: android.view.View) { parentView = view; parentNode = AccessibilityNodeInfo(view) }
    open fun setParent(view: android.view.View, virtualDescendantId: Int) { parentView = view; parentNode = AccessibilityNodeInfo(view) }
    open fun setPassword(z: Boolean) { passwordValue = z }
    open fun setQueryFromAppProcessEnabled(view: android.view.View, enabled: Boolean) { sourceView = view }
    open fun setRangeInfo(info: RangeInfo?) { rangeInfoValue = info }
    open fun setRequestInitialAccessibilityFocus(z: Boolean) { requestInitialAccessibilityFocusValue = z }
    open fun setScreenReaderFocusable(z: Boolean) { screenReaderFocusableValue = z }
    open fun setScrollable(z: Boolean) { scrollableValue = z }
    open fun setSelected(z: Boolean) { selectedValue = z }
    open fun setShowingHintText(z: Boolean) { showingHintTextValue = z }
    open fun setSource(view: android.view.View?) { sourceView = view; if (view != null) sourceNode = AccessibilityNodeInfo(view) }
    open fun setSource(view: android.view.View?, virtualDescendantId: Int) { sourceView = view; if (view != null) sourceNode = AccessibilityNodeInfo(view) }
    open fun setStateDescription(c: CharSequence?) { stateDescriptionValue = c }
    open fun setText(t: CharSequence?) { textValue = t }
    open fun setTextEntryKey(z: Boolean) { textEntryKeyValue = z }
    open fun setTextSelectable(z: Boolean) { textSelectableValue = z }
    open fun setTextSelection(start: Int, end: Int) { textSelectionStartValue = start; textSelectionEndValue = end }
    open fun setTooltipText(c: CharSequence?) { tooltipTextValue = c }
    open fun focusSearch(direction: Int): AccessibilityNodeInfo? {
        val src = sourceView ?: return null
        val root = src.getRootView()
        val ff = android.view.FocusFinder.getInstance()
        val next = ff.findNextFocus(root as? android.view.ViewGroup, src, direction) ?: return null
        val info = AccessibilityNodeInfo(next)
        return info
    }
    private var extraRendering: ExtraRenderingInfo? = null
    open fun getExtraRenderingInfo(): ExtraRenderingInfo? = extraRendering
    open fun setExtraRenderingInfo(i: ExtraRenderingInfo?) { extraRendering = i }
    open fun setTouchDelegateInfo(info: TouchDelegateInfo?) { touchDelegateInfoValue = info }
    open fun setTraversalAfter(view: android.view.View) { traversalAfter = AccessibilityNodeInfo(view) }
    open fun setTraversalAfter(view: android.view.View, virtualDescendantId: Int) { traversalAfter = AccessibilityNodeInfo(view) }
    open fun setTraversalBefore(view: android.view.View) { traversalBefore = AccessibilityNodeInfo(view) }
    open fun setTraversalBefore(view: android.view.View, virtualDescendantId: Int) { traversalBefore = AccessibilityNodeInfo(view) }
    open fun setUniqueId(id: String?) { uniqueIdValue = id ?: "" }
    open fun setViewIdResourceName(name: String?) { viewIdResourceNameValue = name ?: "" }
    open fun setVisibleToUser(z: Boolean) { visibleToUserValue = z }
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityNodeInfo = AccessibilityNodeInfo()
        @JvmStatic fun obtain(view: android.view.View): android.view.accessibility.AccessibilityNodeInfo = AccessibilityNodeInfo(view)
        @JvmStatic fun obtain(view: android.view.View, virtualDescendantId: Int): android.view.accessibility.AccessibilityNodeInfo = AccessibilityNodeInfo(view)
    }
    open class AccessibilityAction {
        private var idValue: Int = 0
        private var labelValue: CharSequence? = null
        constructor()
        constructor(id: Int, label: CharSequence?) { idValue = id; labelValue = label }
        open fun getId(): Int = idValue
        open fun getLabel(): CharSequence? = labelValue
        override fun equals(other: Any?): Boolean = other is AccessibilityAction && other.idValue == idValue
        override fun hashCode(): Int = idValue
        override fun toString(): String = "AccessibilityAction{id=" + idValue + "}"
        companion object {
        @JvmField var ACTION_CONTEXT_CLICK: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020036, null)
        @JvmField var ACTION_DRAG_CANCEL: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102003c, null)
        @JvmField var ACTION_DRAG_DROP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102003a, null)
        @JvmField var ACTION_DRAG_START: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102003b, null)
        @JvmField var ACTION_HIDE_TOOLTIP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102005a, null)
        @JvmField var ACTION_IME_ENTER: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102005b, null)
        @JvmField var ACTION_MOVE_WINDOW: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020042, null)
        @JvmField var ACTION_PAGE_DOWN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020046, null)
        @JvmField var ACTION_PAGE_LEFT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020047, null)
        @JvmField var ACTION_PAGE_RIGHT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020048, null)
        @JvmField var ACTION_PAGE_UP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020045, null)
        @JvmField var ACTION_PRESS_AND_HOLD: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102003e, null)
        @JvmField var ACTION_SCROLL_DOWN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020032, null)
        @JvmField var ACTION_SCROLL_IN_DIRECTION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020058, null)
        @JvmField var ACTION_SCROLL_LEFT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020033, null)
        @JvmField var ACTION_SCROLL_RIGHT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020034, null)
        @JvmField var ACTION_SCROLL_TO_POSITION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020037, null)
        @JvmField var ACTION_SCROLL_UP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020031, null)
        @JvmField var ACTION_SET_PROGRESS: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x102003f, null)
        @JvmField var ACTION_SET_EXTENDED_SELECTION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020059, null)
        @JvmField var ACTION_SHOW_ON_SCREEN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020030, null)
        @JvmField var ACTION_SHOW_TEXT_SUGGESTIONS: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020057, null)
        @JvmField var ACTION_SHOW_TOOLTIP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = AccessibilityAction(0x1020056, null)
        }
    }

    open class CollectionInfo {
        private var rowCountValue: Int = 0
        private var columnCountValue: Int = 0
        private var hierarchicalValue: Boolean = false
        private var selectionModeValue: Int = 0
        constructor() { }
        internal constructor(rowCount: Int, columnCount: Int, hierarchical: Boolean, selectionMode: Int) {
            rowCountValue = rowCount; columnCountValue = columnCount; hierarchicalValue = hierarchical; selectionModeValue = selectionMode
        }
        open fun getColumnCount(): Int = columnCountValue
        open fun getRowCount(): Int = rowCountValue
        open fun getSelectionMode(): Int = selectionModeValue
        open fun isHierarchical(): Boolean = hierarchicalValue
        companion object {
            const val SELECTION_MODE_NONE = 0
            const val SELECTION_MODE_SINGLE = 1
            const val SELECTION_MODE_MULTIPLE = 2
            @JvmStatic fun obtain(rowCount: Int, columnCount: Int, hierarchical: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionInfo = CollectionInfo(rowCount, columnCount, hierarchical, 0)
            @JvmStatic fun obtain(rowCount: Int, columnCount: Int, hierarchical: Boolean, selectionMode: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionInfo = CollectionInfo(rowCount, columnCount, hierarchical, selectionMode)
        }
    }

    open class CollectionItemInfo {
        private var columnIndexValue: Int = 0
        private var columnSpanValue: Int = 0
        private var columnTitleValue: String = ""
        private var rowIndexValue: Int = 0
        private var rowSpanValue: Int = 0
        private var rowTitleValue: String = ""
        private var headingValue: Boolean = false
        private var selectedValue: Boolean = false
        constructor()
        internal constructor(rowIndex: Int, rowSpan: Int, columnIndex: Int, columnSpan: Int, heading: Boolean, selected: Boolean) {
            rowIndexValue = rowIndex; rowSpanValue = rowSpan; columnIndexValue = columnIndex; columnSpanValue = columnSpan
            headingValue = heading; selectedValue = selected
        }
        open fun getColumnIndex(): Int = columnIndexValue
        open fun getColumnSpan(): Int = columnSpanValue
        open fun getColumnTitle(): String = columnTitleValue
        open fun getRowIndex(): Int = rowIndexValue
        open fun getRowSpan(): Int = rowSpanValue
        open fun getRowTitle(): String = rowTitleValue
        open fun isHeading(): Boolean = headingValue
        open fun isSelected(): Boolean = selectedValue
        companion object {
            @JvmStatic fun obtain(rowIndex: Int, rowSpan: Int, columnIndex: Int, columnSpan: Int, heading: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = CollectionItemInfo(rowIndex, rowSpan, columnIndex, columnSpan, heading, false)
            @JvmStatic fun obtain(rowIndex: Int, rowSpan: Int, columnIndex: Int, columnSpan: Int, heading: Boolean, selected: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = CollectionItemInfo(rowIndex, rowSpan, columnIndex, columnSpan, heading, selected)
        }

        open class Builder {
            private var rowIndex = 0; private var rowSpan = 0; private var columnIndex = 0; private var columnSpan = 0
            private var heading = false; private var selected = false
            private var rowTitle = ""; private var columnTitle = ""
            constructor()
            open fun build(): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo {
                val c = CollectionItemInfo(rowIndex, rowSpan, columnIndex, columnSpan, heading, selected)
                c.rowTitleValue = rowTitle; c.columnTitleValue = columnTitle
                return c
            }
            open fun setColumnIndex(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { columnIndex = i; return this }
            open fun setColumnSpan(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { columnSpan = i; return this }
            open fun setColumnTitle(s: String): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { columnTitle = s; return this }
            open fun setHeading(z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { heading = z; return this }
            open fun setRowIndex(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { rowIndex = i; return this }
            open fun setRowSpan(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { rowSpan = i; return this }
            open fun setRowTitle(s: String): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { rowTitle = s; return this }
            open fun setSelected(z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder { selected = z; return this }
        }
    }

    open class ExtraRenderingInfo {
        private var textSize: Float = 0f
        private var layoutBounds: android.graphics.Rect? = null
        private var textSizeUnit: Int = 0
        private var color: Int = 0
        constructor()
        open fun getTextSizeInPx(): Float = textSize
        open fun setTextSizeInPx(v: Float) { textSize = v }
        open fun getTextSizeUnit(): Int = textSizeUnit
        open fun setTextSizeUnit(u: Int) { textSizeUnit = u }
        open fun getLayoutBounds(): android.graphics.Rect? = layoutBounds
        open fun setLayoutBounds(r: android.graphics.Rect?) { layoutBounds = r }
        open fun getTextColor(): Int = color
        open fun setTextColor(c: Int) { color = c }
    }

    open class RangeInfo {
        private var typeValue: Int = 0
        private var minValue: Float = 0f
        private var maxValue: Float = 0f
        private var currentValue: Float = 0f
        constructor() { }
        constructor(type: Int, min: Float, max: Float, current: Float) { typeValue = type; minValue = min; maxValue = max; currentValue = current }
        open fun getCurrent(): Float = currentValue
        open fun getMax(): Float = maxValue
        open fun getMin(): Float = minValue
        open fun getType(): Int = typeValue
        companion object {
            const val TYPE_INT = 0
            const val TYPE_FLOAT = 1
            @JvmStatic fun obtain(type: Int, min: Float, max: Float, current: Float): android.view.accessibility.AccessibilityNodeInfo.RangeInfo = RangeInfo(type, min, max, current)
        }
    }

    open class TouchDelegateInfo {
        private val regions: ArrayList<android.graphics.Region> = ArrayList()
        private val targets: ArrayList<AccessibilityNodeInfo> = ArrayList()
        constructor()
        constructor(regionToDelegate: MutableMap<android.graphics.Region, AccessibilityNodeInfo>?) {
            if (regionToDelegate != null) for ((r, d) in regionToDelegate) { regions.add(r); targets.add(d) }
        }
        open fun getRegionAt(i: Int): android.graphics.Region = if (i in regions.indices) regions[i] else android.graphics.Region()
        open fun getRegionCount(): Int = regions.size
        open fun getTargetForRegion(region: android.graphics.Region): AccessibilityNodeInfo? {
            for (i in regions.indices) if (regions[i] == region) return targets[i]
            return null
        }
    }
}

open class AccessibilityNodeProvider {
    constructor()
}

open class AccessibilityRecord {
    private var addedCount: Int = 0
    private var beforeText: CharSequence? = null
    private var classNameValue: CharSequence? = null
    private var contentDescriptionValue: CharSequence? = null
    private var currentItemIndex: Int = 0
    private var fromIndex: Int = 0
    private var itemCount: Int = 0
    private var maxScrollX: Int = 0
    private var maxScrollY: Int = 0
    private var parcelableData: android.os.Parcelable? = null
    private var removedCount: Int = 0
    private var scrollX: Int = 0
    private var scrollY: Int = 0
    private var source: android.view.View? = null
    private var sourceNode: android.view.accessibility.AccessibilityNodeInfo? = null
    private val texts = ArrayList<CharSequence>()
    private var toIndex: Int = 0
    private var windowId: Int = -1
    private var checkedValue: Boolean = false
    private var enabledValue: Boolean = true
    private var fullScreenValue: Boolean = false
    private var passwordValue: Boolean = false
    private var scrollableValue: Boolean = false
    private var contentChangeTypesValue: Int = 0
    constructor()
    open fun getAddedCount(): Int = addedCount
    open fun getBeforeText(): CharSequence? = beforeText
    open fun getClassName(): CharSequence? = classNameValue
    open fun getContentDescription(): CharSequence? = contentDescriptionValue
    open fun getContentChangeTypes(): Int = contentChangeTypesValue
    open fun getCurrentItemIndex(): Int = currentItemIndex
    open fun getFromIndex(): Int = fromIndex
    open fun getItemCount(): Int = itemCount
    open fun getMaxScrollX(): Int = maxScrollX
    open fun getMaxScrollY(): Int = maxScrollY
    open fun getParcelableData(): android.os.Parcelable? = parcelableData
    open fun getRemovedCount(): Int = removedCount
    open fun getScrollX(): Int = scrollX
    open fun getScrollY(): Int = scrollY
    open fun getSource(): android.view.accessibility.AccessibilityNodeInfo? = sourceNode
    open fun getText(): MutableList<CharSequence> = texts
    open fun getToIndex(): Int = toIndex
    open fun getWindowId(): Int = windowId
    open fun isChecked(): Boolean = checkedValue
    open fun isEnabled(): Boolean = enabledValue
    open fun isFullScreen(): Boolean = fullScreenValue
    open fun isPassword(): Boolean = passwordValue
    open fun isScrollable(): Boolean = scrollableValue
    open fun recycle() { texts.clear(); beforeText = null; contentDescriptionValue = null; source = null; sourceNode = null }
    open fun setAddedCount(i: Int) { addedCount = i }
    open fun setBeforeText(t: CharSequence?) { beforeText = t }
    open fun setChecked(z: Boolean) { checkedValue = z }
    open fun setClassName(c: CharSequence?) { classNameValue = c }
    open fun setContentDescription(c: CharSequence?) { contentDescriptionValue = c }
    open fun setContentChangeTypes(types: Int) { contentChangeTypesValue = types }
    open fun setCurrentItemIndex(i: Int) { currentItemIndex = i }
    open fun setEnabled(z: Boolean) { enabledValue = z }
    open fun setFromIndex(i: Int) { fromIndex = i }
    open fun setFullScreen(z: Boolean) { fullScreenValue = z }
    open fun setItemCount(i: Int) { itemCount = i }
    open fun setMaxScrollX(i: Int) { maxScrollX = i }
    open fun setMaxScrollY(i: Int) { maxScrollY = i }
    open fun setParcelableData(d: android.os.Parcelable?) { parcelableData = d }
    open fun setPassword(z: Boolean) { passwordValue = z }
    open fun setRemovedCount(i: Int) { removedCount = i }
    open fun setScrollX(i: Int) { scrollX = i }
    open fun setScrollY(i: Int) { scrollY = i }
    open fun setScrollable(z: Boolean) { scrollableValue = z }
    open fun setSource(v: android.view.View?) { source = v }
    open fun setSource(v: android.view.View?, virtualDescendantId: Int) { source = v }
    open fun setToIndex(i: Int) { toIndex = i }
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityRecord = AccessibilityRecord()
        @JvmStatic fun obtain(other: android.view.accessibility.AccessibilityRecord?): android.view.accessibility.AccessibilityRecord {
            val r = AccessibilityRecord()
            if (other != null) {
                r.addedCount = other.addedCount; r.beforeText = other.beforeText; r.classNameValue = other.classNameValue
                r.contentDescriptionValue = other.contentDescriptionValue; r.currentItemIndex = other.currentItemIndex
                r.fromIndex = other.fromIndex; r.itemCount = other.itemCount; r.maxScrollX = other.maxScrollX
                r.maxScrollY = other.maxScrollY; r.removedCount = other.removedCount; r.scrollX = other.scrollX
                r.scrollY = other.scrollY; r.toIndex = other.toIndex; r.checkedValue = other.checkedValue
                r.enabledValue = other.enabledValue; r.fullScreenValue = other.fullScreenValue; r.passwordValue = other.passwordValue
                r.scrollableValue = other.scrollableValue; r.texts.addAll(other.texts)
            }
            return r
        }
    }
}

open class AccessibilityWindowInfo {
    private var bounds = android.graphics.Rect()
    private var children = java.util.ArrayList<AccessibilityWindowInfo>()
    private var displayIdValue: Int = 0
    private var idValue: Int = 0
    private var layerValue: Int = 0
    private var titleValue: CharSequence? = null
    private var transitionTimeMillisValue: Long = 0L
    private var typeValue: Int = 0
    private var accessibilityFocusedValue: Boolean = false
    private var activeValue: Boolean = false
    private var focusedValue: Boolean = false
    private var pictureInPictureValue: Boolean = false
    private var anchorNode: android.view.accessibility.AccessibilityNodeInfo? = null
    private var rootNode: android.view.accessibility.AccessibilityNodeInfo? = null
    private var parentWindow: AccessibilityWindowInfo? = null
    constructor()
    open fun getAnchor(): android.view.accessibility.AccessibilityNodeInfo? = anchorNode
    open fun getBoundsInScreen(outBounds: android.graphics.Rect) { outBounds.set(bounds) }
    open fun getChild(index: Int): AccessibilityWindowInfo? = if (index in 0 until children.size) children[index] else null
    open fun getChildCount(): Int = children.size
    open fun getDisplayId(): Int = displayIdValue
    open fun getId(): Int = idValue
    open fun getLayer(): Int = layerValue
    open fun getLocales(): android.os.LocaleList = android.os.LocaleList.getDefault()
    open fun getParent(): AccessibilityWindowInfo? = parentWindow
    open fun getRegionInScreen(outRegion: android.graphics.Region) { outRegion.set(bounds) }
    open fun getRoot(): android.view.accessibility.AccessibilityNodeInfo? = rootNode
    open fun getRoot(virtualDescendantId: Int): android.view.accessibility.AccessibilityNodeInfo? = rootNode
    open fun getTitle(): CharSequence? = titleValue
    open fun getTransitionTimeMillis(): Long = transitionTimeMillisValue
    open fun getType(): Int = typeValue
    open fun isAccessibilityFocused(): Boolean = accessibilityFocusedValue
    open fun isActive(): Boolean = activeValue
    open fun isFocused(): Boolean = focusedValue
    open fun isInPictureInPictureMode(): Boolean = pictureInPictureValue
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityWindowInfo = AccessibilityWindowInfo()
        @JvmStatic fun obtain(other: android.view.accessibility.AccessibilityWindowInfo?): android.view.accessibility.AccessibilityWindowInfo = AccessibilityWindowInfo()
    }
}

open class CaptioningManager {
    private var enabledValue: Boolean = false
    private var fontScaleValue: Float = 1f
    private var localeValue: java.util.Locale = java.util.Locale.getDefault()
    private var userStyleValue: Any? = null
    constructor()
    open fun isEnabled(): Boolean = enabledValue
    open fun getCaptioningEnabled(): Boolean = enabledValue
    open fun setEnabled(b: Boolean) { enabledValue = b }
    open fun getFontScale(): Float = fontScaleValue
    open fun setFontScale(f: Float) { fontScaleValue = f }
    open fun getLocale(): java.util.Locale = localeValue
    open fun setLocale(l: java.util.Locale) { localeValue = l }
    private val listeners: ArrayList<Any?> = ArrayList()
    open fun getUserStyle(): Any? = userStyleValue
    open fun addCaptioningChangeListener(l: Any?) { if (l != null && !listeners.contains(l)) listeners.add(l) }
    open fun removeCaptioningChangeListener(l: Any?) { listeners.remove(l) }
    fun getCaptioningChangeListenerCount(): Int = listeners.size
}

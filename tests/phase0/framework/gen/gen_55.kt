package android.view.accessibility

import andru.stub.Stub

open class AccessibilityEvent {
    constructor()
    open fun appendRecord(landroidviewaccessibilityaccessibilityrecord: android.view.accessibility.AccessibilityRecord): Unit { }
    open fun getAction(): Int = 0
    open fun getContentChangeTypes(): Int = 0
    private var textChangeTypes: Int = 0
    open fun getTextChangeTypes(): Int = textChangeTypes
    open fun setTextChangeTypes(types: Int) { textChangeTypes = types }
    open fun getEventType(): Int = 0
    open fun getMovementGranularity(): Int = 0
    open fun getRecord(i: Int): android.view.accessibility.AccessibilityRecord = Stub.make("Landroid/view/accessibility/AccessibilityRecord;", 2) as android.view.accessibility.AccessibilityRecord
    open fun getRecordCount(): Int = 0
    open fun getText(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun isAccessibilityDataSensitive(): Boolean = false
    open fun setAccessibilityDataSensitive(z: Boolean): Unit { }
    open fun setAction(i: Int): Unit { }
    open fun setAddedCount(i: Int): Unit { }
    open fun setBeforeText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setClassName(ljavalangcharsequence: CharSequence): Unit { }
    open fun setContentChangeTypes(i: Int): Unit { }
    open fun setContentDescription(ljavalangcharsequence: CharSequence): Unit { }
    open fun setEnabled(z: Boolean): Unit { }
    open fun setEventType(i: Int): Unit { }
    open fun setFromIndex(i: Int): Unit { }
    open fun setItemCount(i: Int): Unit { }
    open fun setMaxScrollX(i: Int): Unit { }
    open fun setMaxScrollY(i: Int): Unit { }
    open fun setMovementGranularity(i: Int): Unit { }
    open fun setPackageName(ljavalangcharsequence: CharSequence): Unit { }
    open fun setPassword(z: Boolean): Unit { }
    open fun setRemovedCount(i: Int): Unit { }
    open fun setScrollX(i: Int): Unit { }
    open fun setScrollY(i: Int): Unit { }
    open fun setScrollable(z: Boolean): Unit { }
    open fun setSource(landroidviewview: android.view.View): Unit { }
    open fun setSource(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setToIndex(i: Int): Unit { }
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityEvent = Stub.make("Landroid/view/accessibility/AccessibilityEvent;", 3) as android.view.accessibility.AccessibilityEvent
        @JvmStatic fun obtain(i: Int): android.view.accessibility.AccessibilityEvent = Stub.make("Landroid/view/accessibility/AccessibilityEvent;", 3) as android.view.accessibility.AccessibilityEvent
    }
}

open class AccessibilityManager {
    constructor()
    open fun addAccessibilityStateChangeListener(landroidviewaccessibilityaccessibilitymanageraccessibilitystatechangelistener: android.view.accessibility.AccessibilityManager.AccessibilityStateChangeListener): Boolean = false
    open fun addTouchExplorationStateChangeListener(landroidviewaccessibilityaccessibilitymanagertouchexplorationstatechangelistener: android.view.accessibility.AccessibilityManager.TouchExplorationStateChangeListener): Boolean = false
    open fun getEnabledAccessibilityServiceList(i: Int): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getInstalledAccessibilityServiceList(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getRecommendedTimeoutMillis(i: Int, i2: Int): Int = 0
    private var enabledValue: Boolean = false
    open fun isEnabled(): Boolean = enabledValue
    open fun setEnabled(enabled: Boolean) { enabledValue = enabled }
    open fun isRequestFromAccessibilityTool(): Boolean = false
    open fun isTouchExplorationEnabled(): Boolean = false
    open fun removeAccessibilityStateChangeListener(landroidviewaccessibilityaccessibilitymanageraccessibilitystatechangelistener: android.view.accessibility.AccessibilityManager.AccessibilityStateChangeListener): Boolean = false
    open fun removeTouchExplorationStateChangeListener(landroidviewaccessibilityaccessibilitymanagertouchexplorationstatechangelistener: android.view.accessibility.AccessibilityManager.TouchExplorationStateChangeListener): Boolean = false
    open fun sendAccessibilityEvent(landroidviewaccessibilityaccessibilityevent: android.view.accessibility.AccessibilityEvent): Unit { }

    open class AccessibilityStateChangeListener {
        constructor()
    }

    open class TouchExplorationStateChangeListener {
        constructor()
    }
}

open class AccessibilityNodeInfo {
    constructor()
    open fun addAction(i: Int): Unit { }
    open fun addChild(landroidviewview: android.view.View): Unit { }
    open fun addChild(landroidviewview: android.view.View, i: Int): Unit { }
    open fun canOpenPopup(): Boolean = false
    open fun findAccessibilityNodeInfosByText(ljavalangstring: String): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun findAccessibilityNodeInfosByViewId(ljavalangstring: String): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun findFocus(i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun focusSearch(i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getActionList(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getActions(): Int = 0
    open fun getAvailableExtraData(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getBoundsInParent(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun getBoundsInScreen(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun getBoundsInWindow(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun getChild(i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getChild(i: Int, i2: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getChildCount(): Int = 0
    open fun getChecked(): Int = 0
    open fun getExpandedState(): Int = 0
    open fun getSupplementalDescription(): CharSequence? = null
    open fun isFieldRequired(): Boolean = false
    open fun getClassName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getCollectionInfo(): android.view.accessibility.AccessibilityNodeInfo.CollectionInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionInfo
    open fun getCollectionItemInfo(): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo
    open fun getContainerTitle(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getContentDescription(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getDrawingOrder(): Int = 0
    open fun getError(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getExtraRenderingInfo(): android.view.accessibility.AccessibilityNodeInfo.ExtraRenderingInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$ExtraRenderingInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.ExtraRenderingInfo
    open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun getHintText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getInputType(): Int = 0
    open fun getLabelFor(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getLabeledBy(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getLiveRegion(): Int = 0
    open fun getMaxTextLength(): Int = 0
    open fun getMinDurationBetweenContentChanges(): Any? = null
    open fun getMovementGranularities(): Int = 0
    open fun getPackageName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getPaneTitle(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getParent(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getParent(i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getRangeInfo(): android.view.accessibility.AccessibilityNodeInfo.RangeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$RangeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.RangeInfo
    open fun getStateDescription(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTextSelectionEnd(): Int = 0
    open fun getTextSelectionStart(): Int = 0
    open fun getTooltipText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTouchDelegateInfo(): android.view.accessibility.AccessibilityNodeInfo.TouchDelegateInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$TouchDelegateInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.TouchDelegateInfo
    open fun getTraversalAfter(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getTraversalBefore(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getUniqueId(): String = ""
    open fun getViewIdResourceName(): String = ""
    open fun getWindow(): android.view.accessibility.AccessibilityWindowInfo = Stub.make("Landroid/view/accessibility/AccessibilityWindowInfo;", 2) as android.view.accessibility.AccessibilityWindowInfo
    open fun getWindowId(): Int = 0
    open fun hasRequestInitialAccessibilityFocus(): Boolean = false
    open fun isAccessibilityDataSensitive(): Boolean = false
    open fun isAccessibilityFocused(): Boolean = false
    open fun isCheckable(): Boolean = false
    open fun isChecked(): Boolean = false
    open fun isClickable(): Boolean = false
    open fun isContentInvalid(): Boolean = false
    open fun isContextClickable(): Boolean = false
    open fun isDismissable(): Boolean = false
    open fun isEditable(): Boolean = false
    open fun isEnabled(): Boolean = false
    open fun isFocusable(): Boolean = false
    open fun isFocused(): Boolean = false
    open fun isHeading(): Boolean = false
    open fun isImportantForAccessibility(): Boolean = false
    open fun isLongClickable(): Boolean = false
    open fun isMultiLine(): Boolean = false
    open fun isPassword(): Boolean = false
    open fun isScreenReaderFocusable(): Boolean = false
    open fun isScrollable(): Boolean = false
    open fun isSelected(): Boolean = false
    open fun isShowingHintText(): Boolean = false
    open fun isTextEntryKey(): Boolean = false
    open fun isTextSelectable(): Boolean = false
    open fun isVisibleToUser(): Boolean = false
    open fun performAction(i: Int): Boolean = false
    open fun performAction(i: Int, landroidosbundle: android.os.Bundle): Boolean = false
    open fun refresh(): Boolean = false
    open fun removeAction(landroidviewaccessibilityaccessibilitynodeinfoaccessibilityaction: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction): Boolean = false
    open fun removeChild(landroidviewview: android.view.View): Boolean = false
    open fun removeChild(landroidviewview: android.view.View, i: Int): Boolean = false
    open fun setAccessibilityDataSensitive(z: Boolean): Unit { }
    open fun setAccessibilityFocused(z: Boolean): Unit { }
    open fun setAvailableExtraData(ljavautillist: MutableList<Any?>): Unit { }
    open fun setBoundsInParent(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun setBoundsInScreen(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun setBoundsInWindow(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun setCanOpenPopup(z: Boolean): Unit { }
    open fun setCheckable(z: Boolean): Unit { }
    open fun setChecked(z: Boolean): Unit { }
    open fun setClassName(ljavalangcharsequence: CharSequence): Unit { }
    open fun setClickable(z: Boolean): Unit { }
    open fun setCollectionInfo(landroidviewaccessibilityaccessibilitynodeinfocollectioninfo: android.view.accessibility.AccessibilityNodeInfo.CollectionInfo): Unit { }
    open fun setCollectionItemInfo(landroidviewaccessibilityaccessibilitynodeinfocollectioniteminfo: android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo): Unit { }
    open fun setContainerTitle(ljavalangcharsequence: CharSequence): Unit { }
    open fun setContentDescription(ljavalangcharsequence: CharSequence): Unit { }
    open fun setContentInvalid(z: Boolean): Unit { }
    open fun setContextClickable(z: Boolean): Unit { }
    open fun setDismissable(z: Boolean): Unit { }
    open fun setDrawingOrder(i: Int): Unit { }
    open fun setEditable(z: Boolean): Unit { }
    open fun setEnabled(z: Boolean): Unit { }
    open fun setError(ljavalangcharsequence: CharSequence): Unit { }
    open fun setFocusable(z: Boolean): Unit { }
    open fun setFocused(z: Boolean): Unit { }
    open fun setHeading(z: Boolean): Unit { }
    open fun setHintText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setImportantForAccessibility(z: Boolean): Unit { }
    open fun setInputType(i: Int): Unit { }
    open fun setLabelFor(landroidviewview: android.view.View): Unit { }
    open fun setLabelFor(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setLabeledBy(landroidviewview: android.view.View): Unit { }
    open fun setLabeledBy(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setLiveRegion(i: Int): Unit { }
    open fun setLongClickable(z: Boolean): Unit { }
    open fun setMaxTextLength(i: Int): Unit { }
    open fun setMinDurationBetweenContentChanges(ljavatimeduration: Any?): Unit { }
    open fun setMovementGranularities(i: Int): Unit { }
    open fun setMultiLine(z: Boolean): Unit { }
    open fun setPackageName(ljavalangcharsequence: CharSequence): Unit { }
    open fun setPaneTitle(ljavalangcharsequence: CharSequence): Unit { }
    open fun setParent(landroidviewview: android.view.View): Unit { }
    open fun setParent(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setPassword(z: Boolean): Unit { }
    open fun setQueryFromAppProcessEnabled(landroidviewview: android.view.View, z: Boolean): Unit { }
    open fun setRangeInfo(landroidviewaccessibilityaccessibilitynodeinforangeinfo: android.view.accessibility.AccessibilityNodeInfo.RangeInfo): Unit { }
    open fun setRequestInitialAccessibilityFocus(z: Boolean): Unit { }
    open fun setScreenReaderFocusable(z: Boolean): Unit { }
    open fun setScrollable(z: Boolean): Unit { }
    open fun setSelected(z: Boolean): Unit { }
    open fun setShowingHintText(z: Boolean): Unit { }
    open fun setSource(landroidviewview: android.view.View): Unit { }
    open fun setSource(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setStateDescription(ljavalangcharsequence: CharSequence): Unit { }
    open fun setText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setTextEntryKey(z: Boolean): Unit { }
    open fun setTextSelectable(z: Boolean): Unit { }
    open fun setTextSelection(i: Int, i2: Int): Unit { }
    open fun setTooltipText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setTouchDelegateInfo(landroidviewaccessibilityaccessibilitynodeinfotouchdelegateinfo: android.view.accessibility.AccessibilityNodeInfo.TouchDelegateInfo): Unit { }
    open fun setTraversalAfter(landroidviewview: android.view.View): Unit { }
    open fun setTraversalAfter(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setTraversalBefore(landroidviewview: android.view.View): Unit { }
    open fun setTraversalBefore(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setUniqueId(ljavalangstring: String): Unit { }
    open fun setViewIdResourceName(ljavalangstring: String): Unit { }
    open fun setVisibleToUser(z: Boolean): Unit { }
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo
        @JvmStatic fun obtain(landroidviewview: android.view.View): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo
        @JvmStatic fun obtain(landroidviewview: android.view.View, i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo
    }

    open class AccessibilityAction {
        constructor(i: Int, ljavalangcharsequence: CharSequence)
        @JvmField var ACTION_CONTEXT_CLICK: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_DRAG_CANCEL: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_DRAG_DROP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_DRAG_START: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_HIDE_TOOLTIP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_IME_ENTER: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_MOVE_WINDOW: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_PAGE_DOWN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_PAGE_LEFT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_PAGE_RIGHT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_PAGE_UP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_PRESS_AND_HOLD: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_DOWN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_IN_DIRECTION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_LEFT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_RIGHT: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_TO_POSITION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SCROLL_UP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SET_PROGRESS: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SET_EXTENDED_SELECTION: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SHOW_ON_SCREEN: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SHOW_TEXT_SUGGESTIONS: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        @JvmField var ACTION_SHOW_TOOLTIP: android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$AccessibilityAction;", 1) as android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
        open fun getId(): Int = 0
        open fun getLabel(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    }

    open class CollectionInfo {
        constructor()
        open fun getColumnCount(): Int = 0
        open fun getRowCount(): Int = 0
        open fun getSelectionMode(): Int = 0
        open fun isHierarchical(): Boolean = false
        companion object {
            @JvmStatic fun obtain(i: Int, i2: Int, z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo.CollectionInfo
            @JvmStatic fun obtain(i: Int, i2: Int, z: Boolean, i3: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo.CollectionInfo
        }
    }

    open class CollectionItemInfo {
        constructor()
        open fun getColumnIndex(): Int = 0
        open fun getColumnSpan(): Int = 0
        open fun getColumnTitle(): String = ""
        open fun getRowIndex(): Int = 0
        open fun getRowSpan(): Int = 0
        open fun getRowTitle(): String = ""
        open fun isHeading(): Boolean = false
        open fun isSelected(): Boolean = false
        companion object {
            @JvmStatic fun obtain(i: Int, i2: Int, i3: Int, i4: Int, z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo
            @JvmStatic fun obtain(i: Int, i2: Int, i3: Int, i4: Int, z: Boolean, z2: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo
        }

        open class Builder {
            constructor()
            open fun build(): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo
            open fun setColumnIndex(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setColumnSpan(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setColumnTitle(ljavalangstring: String): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setHeading(z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setRowIndex(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setRowSpan(i: Int): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setRowTitle(ljavalangstring: String): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
            open fun setSelected(z: Boolean): android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$CollectionItemInfo\$Builder;", 2) as android.view.accessibility.AccessibilityNodeInfo.CollectionItemInfo.Builder
        }
    }

    open class ExtraRenderingInfo {
        constructor()
    }

    open class RangeInfo {
        constructor(i: Int, f: Float, f2: Float, f3: Float)
        open fun getCurrent(): Float = 0f
        open fun getMax(): Float = 0f
        open fun getMin(): Float = 0f
        open fun getType(): Int = 0
        companion object {
            @JvmStatic fun obtain(i: Int, f: Float, f2: Float, f3: Float): android.view.accessibility.AccessibilityNodeInfo.RangeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo\$RangeInfo;", 3) as android.view.accessibility.AccessibilityNodeInfo.RangeInfo
        }
    }

    open class TouchDelegateInfo {
        constructor(ljavautilmap: MutableMap<Any?, Any?>)
        open fun getRegionAt(i: Int): android.graphics.Region = Stub.make("Landroid/graphics/Region;", 2) as android.graphics.Region
        open fun getRegionCount(): Int = 0
        open fun getTargetForRegion(landroidgraphicsregion: android.graphics.Region): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    }
}

open class AccessibilityNodeProvider {
    constructor()
}

open class AccessibilityRecord {
    constructor()
    open fun getAddedCount(): Int = 0
    open fun getBeforeText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getClassName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getContentDescription(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getCurrentItemIndex(): Int = 0
    open fun getFromIndex(): Int = 0
    open fun getItemCount(): Int = 0
    open fun getMaxScrollX(): Int = 0
    open fun getMaxScrollY(): Int = 0
    open fun getParcelableData(): android.os.Parcelable = Stub.make("Landroid/os/Parcelable;", 2) as android.os.Parcelable
    open fun getRemovedCount(): Int = 0
    open fun getScrollX(): Int = 0
    open fun getScrollY(): Int = 0
    open fun getSource(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getText(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getToIndex(): Int = 0
    open fun getWindowId(): Int = 0
    open fun isChecked(): Boolean = false
    open fun isEnabled(): Boolean = false
    open fun isFullScreen(): Boolean = false
    open fun isPassword(): Boolean = false
    open fun isScrollable(): Boolean = false
    open fun recycle(): Unit { }
    open fun setAddedCount(i: Int): Unit { }
    open fun setBeforeText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setChecked(z: Boolean): Unit { }
    open fun setClassName(ljavalangcharsequence: CharSequence): Unit { }
    open fun setContentDescription(ljavalangcharsequence: CharSequence): Unit { }
    open fun setCurrentItemIndex(i: Int): Unit { }
    open fun setEnabled(z: Boolean): Unit { }
    open fun setFromIndex(i: Int): Unit { }
    open fun setFullScreen(z: Boolean): Unit { }
    open fun setItemCount(i: Int): Unit { }
    open fun setMaxScrollX(i: Int): Unit { }
    open fun setMaxScrollY(i: Int): Unit { }
    open fun setParcelableData(landroidosparcelable: android.os.Parcelable): Unit { }
    open fun setPassword(z: Boolean): Unit { }
    open fun setRemovedCount(i: Int): Unit { }
    open fun setScrollX(i: Int): Unit { }
    open fun setScrollY(i: Int): Unit { }
    open fun setScrollable(z: Boolean): Unit { }
    open fun setSource(landroidviewview: android.view.View): Unit { }
    open fun setSource(landroidviewview: android.view.View, i: Int): Unit { }
    open fun setToIndex(i: Int): Unit { }
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityRecord = Stub.make("Landroid/view/accessibility/AccessibilityRecord;", 3) as android.view.accessibility.AccessibilityRecord
        @JvmStatic fun obtain(landroidviewaccessibilityaccessibilityrecord: android.view.accessibility.AccessibilityRecord): android.view.accessibility.AccessibilityRecord = Stub.make("Landroid/view/accessibility/AccessibilityRecord;", 3) as android.view.accessibility.AccessibilityRecord
    }
}

open class AccessibilityWindowInfo {
    constructor()
    open fun getAnchor(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getBoundsInScreen(landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun getChild(i: Int): android.view.accessibility.AccessibilityWindowInfo = Stub.make("Landroid/view/accessibility/AccessibilityWindowInfo;", 2) as android.view.accessibility.AccessibilityWindowInfo
    open fun getChildCount(): Int = 0
    open fun getDisplayId(): Int = 0
    open fun getId(): Int = 0
    open fun getLayer(): Int = 0
    open fun getLocales(): android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 2) as android.os.LocaleList
    open fun getParent(): android.view.accessibility.AccessibilityWindowInfo = Stub.make("Landroid/view/accessibility/AccessibilityWindowInfo;", 2) as android.view.accessibility.AccessibilityWindowInfo
    open fun getRegionInScreen(landroidgraphicsregion: android.graphics.Region): Unit { }
    open fun getRoot(): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getRoot(i: Int): android.view.accessibility.AccessibilityNodeInfo = Stub.make("Landroid/view/accessibility/AccessibilityNodeInfo;", 2) as android.view.accessibility.AccessibilityNodeInfo
    open fun getTitle(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTransitionTimeMillis(): Long = 0L
    open fun getType(): Int = 0
    open fun isAccessibilityFocused(): Boolean = false
    open fun isActive(): Boolean = false
    open fun isFocused(): Boolean = false
    open fun isInPictureInPictureMode(): Boolean = false
    companion object {
        @JvmStatic fun obtain(): android.view.accessibility.AccessibilityWindowInfo = Stub.make("Landroid/view/accessibility/AccessibilityWindowInfo;", 3) as android.view.accessibility.AccessibilityWindowInfo
        @JvmStatic fun obtain(landroidviewaccessibilityaccessibilitywindowinfo: android.view.accessibility.AccessibilityWindowInfo): android.view.accessibility.AccessibilityWindowInfo = Stub.make("Landroid/view/accessibility/AccessibilityWindowInfo;", 3) as android.view.accessibility.AccessibilityWindowInfo
    }
}

open class CaptioningManager {
    constructor()
    open fun isEnabled(): Boolean = false
    open fun getCaptioningEnabled(): Boolean = false
    open fun getFontScale(): Float = 1f
    open fun getLocale(): java.util.Locale = java.util.Locale.getDefault()
}

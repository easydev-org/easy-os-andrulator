package android.accessibilityservice

import andru.stub.Stub

open class AccessibilityServiceInfo {
    private var capabilitiesValue: Int = 0
    private var descriptionValue: String = ""
    private var eventTypesValue: Int = 0
    private var feedbackTypeValue: Int = 0
    private var flagsValue: Int = 0
    private var notificationTimeoutValue: Long = 0L
    private var packageNamesValue: Array<String>? = null
    constructor()
    open fun getCapabilities(): Int = capabilitiesValue
    fun setCapabilities(c: Int) { capabilitiesValue = c }
    open fun loadDescription(pm: android.content.pm.PackageManager): String = if (descriptionValue.isEmpty()) "accessibility service" else descriptionValue
    fun setDescription(d: String) { descriptionValue = d }
    fun getEventTypes(): Int = eventTypesValue
    fun setEventTypes(t: Int) { eventTypesValue = t }
    fun getFeedbackType(): Int = feedbackTypeValue
    fun setFeedbackType(t: Int) { feedbackTypeValue = t }
    fun getFlags(): Int = flagsValue
    fun setFlags(f: Int) { flagsValue = f }
    fun getNotificationTimeout(): Long = notificationTimeoutValue
    fun setNotificationTimeout(t: Long) { notificationTimeoutValue = t }
    fun getPackageNames(): Array<String>? = packageNamesValue
    fun setPackageNames(names: Array<String>?) { packageNamesValue = names }
}

package android.app

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

/**
 * Real android.app.DialogFragment: hosts a Dialog and integrates with
 * FragmentManager transactions (show/dismiss, onCreateDialog, lifecycle).
 */
open class DialogFragment : Fragment {
    internal var dialogValue: Dialog? = null
    internal var showingValue: Boolean = false
    internal var canceledValue: Boolean = true
    internal var styleValue: Int = 0
    internal var themeValue: Int = 0
    constructor() : super()

    open fun onCreateDialog(savedInstanceState: Bundle?): Dialog {
        val act = getActivity()
        return if (act != null) Dialog(act) else Dialog()
    }
    open fun onGetLayoutInflater(savedInstanceState: Bundle?): LayoutInflater {
        return getActivity()?.getLayoutInflater() ?: LayoutInflater(null)
    }
    open fun getDialog(): Dialog? = dialogValue
    open fun setCancelable(cancelable: Boolean) { canceledValue = cancelable; dialogValue?.setCancelable(cancelable) }
    open fun isCancelable(): Boolean = canceledValue
    open fun setCanceledOnTouchOutside(cancel: Boolean) { dialogValue?.setCanceledOnTouchOutside(cancel) }
    open fun setStyle(style: Int, theme: Int) { styleValue = style; themeValue = theme }
    private var showsDialogValue: Boolean = true
    open fun setShowsDialog(showsDialog: Boolean) { showsDialogValue = showsDialog }
    open fun showsDialog(): Boolean = showsDialogValue
    private var cancelCount: Int = 0
    open fun onCancel(dialog: android.content.DialogInterface?) { cancelCount++ }
    fun getCancelCount(): Int = cancelCount
    open fun getTheme(): Int = themeValue

    open fun show(manager: FragmentManager?, tag: String?) {
        if (manager == null) return
        val tx = manager.beginTransaction()
        tx.add(this, tag)
        tx.commit()
        showingValue = true
        if (dialogValue == null) {
            val d = onCreateDialog(null)
            dialogValue = d
            d.setOnDismissListener(this)
            val v = onCreateView(onGetLayoutInflater(null), null, null)
            if (v != null) {
                viewValue = v
                d.setContentView(v)
            }
            d.setOnCancelListener(this)
            try { d.show() } catch (e: Throwable) { }
        }
    }
    open fun show(manager: FragmentManager?, tag: String?, theme: Int) { themeValue = theme; show(manager, tag) }
    open fun dismiss() {
        showingValue = false
        val d = dialogValue
        if (d != null) { try { d.dismiss() } catch (e: Throwable) { } }
        dialogValue = null
        try { getFragmentManager()?.beginTransaction()?.remove(this)?.commit() } catch (e: Throwable) { }
    }
    open fun dismissAllowingStateLoss() = dismiss()
    open fun onDismiss(dialog: android.content.DialogInterface?) {
        showingValue = false
        dialogValue = null
        try { getFragmentManager()?.beginTransaction()?.remove(this)?.commit() } catch (e: Throwable) { }
    }
    override fun onDestroyView() {
        super.onDestroyView()
        if (dialogValue != null) { dialogValue?.dismiss(); dialogValue = null }
    }
}

/** Real android.app.ListFragment: a fragment whose root is a ListView. */
open class ListFragment : Fragment {
    private var listView: android.widget.ListView? = null
    private var adapterValue: android.widget.ListAdapter? = null
    constructor() : super()
    open fun setListAdapter(adapter: android.widget.ListAdapter?) { adapterValue = adapter; listView?.setAdapter(adapter) }
    open fun getListAdapter(): android.widget.ListAdapter? = adapterValue
    open fun getListView(): android.widget.ListView? = listView
    private var emptyTextValue: CharSequence? = null
    private var listShownValue: Boolean = true
    private var listShownAnimationValue: Boolean = true
    open fun setEmptyText(text: CharSequence?) { emptyTextValue = text }
    fun getEmptyText(): CharSequence? = emptyTextValue
    open fun setListShown(shown: Boolean) { listShownValue = shown; listShownAnimationValue = true }
    open fun setListShownNoAnimation(shown: Boolean) { listShownValue = shown; listShownAnimationValue = false }
    fun isListShown(): Boolean = listShownValue
    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View? {
        val lv = android.widget.ListView(getActivity())
        lv.setAdapter(adapterValue)
        listView = lv
        return lv
    }
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        (view as? android.widget.ListView)?.let { listView = it }
    }
}

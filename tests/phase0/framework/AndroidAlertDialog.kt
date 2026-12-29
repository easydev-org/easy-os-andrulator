package android.app

import android.content.Context
import android.content.DialogInterface
import android.os.Bundle
import android.view.View
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView

/**
 * Real android.app.AlertDialog: a Dialog whose content is a simple vertical
 * layout (title, message, custom view, buttons). AppCompat's AlertDialog
 * subclasses this via the support library's own class, while direct framework
 * users get a working dialog with a real Context/Window.
 */
open class AlertDialog : Dialog, DialogInterface {
    internal var titleView: TextView? = null
    internal var messageView: TextView? = null
    internal var customView: View? = null
    internal var buttonPanel: LinearLayout? = null
    internal var positiveButton: Button? = null
    internal var negativeButton: Button? = null
    internal var neutralButton: Button? = null
    internal var listView: ListView? = null
    internal var contentLayout: LinearLayout? = null
    internal var onShowListener: DialogInterface.OnShowListener? = null
    internal var positiveListener: DialogInterface.OnClickListener? = null
    internal var negativeListener: DialogInterface.OnClickListener? = null
    internal var neutralListener: DialogInterface.OnClickListener? = null

    constructor(context: Context?) : super(context) {
        windowValueInit()
    }
    constructor(context: Context?, themeResId: Int) : super(context, themeResId) {
        windowValueInit()
    }
    private fun windowValueInit() {
        val root = LinearLayout(contextValue)
        root.setOrientation(1)
        contentLayout = root
        setContentView(root)
    }

    override fun show() {
        super.show()
        onShowListener?.onShow(this)
    }
    override fun setOnShowListener(l: Any?) { onShowListener = l as? DialogInterface.OnShowListener }
    override fun setTitle(t: CharSequence?) {
        if (titleView == null) {
            val tv = TextView(contextValue)
            titleView = tv
            contentLayout?.addView(tv, 0)
        }
        titleView?.setText(t)
    }
    override fun setTitle(i: Int) { setTitle(contextValue?.getString(i) ?: "") }
    open fun setMessage(m: CharSequence?) {
        if (messageView == null) {
            val tv = TextView(contextValue)
            messageView = tv
            contentLayout?.addView(tv)
        }
        messageView?.setText(m)
    }
    open fun setView(v: View?) {
        customView = v
        if (v != null) {
            val p = v.getParent()
            if (p is android.view.ViewGroup) p.removeView(v)
            contentLayout?.addView(v)
        }
    }
    open fun setButton(which: Int, text: CharSequence?, listenerAny: Any?) {
        val listener = listenerAny as? DialogInterface.OnClickListener
        when (which) {
            DialogInterface.BUTTON_POSITIVE -> { positiveButton = ensureButton(positiveButton, text, listener, which) }
            DialogInterface.BUTTON_NEGATIVE -> { negativeButton = ensureButton(negativeButton, text, listener, which) }
            DialogInterface.BUTTON_NEUTRAL -> { neutralButton = ensureButton(neutralButton, text, listener, which) }
        }
    }
    open fun setButton(which: Int, text: CharSequence?, msg: android.os.Message?) { setButton(which, text, msg as Any?) }
    open fun getButton(which: Int): Button? = when (which) {
        DialogInterface.BUTTON_POSITIVE -> positiveButton
        DialogInterface.BUTTON_NEGATIVE -> negativeButton
        DialogInterface.BUTTON_NEUTRAL -> neutralButton
        else -> null
    }
    open fun getListView(): ListView? = listView
    private var iconDrawable: android.graphics.drawable.Drawable? = null
    private var iconAttribute: Int = 0
    private var inverseBackgroundForced: Boolean = false
    private var customTitleView: View? = null
    open fun setIcon(i: Int) { iconDrawable = contextValue?.resources?.getDrawable(i, contextValue?.getTheme()) }
    open fun setIcon(d: android.graphics.drawable.Drawable?) { iconDrawable = d }
    open fun setIconAttribute(i: Int) { iconAttribute = i }
    open fun setInverseBackgroundForced(b: Boolean) { inverseBackgroundForced = b }
    open fun setCustomTitle(v: View?) { customTitleView = v }

    private fun ensureButton(existing: Button?, text: CharSequence?, listener: DialogInterface.OnClickListener?, which: Int): Button {
        var b = existing
        if (b == null) {
            b = Button(contextValue)
            if (buttonPanel == null) {
                val row = LinearLayout(contextValue)
                row.setOrientation(0)
                buttonPanel = row
                contentLayout?.addView(row)
            }
            buttonPanel?.addView(b)
        }
        b.setText(text)
        b.setOnClickListener(object : View.OnClickListener {
            override fun onClick(v: View) { listener?.onClick(this@AlertDialog, which); dismiss() }
        })
        return b
    }

    class Builder {
        private val contextValue: Context?
        private var themeValue: Int = 0
        private var title: CharSequence? = null
        private var message: CharSequence? = null
        private var view: View? = null
        private var cancelable: Boolean = true
        private var positiveText: CharSequence? = null
        private var positiveListener: DialogInterface.OnClickListener? = null
        private var negativeText: CharSequence? = null
        private var negativeListener: DialogInterface.OnClickListener? = null
        private var neutralText: CharSequence? = null
        private var neutralListener: DialogInterface.OnClickListener? = null
        private var items: Array<CharSequence?>? = null
        private var itemsListener: DialogInterface.OnClickListener? = null
        private var adapter: android.widget.ListAdapter? = null
        private var onCancelListener: DialogInterface.OnCancelListener? = null
        private var onDismissListener: DialogInterface.OnDismissListener? = null
        private var onKeyListener: DialogInterface.OnKeyListener? = null
        private var iconRes: Int = 0
        private var singleChoiceListener: DialogInterface.OnClickListener? = null
        private var singleChoiceChecked: Int = -1

        constructor(context: Context?) { contextValue = context }
        constructor(context: Context?, themeResId: Int) { contextValue = context; themeValue = themeResId }

        open fun getContext(): Context? = contextValue
        open fun setTitle(title: CharSequence?): Builder { this.title = title; return this }
        open fun setTitle(resId: Int): Builder { this.title = contextValue?.getString(resId) ?: ""; return this }
        open fun setMessage(message: CharSequence?): Builder { this.message = message; return this }
        open fun setMessage(resId: Int): Builder { this.message = contextValue?.getString(resId) ?: ""; return this }
        open fun setView(view: View?): Builder { this.view = view; return this }
        open fun setView(layoutResId: Int): Builder { return this }
        open fun setView(view: View?, l: Int, t: Int, r: Int, b: Int): Builder { this.view = view; return this }
        open fun setCancelable(cancelable: Boolean): Builder { this.cancelable = cancelable; return this }
        open fun setOnCancelListener(l: DialogInterface.OnCancelListener?): Builder { this.onCancelListener = l; return this }
        open fun setOnDismissListener(l: DialogInterface.OnDismissListener?): Builder { this.onDismissListener = l; return this }
        open fun setOnKeyListener(l: DialogInterface.OnKeyListener?): Builder { this.onKeyListener = l; return this }
        open fun setIcon(resId: Int): Builder { iconRes = resId; return this }
        open fun setIcon(d: android.graphics.drawable.Drawable?): Builder = this
        open fun setIconAttribute(attr: Int): Builder = this
        open fun setCustomTitle(v: View?): Builder = this
        open fun setPositiveButton(text: CharSequence?, l: DialogInterface.OnClickListener?): Builder { positiveText = text; positiveListener = l; return this }
        open fun setPositiveButton(resId: Int, l: DialogInterface.OnClickListener?): Builder { positiveText = contextValue?.getString(resId) ?: ""; positiveListener = l; return this }
        open fun setNegativeButton(text: CharSequence?, l: DialogInterface.OnClickListener?): Builder { negativeText = text; negativeListener = l; return this }
        open fun setNegativeButton(resId: Int, l: DialogInterface.OnClickListener?): Builder { negativeText = contextValue?.getString(resId) ?: ""; negativeListener = l; return this }
        open fun setNeutralButton(text: CharSequence?, l: DialogInterface.OnClickListener?): Builder { neutralText = text; neutralListener = l; return this }
        open fun setNeutralButton(resId: Int, l: DialogInterface.OnClickListener?): Builder { neutralText = contextValue?.getString(resId) ?: ""; neutralListener = l; return this }
        open fun setItems(items: Array<CharSequence?>?, l: DialogInterface.OnClickListener?): Builder { this.items = items; itemsListener = l; return this }
        open fun setItems(resId: Int, l: DialogInterface.OnClickListener?): Builder { itemsListener = l; return this }
        open fun setAdapter(adapter: android.widget.ListAdapter?, l: DialogInterface.OnClickListener?): Builder { this.adapter = adapter; itemsListener = l; return this }
        open fun setSingleChoiceItems(items: Array<CharSequence?>?, checkedItem: Int, l: DialogInterface.OnClickListener?): Builder { this.items = items; singleChoiceChecked = checkedItem; singleChoiceListener = l; return this }
        open fun setSingleChoiceItems(adapter: android.widget.ListAdapter?, checkedItem: Int, l: DialogInterface.OnClickListener?): Builder { this.adapter = adapter; singleChoiceChecked = checkedItem; singleChoiceListener = l; return this }
        open fun setMultiChoiceItems(items: Array<CharSequence?>?, checked: BooleanArray?, l: DialogInterface.OnMultiChoiceClickListener?): Builder { this.items = items; return this }
        open fun setMultiChoiceItems(resId: Int, checked: BooleanArray?, l: DialogInterface.OnMultiChoiceClickListener?): Builder = this
        open fun setCursor(c: android.database.Cursor?, l: DialogInterface.OnClickListener?, labelColumn: String?): Builder = this
        open fun setOnItemSelectedListener(l: Any?): Builder = this
        open fun setInverseBackgroundForced(b: Boolean): Builder = this

        open fun create(): AlertDialog {
            val d = AlertDialog(contextValue, themeValue)
            if (title != null) d.setTitle(title)
            if (message != null) d.setMessage(message)
            if (view != null) d.setView(view)
            if (items != null) {
                val lv = ListView(contextValue)
                val arr = items!!
                val a = object : android.widget.BaseAdapter() {
                    override fun getCount(): Int = arr.size
                    override fun getItem(position: Int): Any? = arr[position]
                    override fun getView(position: Int, convertView: View?, parent: android.view.ViewGroup?): View? {
                        val tv = (convertView as? TextView) ?: TextView(contextValue)
                        tv.setText(arr[position])
                        return tv
                    }
                }
                lv.setAdapter(a)
                lv.setOnItemClickListener(object : android.widget.AdapterView.OnItemClickListener {
                    override fun onItemClick(parent: android.widget.AdapterView<*>?, view: View?, position: Int, id: Long) {
                        val l = singleChoiceListener ?: itemsListener
                        l?.onClick(d, position)
                        if (singleChoiceListener == null) d.dismiss()
                    }
                })
                d.listView = lv
                d.setView(lv)
            }
            d.setCancelable(cancelable)
            if (positiveText != null) d.setButton(DialogInterface.BUTTON_POSITIVE, positiveText, positiveListener as Any?)
            if (negativeText != null) d.setButton(DialogInterface.BUTTON_NEGATIVE, negativeText, negativeListener as Any?)
            if (neutralText != null) d.setButton(DialogInterface.BUTTON_NEUTRAL, neutralText, neutralListener as Any?)
            if (onCancelListener != null) d.setOnCancelListener(onCancelListener)
            if (onDismissListener != null) d.setOnDismissListener(onDismissListener)
            return d
        }
        open fun show(): AlertDialog { val d = create(); d.show(); return d }
    }
}

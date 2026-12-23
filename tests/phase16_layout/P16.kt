package app.hello

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.view.View
import android.widget.Button
import android.widget.CheckBox
import android.view.LinearLayout
import android.widget.TextView

/**
 * Phase 16: resources.arsc themes/attributes + binary AXML layout inflation.
 * The APK ships real res/layout/activity_main.xml, res/values/styles.xml
 * (AppTheme -> BaseTheme) and res/values/strings.xml; the manifest selects
 * AppTheme. setContentView(R.layout.activity_main) must inflate a real view
 * tree with resolved string/color/dimension/theme attributes.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // 1) theme attributes from the manifest theme (AppTheme -> BaseTheme)
        val theme = getTheme()
        val tvNoTitle = android.util.TypedValue()
        val hasNoTitle = theme.resolveAttribute(0x01010056, tvNoTitle, true)   // android:windowNoTitle
        val bg = android.util.TypedValue()
        val hasBg = theme.resolveAttribute(0x01010031, bg, true)                // android:colorBackground
        val actionBar = android.util.TypedValue()
        val hasActionBar = theme.resolveAttribute(0x010102cd, actionBar, true)  // android:windowActionBar

        // 2) inflate the real layout resource
        setContentView(R.layout.activity_main)
        val title = findViewById<TextView>(R.id.title)
        val subtitle = findViewById<TextView>(R.id.subtitle)
        val row = findViewById<android.view.LinearLayout>(R.id.row)
        val ok = findViewById<Button>(R.id.ok)
        val check = findViewById<CheckBox>(R.id.check)

        val rvdbg = resources.nativeResolve(R.string.title_text)
        Log.i("p16", "res string=" + resources.getString(R.string.title_text) + " type=" + resources.getResourceTypeName(R.string.title_text) + " rv0cls=" + rvdbg[0]?.javaClass?.name + " rv0=" + rvdbg[0] + " rv2cls=" + rvdbg[2]?.javaClass?.name + " cls=" + title?.javaClass?.name + " rawText=" + title?.getText())
        val titleText = title?.getText()?.toString() ?: "null"
        val subText = subtitle?.getText()?.toString() ?: "null"
        val okText = ok?.getText()?.toString() ?: "null"
        val checkChecked = check?.isChecked() ?: false
        val rowChildren = row?.getChildCount() ?: -1
        val titleSize = title?.getTextSize() ?: 0f
        val titleColor = title?.getCurrentTextColor() ?: 0

        Log.i("p16", "theme hasNoTitle=" + hasNoTitle + " noTitleVal=" + tvNoTitle.data +
            " hasBg=" + hasBg + " bg=" + Integer.toHexString(bg.data) + " actionBar=" + actionBar.data)
        Log.i("p16", "title=" + titleText + " size=" + titleSize + " color=" + Integer.toHexString(titleColor) +
            " subtitle=" + subText + " ok=" + okText + " checked=" + checkChecked + " rowKids=" + rowChildren)

        val okAll = title != null && subtitle != null && ok != null && check != null &&
            titleText == "Layout Title" && subText == "sub" && okText == "OK" && checkChecked &&
            rowChildren == 2 && titleSize > 8f && titleColor == 0xFFFFFFFF.toInt() &&
            hasNoTitle && tvNoTitle.data != 0 && hasBg && bg.data == 0xFF223344.toInt() && hasActionBar && actionBar.data == 0
        if (okAll) Log.i("p16", "PHASE16_LAYOUT_PASS") else Log.i("p16", "PHASE16_LAYOUT_FAIL")

        val v = View(96, 52)
        v.setBackgroundColor(0xFF223344.toInt())
        setContentView(v)
    }
}

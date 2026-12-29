// ABI client: android.widget real state through the public SDK surface
// (BaseAdapter/AdapterView, ImageView, ProgressBar, AbsSeekBar, SeekBar,
// RatingBar, ListView, GridView, Spinner, ViewAnimator, TextSwitcher,
// ImageSwitcher, CursorAdapter, AutoCompleteTextView, Toast, Magnifier,
// ShareActionProvider).
fun main() {
    val ctx = android.app.Application()

    // BaseAdapter
    val ba = object : android.widget.BaseAdapter() {
        override fun getCount(): Int = 3
        override fun getItem(position: Int): Any = "row" + position
        override fun getItemId(position: Int): Long = position.toLong()
        override fun getView(position: Int, convertView: android.view.View?, parent: android.view.ViewGroup?): android.view.View = convertView ?: android.view.View(ctx)
    }
    println("baseAdapter=" + ba.getCount() + "," + ba.getItem(0) + "," + ba.isEmpty() + " type=" + ba.getItemViewType(0) + " types=" + ba.getViewTypeCount())

    // ListView
    val lv = android.widget.ListView(ctx)
    lv.setItemsCanFocus(true)
    lv.setOnItemLongClickListener(object : android.widget.AdapterView.OnItemLongClickListener {
        override fun onItemLongClick(parent: android.widget.AdapterView<*>?, view: android.view.View?, position: Int, id: Long): Boolean = true
    })
    println("listView=" + lv.getItemsCanFocus())

    // GridView
    val gv = android.widget.GridView(ctx)
    gv.setNumColumns(3)
    println("gridView=" + gv.getNumColumns())

    // Spinner
    val sp = android.widget.Spinner(ctx)
    sp.setDropDownWidth(200); sp.setPrompt("Choose")
    sp.setAdapter(object : android.widget.BaseAdapter() {
        override fun getCount(): Int = 2
        override fun getItem(position: Int): Any = "item" + position
        override fun getItemId(position: Int): Long = position.toLong()
        override fun getView(position: Int, convertView: android.view.View?, parent: android.view.ViewGroup?): android.view.View = android.view.View(ctx)
    })
    sp.setSelection(1)
    println("spinner=" + sp.getSelectedItemPosition() + "," + sp.getSelectedItem() + "," + sp.getDropDownWidth() + "," + sp.getPrompt())

    // ViewAnimator / TextSwitcher
    val va = android.widget.ViewAnimator(ctx)
    va.setInAnimation(ctx, 1); va.setOutAnimation(ctx, 2)
    println("animator=" + (va.getInAnimation() != null) + "," + (va.getOutAnimation() != null))
    val ts = android.widget.TextSwitcher(ctx)
    ts.setText("hello")
    println("textSwitcher=" + (ts.getChildCount() == 0))

    // ImageView
    val iv = android.widget.ImageView(ctx)
    iv.setImageURI(android.net.Uri.parse("content://img/1"))
    println("imageView=" + (iv.getDrawable() != null))

    // ProgressBar / AbsSeekBar
    val pb = android.widget.ProgressBar(ctx)
    pb.setMax(200); pb.setProgress(50); pb.setSecondaryProgress(75)
    println("progress=" + pb.getProgress() + "/" + pb.getMax() + " secondary=" + pb.getSecondaryProgress())
    val sb = android.widget.SeekBar(ctx)
    sb.setKeyProgressIncrement(5)
    println("seekBar=" + sb.getKeyProgressIncrement())

    // RatingBar
    val rb = android.widget.RatingBar(ctx)
    rb.setNumStars(5); rb.setStepSize(0.5f); rb.setRating(3.5f)
    rb.setRating(9f)
    println("rating=" + rb.getRating() + " stars=" + rb.getNumStars() + " step=" + rb.getStepSize())

    // AutoCompleteTextView
    val ac = android.widget.AutoCompleteTextView(ctx)
    ac.setThreshold(3)
    println("autoComplete=" + ac.getThreshold())

    // Toast
    val toast = android.widget.Toast.makeText(ctx, "hi", android.widget.Toast.LENGTH_SHORT)
    val tv = android.widget.TextView(ctx)
    toast.setView(tv)
    toast.show()
    println("toast=" + toast.getDuration() + " view=" + (toast.getView() === tv))

    // Magnifier
    val mag = android.widget.Magnifier.Builder(android.view.View(ctx)).setSize(120, 80).setInitialZoom(2f).build()
    mag.show(10f, 20f)
    mag.setZoom(3f)
    println("magnifier=" + mag.getWidth() + "x" + mag.getHeight() + " zoom=" + mag.getZoom())
    mag.dismiss()

    // ShareActionProvider
    val sap = android.widget.ShareActionProvider(ctx)
    sap.setShareHistoryFileName("hist")
    val shareIntent = android.content.Intent("android.intent.action.SEND")
    sap.setShareIntent(shareIntent)
    println("share=ok")

    // CursorAdapter
    val ca = object : android.widget.CursorAdapter(ctx, null, true) {
        override fun bindView(view: android.view.View?, context: android.content.Context?, cursor: android.database.Cursor?) { }
        override fun newView(context: android.content.Context?, cursor: android.database.Cursor?, parent: android.view.ViewGroup?): android.view.View = android.view.View(context)
    }
    val fp = object : android.widget.FilterQueryProvider {
        override fun runQuery(constraint: CharSequence?): android.database.Cursor? = null
    }
    ca.setFilterQueryProvider(fp)
    println("cursorAdapter=" + ca.getCount() + " provider=" + (ca.getFilterQueryProvider() === fp))

    println("END")
}

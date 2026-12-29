// ABI client: android.provider real state through the public SDK surface
// (Settings global/system store, Settings.canDrawOverlays, System
// getConfiguration, DocumentsContract isDocumentUri/isTreeUri/removeDocument,
// MediaStore getPickImagesMaxLimit/openAssetFileDescriptor).
fun main() {
    val ctx = android.app.Application()
    val cr = ctx.getContentResolver()

    // Settings store
    android.provider.Settings.Global.putString(cr, "k", "v")
    println("settings.str=" + android.provider.Settings.Global.getString(cr, "k"))
    android.provider.Settings.System.putInt(cr, "n", 7)
    println("settings.int=" + android.provider.Settings.System.getInt(cr, "n", 0))

    // canDrawOverlays
    println("settings.overlay=" + android.provider.Settings.canDrawOverlays(ctx))

    // System.getConfiguration
    val conf = android.content.res.Configuration()
    android.provider.Settings.System.getConfiguration(cr, conf)
    println("config.dp=" + conf.screenWidthDp + "x" + conf.screenHeightDp + " orient=" + (conf.orientation == 1 || conf.orientation == 2))

    // DocumentsContract
    val docUri = android.net.Uri.parse("content://com.example.documents/document/abc")
    val treeUri = android.net.Uri.parse("content://com.example.documents/tree/root/document/abc")
    println("docs=" + android.provider.DocumentsContract.isDocumentUri(ctx, docUri) + "," + android.provider.DocumentsContract.isTreeUri(treeUri) + "," + android.provider.DocumentsContract.isTreeUri(docUri))
    val parent = android.net.Uri.parse("content://com.example.documents/document/root")
    println("docs.remove=" + android.provider.DocumentsContract.removeDocument(cr, docUri, parent))

    // MediaStore
    println("media.limit=" + android.provider.MediaStore.getPickImagesMaxLimit())

    println("END")
}

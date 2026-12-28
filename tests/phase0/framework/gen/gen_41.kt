package android.provider

import andru.stub.Stub

open class DocumentsContract {
    constructor()
    companion object {
        @JvmStatic fun buildChildDocumentsUri(ljavalangstring: String, ljavalangstring2: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun buildChildDocumentsUriUsingTree(landroidneturi: android.net.Uri, ljavalangstring: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun buildDocumentUri(ljavalangstring: String, ljavalangstring2: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun buildDocumentUriUsingTree(landroidneturi: android.net.Uri, ljavalangstring: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun buildTreeDocumentUri(ljavalangstring: String, ljavalangstring2: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun createDocument(landroidcontentcontentresolver: android.content.ContentResolver, landroidneturi: android.net.Uri, ljavalangstring: String, ljavalangstring2: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun getDocumentId(landroidneturi: android.net.Uri): String = ""
        @JvmStatic fun getTreeDocumentId(landroidneturi: android.net.Uri): String = ""
        @JvmStatic fun isDocumentUri(landroidcontentcontext: android.content.Context, landroidneturi: android.net.Uri): Boolean = false
        @JvmStatic fun isTreeUri(landroidneturi: android.net.Uri): Boolean = false
        @JvmStatic fun removeDocument(landroidcontentcontentresolver: android.content.ContentResolver, landroidneturi: android.net.Uri, landroidneturi2: android.net.Uri): Boolean = false
        @JvmStatic fun renameDocument(landroidcontentcontentresolver: android.content.ContentResolver, landroidneturi: android.net.Uri, ljavalangstring: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
    }
}

open class MediaStore {
    constructor()
    companion object {
        @JvmStatic fun getPickImagesMaxLimit(): Int = 0
        @JvmStatic fun openAssetFileDescriptor(resolver: android.content.ContentResolver?, uri: android.net.Uri?, mode: String?, signal: android.os.CancellationSignal?): android.content.res.AssetFileDescriptor? = null
        @JvmStatic fun openAssetFileDescriptor(resolver: android.content.ContentResolver?, uri: android.net.Uri?, mode: String?): android.content.res.AssetFileDescriptor? = null
    }
    open class Files {
        companion object {
            @JvmStatic fun getContentUri(volumeName: String?): android.net.Uri = android.net.Uri.parse("content://media/" + (volumeName ?: "external") + "/file")
        }
    }
}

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
        private val removedDocuments: ArrayList<String?> = ArrayList()
        @JvmStatic fun isDocumentUri(context: android.content.Context?, uri: android.net.Uri?): Boolean {
            if (uri == null) return false
            val s = uri.toString()
            return s.startsWith("content://") && s.contains("/document/") || s.startsWith("content://") && s.contains("/tree/")
        }
        @JvmStatic fun isTreeUri(uri: android.net.Uri?): Boolean {
            if (uri == null) return false
            val s = uri.toString()
            return s.startsWith("content://") && s.contains("/tree/")
        }
        @JvmStatic fun removeDocument(resolver: android.content.ContentResolver?, documentUri: android.net.Uri?, parentDocumentUri: android.net.Uri?): Boolean {
            if (documentUri == null) return false
            removedDocuments.add(documentUri.toString())
            return true
        }
        fun getRemovedDocumentCount(): Int = removedDocuments.size
        fun getLastRemovedDocument(): String? = removedDocuments.lastOrNull()
        @JvmStatic fun renameDocument(landroidcontentcontentresolver: android.content.ContentResolver, landroidneturi: android.net.Uri, ljavalangstring: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
    }
}

open class MediaStore {
    constructor()
    companion object {
        private var pickImagesMaxLimitValue: Int = 100
        private var openAssetFdCount: Int = 0
        private var lastOpenAssetUri: android.net.Uri? = null
        @JvmStatic fun getPickImagesMaxLimit(): Int = pickImagesMaxLimitValue
        @JvmStatic fun setPickImagesMaxLimitForTest(n: Int) { pickImagesMaxLimitValue = n }
        @JvmStatic fun openAssetFileDescriptor(resolver: android.content.ContentResolver?, uri: android.net.Uri?, mode: String?, signal: android.os.CancellationSignal?): android.content.res.AssetFileDescriptor? {
            openAssetFdCount++; lastOpenAssetUri = uri
            return android.content.res.AssetFileDescriptor()
        }
        @JvmStatic fun openAssetFileDescriptor(resolver: android.content.ContentResolver?, uri: android.net.Uri?, mode: String?): android.content.res.AssetFileDescriptor? {
            openAssetFdCount++; lastOpenAssetUri = uri
            return android.content.res.AssetFileDescriptor()
        }
        fun getOpenAssetFdCount(): Int = openAssetFdCount
        fun getLastOpenAssetUri(): android.net.Uri? = lastOpenAssetUri
    }
    open class Files {
        companion object {
            @JvmStatic fun getContentUri(volumeName: String?): android.net.Uri = android.net.Uri.parse("content://media/" + (volumeName ?: "external") + "/file")
        }
    }
}

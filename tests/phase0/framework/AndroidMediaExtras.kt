package android.media

open class MediaMetadata {
    constructor()
    fun getString(key: String?): CharSequence? = null
    fun getLong(key: String?): Long = 0L
    fun getBitmap(key: String?): android.graphics.Bitmap? = null
    fun getText(key: String?): CharSequence? = null
    fun keySet(): MutableSet<String> = HashSet()
    fun size(): Int = 0
    fun describeContents(): Int = 0
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
    open class Builder {
        constructor()
        constructor(source: MediaMetadata?)
        fun putText(key: String?, value: CharSequence?): Builder = this
        fun putString(key: String?, value: String?): Builder = this
        fun putLong(key: String?, value: Long): Builder = this
        fun putBitmap(key: String?, value: android.graphics.Bitmap?): Builder = this
        fun build(): MediaMetadata = MediaMetadata()
    }
    companion object {
        const val METADATA_KEY_TITLE: String = "android.media.metadata.TITLE"
        const val METADATA_KEY_ARTIST: String = "android.media.metadata.ARTIST"
        const val METADATA_KEY_ALBUM: String = "android.media.metadata.ALBUM"
        const val METADATA_KEY_DURATION: String = "android.media.metadata.DURATION"
    }
}

open class Rating {
    constructor()
    fun isRated(): Boolean = false
    fun getStarRating(): Float = 0f
    fun getRatingStyle(): Int = 0
    fun hasHeart(): Boolean = false
    fun isThumbUp(): Boolean = false
    fun describeContents(): Int = 0
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
    companion object {
        const val RATING_NONE: Int = 0
        const val RATING_HEART: Int = 1
        const val RATING_THUMB_UP_DOWN: Int = 2
        const val RATING_3_STARS: Int = 3
        const val RATING_4_STARS: Int = 4
        const val RATING_5_STARS: Int = 5
        const val RATING_PERCENTAGE: Int = 6
    }
}

package android.media

open class MediaMetadata {
    internal val values = java.util.LinkedHashMap<String, Any?>()
    constructor()
    constructor(other: MediaMetadata?) { if (other != null) values.putAll(other.values) }
    fun getString(key: String?): CharSequence? = values[key] as? CharSequence
    fun getLong(key: String?): Long = (values[key] as? Number)?.toLong() ?: 0L
    fun getBitmap(key: String?): android.graphics.Bitmap? = values[key] as? android.graphics.Bitmap
    fun getText(key: String?): CharSequence? = values[key] as? CharSequence
    fun keySet(): MutableSet<String> = values.keys
    fun size(): Int = values.size
    fun describeContents(): Int = 0
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) {
        if (dest == null) return
        dest.writeInt(values.size)
        for ((k, v) in values) {
            dest.writeString(k)
            when (v) {
                is CharSequence -> dest.writeString(v.toString())
                is Long -> dest.writeLong(v)
                is Int -> dest.writeInt(v)
                is android.graphics.Bitmap -> dest.writeValue(v)
                else -> dest.writeValue(v)
            }
        }
    }
    open class Builder {
        private val md = MediaMetadata()
        constructor()
        constructor(source: MediaMetadata?) { if (source != null) md.values.putAll(source.values) }
        fun putText(key: String?, value: CharSequence?): Builder { if (key != null) md.values[key] = value; return this }
        fun putString(key: String?, value: String?): Builder { if (key != null) md.values[key] = value; return this }
        fun putLong(key: String?, value: Long): Builder { if (key != null) md.values[key] = value; return this }
        fun putBitmap(key: String?, value: android.graphics.Bitmap?): Builder { if (key != null) md.values[key] = value; return this }
        fun build(): MediaMetadata = MediaMetadata(md)
    }
    companion object {
        const val METADATA_KEY_TITLE: String = "android.media.metadata.TITLE"
        const val METADATA_KEY_ARTIST: String = "android.media.metadata.ARTIST"
        const val METADATA_KEY_ALBUM: String = "android.media.metadata.ALBUM"
        const val METADATA_KEY_DURATION: String = "android.media.metadata.DURATION"
    }
}

open class Rating {
    private var style: Int = RATING_NONE
    private var starRating: Float = -1f
    private var heart: Boolean = false
    private var thumbUp: Boolean = false
    private var percent: Int = -1
    constructor() { }
    constructor(style: Int) { this.style = style }
    fun isRated(): Boolean = when (style) {
        RATING_HEART -> heart
        RATING_THUMB_UP_DOWN -> thumbUp
        RATING_3_STARS, RATING_4_STARS, RATING_5_STARS -> starRating >= 0f
        RATING_PERCENTAGE -> percent >= 0
        else -> false
    }
    fun getStarRating(): Float = if (starRating >= 0f) starRating else -1f
    fun getRatingStyle(): Int = style
    fun hasHeart(): Boolean = style == RATING_HEART && heart
    fun isThumbUp(): Boolean = style == RATING_THUMB_UP_DOWN && thumbUp
    fun getPercentRating(): Int = percent
    fun describeContents(): Int = 0
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) {
        if (dest == null) return
        dest.writeInt(style)
        when (style) {
            RATING_HEART -> dest.writeInt(if (heart) 1 else 0)
            RATING_THUMB_UP_DOWN -> dest.writeInt(if (thumbUp) 1 else 0)
            RATING_PERCENTAGE -> dest.writeInt(percent)
            else -> dest.writeFloat(starRating)
        }
    }
    companion object {
        @JvmStatic fun newHeartRating(hasHeart: Boolean): Rating = Rating(RATING_HEART).also { it.heart = hasHeart }
        @JvmStatic fun newThumbRating(thumbUp: Boolean): Rating = Rating(RATING_THUMB_UP_DOWN).also { it.thumbUp = thumbUp }
        @JvmStatic fun newStarRating(starRatingStyle: Int, starRating: Float): Rating = Rating(starRatingStyle).also { it.starRating = starRating }
        @JvmStatic fun newPercentageRating(percent: Int): Rating = Rating(RATING_PERCENTAGE).also { it.percent = percent }
        @JvmStatic fun newUnratedRating(ratingStyle: Int): Rating = Rating(ratingStyle)
        const val RATING_NONE: Int = 0
        const val RATING_HEART: Int = 1
        const val RATING_THUMB_UP_DOWN: Int = 2
        const val RATING_3_STARS: Int = 3
        const val RATING_4_STARS: Int = 4
        const val RATING_5_STARS: Int = 5
        const val RATING_PERCENTAGE: Int = 6
    }
}

package android.os.storage

import android.content.Context
import java.io.File

open class StorageVolume {
    private var primaryValue: Boolean = false
    private var uuidValue: String? = null
    private var stateValue: String = "mounted"
    private var descriptionValue: String? = null
    private var directoryValue: File? = null
    private var emulatedValue: Boolean = false
    constructor()
    constructor(primary: Boolean) { primaryValue = primary; emulatedValue = primary }
    internal fun setPrimaryInfo(uuid: String?, dir: String?, desc: String?) {
        uuidValue = uuid; descriptionValue = desc
        directoryValue = if (dir != null) File(dir) else null
    }
    open fun isPrimary(): Boolean = primaryValue
    open fun isEmulated(): Boolean = emulatedValue
    open fun getUuid(): String? = uuidValue
    open fun getState(): String = stateValue
    open fun getDescription(context: Context?): String = descriptionValue ?: "Internal storage"
    open fun getDirectory(): File? = directoryValue
    open fun getPath(): String? = directoryValue?.path
    open fun getPathFile(): File? = directoryValue
    open fun createOpenDocumentTreeIntent(): android.content.Intent = android.content.Intent()
    override fun equals(other: Any?): Boolean = other is StorageVolume && other.primaryValue == primaryValue && other.uuidValue == uuidValue
    override fun hashCode(): Int = (if (primaryValue) 1 else 0) * 31 + (uuidValue?.hashCode() ?: 0)
}

open class StorageManager {
    constructor()
    open fun getStorageVolumes(): MutableList<StorageVolume> {
        val l = ArrayList<StorageVolume>()
        l.add(primaryVolume())
        return l
    }
    open fun getPrimaryStorageVolume(): StorageVolume = primaryVolume()
    private fun primaryVolume(): StorageVolume {
        val v = StorageVolume(true)
        v.setPrimaryInfo("primary", "/storage/emulated/0", "Internal shared storage")
        return v
    }
    @JvmField var encrypted: Boolean = false
    @JvmField var lastVolumeFile: String = ""
    open fun getStorageVolume(file: File?): StorageVolume? { lastVolumeFile = file?.getPath() ?: ""; return if (file != null) primaryVolume() else null }
    open fun getVolumeList(): Array<StorageVolume> = arrayOf(primaryVolume())
    open fun isEncrypted(): Boolean = encrypted
}

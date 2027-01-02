package dev.achroma.app.core

import org.json.JSONObject
import java.util.concurrent.locks.ReentrantReadWriteLock
import kotlin.concurrent.read
import kotlin.concurrent.write

object AchromaBridge {
    init {
        System.loadLibrary("achroma_ffi")
    }

    external fun nativeCreate(): Long
    external fun nativeCreateWithDataDir(dataDir: String): Long
    external fun nativeDestroy(handle: Long)
    external fun nativeSnapshotJson(handle: Long): String
    external fun nativePollJobJson(handle: Long): String
    external fun nativeDispatchJson(handle: Long, cmdJson: String): String
    external fun nativeChartJson(handle: Long, chartKind: String, width: Float, height: Float): String
    external fun nativeScannerRgba(handle: Long, width: Int, height: Int): ByteArray
    external fun nativeScannerLoupeRgba(handle: Long, size: Int): ByteArray
}

class AchromaSession(dataDir: String? = null) {
    private val lock = ReentrantReadWriteLock()
    private var handle: Long = if (!dataDir.isNullOrEmpty()) {
        AchromaBridge.nativeCreateWithDataDir(dataDir)
    } else {
        AchromaBridge.nativeCreate()
    }

    fun snapshot(): JSONObject = lock.read {
        if (handle == 0L) return JSONObject()
        runCatching { JSONObject(AchromaBridge.nativeSnapshotJson(handle)) }.getOrDefault(JSONObject())
    }

    fun pollJob(): JSONObject = lock.read {
        if (handle == 0L) return JSONObject()
        runCatching { JSONObject(AchromaBridge.nativePollJobJson(handle)) }.getOrDefault(JSONObject())
    }

    fun dispatch(cmd: JSONObject): JSONObject = lock.read {
        if (handle == 0L) return JSONObject()
        runCatching { JSONObject(AchromaBridge.nativeDispatchJson(handle, cmd.toString())) }.getOrDefault(JSONObject())
    }

    fun dispatch(type: String): JSONObject = dispatch(JSONObject().put("type", type))

    fun chartJson(kind: String, width: Float, height: Float): String = lock.read {
        if (handle == 0L) return "{}"
        AchromaBridge.nativeChartJson(handle, kind, width, height)
    }

    fun scannerRgba(width: Int, height: Int): ByteArray = lock.read {
        if (handle == 0L) return ByteArray(0)
        AchromaBridge.nativeScannerRgba(handle, width, height)
    }

    fun scannerLoupeRgba(size: Int): ByteArray = lock.read {
        if (handle == 0L) return ByteArray(0)
        AchromaBridge.nativeScannerLoupeRgba(handle, size)
    }

    fun close() = lock.write {
        if (handle != 0L) {
            val h = handle
            handle = 0L
            AchromaBridge.nativeDestroy(h)
        }
    }
}

fun JSONObject.str(key: String, fallback: String = ""): String =
    optJSONObject("strings")?.optString(key, fallback)?.ifEmpty { fallback } ?: fallback

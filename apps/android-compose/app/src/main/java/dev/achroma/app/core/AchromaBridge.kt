package dev.achroma.app.core

import org.json.JSONObject

object AchromaBridge {
    init {
        System.loadLibrary("achroma_ffi")
    }

    external fun nativeCreate(): Long
    external fun nativeDestroy(handle: Long)
    external fun nativeSnapshotJson(handle: Long): String
    external fun nativeDispatchJson(handle: Long, cmdJson: String): String
    external fun nativeChartJson(handle: Long, chartKind: String, width: Float, height: Float): String
    external fun nativeScannerRgba(handle: Long, width: Int, height: Int): ByteArray
    external fun nativeScannerLoupeRgba(handle: Long, size: Int): ByteArray
}

class AchromaSession {
    private var handle: Long = AchromaBridge.nativeCreate()

    fun snapshot(): JSONObject = JSONObject(AchromaBridge.nativeSnapshotJson(handle))

    fun dispatch(cmd: JSONObject): JSONObject =
        JSONObject(AchromaBridge.nativeDispatchJson(handle, cmd.toString()))

    fun dispatch(type: String): JSONObject = dispatch(JSONObject().put("type", type))

    fun chartJson(kind: String, width: Float, height: Float): String =
        AchromaBridge.nativeChartJson(handle, kind, width, height)

    fun scannerRgba(width: Int, height: Int): ByteArray =
        AchromaBridge.nativeScannerRgba(handle, width, height)

    fun scannerLoupeRgba(size: Int): ByteArray =
        AchromaBridge.nativeScannerLoupeRgba(handle, size)

    fun close() {
        if (handle != 0L) {
            AchromaBridge.nativeDestroy(handle)
            handle = 0L
        }
    }
}

fun JSONObject.str(key: String, fallback: String = ""): String =
    optJSONObject("strings")?.optString(key, fallback)?.ifEmpty { fallback } ?: fallback

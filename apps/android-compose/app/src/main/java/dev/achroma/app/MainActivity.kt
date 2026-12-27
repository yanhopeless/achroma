package dev.achroma.app

import android.content.Context
import android.content.Intent
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbManager
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.mutableStateOf
import dev.achroma.app.core.AchromaSession
import dev.achroma.app.ui.AchromaApp
import org.json.JSONObject
import java.io.File

class MainActivity : ComponentActivity() {
    private lateinit var session: AchromaSession
    private val snapState = mutableStateOf(JSONObject())

    private val pickTiffLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "imported_target.tif") }?.let { path ->
                snapState.value = session.dispatch(
                    JSONObject().put("type", "import_scanner_tiff").put("path", path)
                )
            }
        }

    private val pickProfileLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "imported_profile.icc") }?.let { path ->
                snapState.value = session.dispatch(
                    JSONObject().put("type", "import_profile").put("path", path)
                )
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        session = AchromaSession()
        // Android handheld defaults to Spot & Spectral Meter for field portability.
        snapState.value = session.dispatch(JSONObject().put("type", "navigate").put("route", "spot"))
        handleUsbIntent(intent)

        setContent {
            AchromaApp(
                session = session,
                snap = snapState.value,
                onUpdate = { snapState.value = it },
                onPickTiff = { pickTiffLauncher.launch(arrayOf("image/tiff", "*/*")) },
                onPickProfile = { pickProfileLauncher.launch(arrayOf("*/*")) }
            )
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleUsbIntent(intent)
    }

    override fun onDestroy() {
        super.onDestroy()
        if (::session.isInitialized) {
            session.close()
        }
    }

    private fun handleUsbIntent(intent: Intent?) {
        if (intent?.action != UsbManager.ACTION_USB_DEVICE_ATTACHED) return
        @Suppress("DEPRECATION")
        val device = intent.getParcelableExtra<UsbDevice>(UsbManager.EXTRA_DEVICE) ?: return
        val usbManager = getSystemService(Context.USB_SERVICE) as? UsbManager ?: return
        if (!usbManager.hasPermission(device)) return
        val conn = usbManager.openDevice(device) ?: return
        val fd = conn.fileDescriptor
        snapState.value = session.dispatch(
            JSONObject()
                .put("type", "register_android_usb_fd")
                .put("fd", fd)
                .put("vid", device.vendorId)
                .put("pid", device.productId)
                .put("device_name", device.productName ?: device.deviceName)
        )
    }

    private fun copyUriToCache(uri: Uri, filename: String): String? {
        return runCatching {
            val out = File(cacheDir, filename)
            contentResolver.openInputStream(uri)?.use { input ->
                out.outputStream().use { output -> input.copyTo(output) }
            }
            out.absolutePath
        }.getOrNull()
    }
}

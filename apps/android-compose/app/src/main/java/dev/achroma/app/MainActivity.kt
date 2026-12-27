package dev.achroma.app

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbDeviceConnection
import android.hardware.usb.UsbManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.mutableStateOf
import androidx.core.content.ContextCompat
import dev.achroma.app.core.AchromaSession
import dev.achroma.app.ui.AchromaApp
import org.json.JSONObject
import java.io.File

class MainActivity : ComponentActivity() {
    companion object {
        private const val ACTION_USB_PERMISSION = "dev.achroma.app.USB_PERMISSION"
    }

    private lateinit var session: AchromaSession
    private val snapState = mutableStateOf(JSONObject())
    // Retain open UsbDeviceConnection for activity lifetime so GC never closes the native FD.
    private var activeUsbConnection: UsbDeviceConnection? = null
    private var usbReceiverRegistered = false

    private val usbPermissionReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (intent?.action != ACTION_USB_PERMISSION) return
            val granted = intent.getBooleanExtra(UsbManager.EXTRA_PERMISSION_GRANTED, false)
            @Suppress("DEPRECATION")
            val device = intent.getParcelableExtra<UsbDevice>(UsbManager.EXTRA_DEVICE)
            if (granted && device != null) {
                openAndRegisterUsbDevice(device)
            }
        }
    }

    private val pickTiffLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "imported_target.tif") }?.let { path ->
                updateSnapshot(session.dispatch(JSONObject().put("type", "import_scanner_tiff").put("path", path)))
            }
        }

    private val pickRefLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "reference.txt") }?.let { path ->
                updateSnapshot(session.dispatch(JSONObject().put("type", "set_scanner_ref_path").put("path", path)))
            }
        }

    private val pickProfileLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "imported_profile.icc") }?.let { path ->
                updateSnapshot(session.dispatch(JSONObject().put("type", "import_profile").put("path", path)))
            }
        }

    private val pickCompareProfileLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "compare_profile.icc") }?.let { path ->
                updateSnapshot(session.dispatch(JSONObject().put("type", "import_compare_profile").put("path", path)))
            }
        }

    private val pickColProjLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
            uri?.let { copyUriToCache(it, "imported.colproj") }?.let { path ->
                updateSnapshot(session.dispatch(JSONObject().put("type", "import_col_proj").put("path", path)))
            }
        }

    private val saveColProjLauncher =
        registerForActivityResult(ActivityResultContracts.CreateDocument("application/zip")) { uri: Uri? ->
            uri?.let { exportFileToUri(it, "export_job.colproj", "export_col_proj") }
        }

    private val saveHtmlLauncher =
        registerForActivityResult(ActivityResultContracts.CreateDocument("text/html")) { uri: Uri? ->
            uri?.let { exportFileToUri(it, "achroma_report.html", "export_html_report") }
        }

    private val saveCsvLauncher =
        registerForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { uri: Uri? ->
            uri?.let { exportFileToUri(it, "achroma_history.csv", "export_history_csv") }
        }

    private val saveCubeLutLauncher =
        registerForActivityResult(ActivityResultContracts.CreateDocument("text/plain")) { uri: Uri? ->
            uri?.let { exportFileToUri(it, "achroma_3dlut.cube", "export_cube_lut") }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        session = AchromaSession(filesDir.absolutePath)
        // Android handheld defaults to Spot & Spectral Meter for field portability.
        updateSnapshot(session.dispatch(JSONObject().put("type", "navigate").put("route", "spot")))

        ContextCompat.registerReceiver(
            this,
            usbPermissionReceiver,
            IntentFilter(ACTION_USB_PERMISSION),
            ContextCompat.RECEIVER_NOT_EXPORTED
        )
        usbReceiverRegistered = true
        handleUsbIntent(intent)

        setContent {
            AchromaApp(
                session = session,
                snap = snapState.value,
                onUpdate = { updateSnapshot(it) },
                onPickTiff = { pickTiffLauncher.launch(arrayOf("image/tiff", "*/*")) },
                onPickRef = { pickRefLauncher.launch(arrayOf("text/*", "*/*")) },
                onPickProfile = { pickProfileLauncher.launch(arrayOf("*/*")) },
                onPickCompareProfile = { pickCompareProfileLauncher.launch(arrayOf("*/*")) },
                onImportColProj = { pickColProjLauncher.launch(arrayOf("*/*")) },
                onExportColProj = { saveColProjLauncher.launch("printer_job.colproj") },
                onExportHtml = { saveHtmlLauncher.launch("achroma-verification-report.html") },
                onExportCsv = { saveCsvLauncher.launch("achroma-history.csv") },
                onExportCubeLut = { saveCubeLutLauncher.launch("achroma-display-3dlut.cube") }
            )
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleUsbIntent(intent)
    }

    override fun onDestroy() {
        super.onDestroy()
        if (usbReceiverRegistered) {
            runCatching { unregisterReceiver(usbPermissionReceiver) }
            usbReceiverRegistered = false
        }
        runCatching { activeUsbConnection?.close() }
        activeUsbConnection = null
        stopService(Intent(this, CalibrationForegroundService::class.java))
        if (::session.isInitialized) {
            session.close()
        }
    }

    private fun updateSnapshot(next: JSONObject) {
        val wasRunning = snapState.value.optBoolean("live_job_running", false)
        val isRunning = next.optBoolean("live_job_running", false)
        snapState.value = next
        if (!wasRunning && isRunning) {
            runCatching {
                val svc = Intent(this, CalibrationForegroundService::class.java)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    startForegroundService(svc)
                } else {
                    startService(svc)
                }
            }
        } else if (wasRunning && !isRunning) {
            runCatching { stopService(Intent(this, CalibrationForegroundService::class.java)) }
        }
    }

    private fun handleUsbIntent(intent: Intent?) {
        if (intent?.action != UsbManager.ACTION_USB_DEVICE_ATTACHED) return
        @Suppress("DEPRECATION")
        val device = intent.getParcelableExtra<UsbDevice>(UsbManager.EXTRA_DEVICE) ?: return
        val usbManager = getSystemService(Context.USB_SERVICE) as? UsbManager ?: return
        if (usbManager.hasPermission(device)) {
            openAndRegisterUsbDevice(device)
        } else {
            val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                PendingIntent.FLAG_MUTABLE
            } else {
                0
            }
            val pi = PendingIntent.getBroadcast(
                this,
                0,
                Intent(ACTION_USB_PERMISSION).setPackage(packageName),
                flags
            )
            usbManager.requestPermission(device, pi)
        }
    }

    private fun openAndRegisterUsbDevice(device: UsbDevice) {
        val usbManager = getSystemService(Context.USB_SERVICE) as? UsbManager ?: return
        val conn = usbManager.openDevice(device) ?: return
        runCatching { activeUsbConnection?.close() }
        activeUsbConnection = conn
        val fd = conn.fileDescriptor
        updateSnapshot(
            session.dispatch(
                JSONObject()
                    .put("type", "register_android_usb_fd")
                    .put("fd", fd)
                    .put("vid", device.vendorId)
                    .put("pid", device.productId)
                    .put("device_name", device.productName ?: device.deviceName)
            )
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

    private fun exportFileToUri(uri: Uri, tempName: String, cmdType: String) {
        runCatching {
            val tmp = File(cacheDir, tempName)
            val next = session.dispatch(JSONObject().put("type", cmdType).put("path", tmp.absolutePath))
            if (tmp.exists()) {
                contentResolver.openOutputStream(uri)?.use { out ->
                    tmp.inputStream().use { input -> input.copyTo(out) }
                }
            }
            updateSnapshot(next)
        }
    }
}

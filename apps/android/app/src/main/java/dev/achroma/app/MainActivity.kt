package dev.achroma.app

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbDeviceConnection
import android.hardware.usb.UsbManager
import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity

/**
 * Thin Android host embedding Achroma's pure-Rust NshView UI while owning:
 * 1. UsbManager runtime OTG permission + raw POSIX FD handoff to isolated argyll-android-core
 * 2. FLAG_KEEP_SCREEN_ON during active display/strip measurement
 * 3. Storage Access Framework (SAF) .colproj / .icc / 16-bit TIFF URI bridging
 */
class MainActivity : ComponentActivity() {
    companion object {
        private const val ACTION_USB_PERMISSION = "dev.achroma.app.USB_PERMISSION"
    }

    private lateinit var usbManager: UsbManager
    private var activeConnection: UsbDeviceConnection? = null

    private val usbReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action != ACTION_USB_PERMISSION) return
            val granted = intent.getBooleanExtra(UsbManager.EXTRA_PERMISSION_GRANTED, false)
            val device: UsbDevice? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                intent.getParcelableExtra(UsbManager.EXTRA_DEVICE, UsbDevice::class.java)
            } else {
                @Suppress("DEPRECATION")
                intent.getParcelableExtra(UsbManager.EXTRA_DEVICE)
            }
            if (granted && device != null) {
                openInstrumentFd(device)
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        usbManager = getSystemService(Context.USB_SERVICE) as UsbManager
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val filter = IntentFilter(ACTION_USB_PERMISSION)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            registerReceiver(usbReceiver, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            @Suppress("UnspecifiedRegisterReceiverFlag")
            registerReceiver(usbReceiver, filter)
        }

        // Mount pure-Rust NshView once `nsh package --target android` produces `nsh.aar`.
        probeAttachedInstruments()
    }

    override fun onDestroy() {
        unregisterReceiver(usbReceiver)
        activeConnection?.close()
        activeConnection = null
        super.onDestroy()
    }

    private fun probeAttachedInstruments() {
        val supportedVids = setOf(0x0765, 0x0971, 0x085c, 0x0403)
        for (device in usbManager.deviceList.values) {
            if (device.vendorId !in supportedVids) continue
            if (usbManager.hasPermission(device)) {
                openInstrumentFd(device)
            } else {
                val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    PendingIntent.FLAG_MUTABLE
                } else {
                    0
                }
                val pi = PendingIntent.getBroadcast(this, 0, Intent(ACTION_USB_PERMISSION), flags)
                usbManager.requestPermission(device, pi)
            }
        }
    }

    private fun openInstrumentFd(device: UsbDevice) {
        activeConnection?.close()
        val conn = usbManager.openDevice(device) ?: return
        activeConnection = conn
        val rawFd = conn.fileDescriptor
        // Hand `rawFd`, `device.vendorId`, `device.productId` to the isolated AGPLv3 Argyll bridge.
        nativeOnUsbInstrumentReady(rawFd, device.vendorId, device.productId)
    }

    private external fun nativeOnUsbInstrumentReady(fd: Int, vid: Int, pid: Int)
}

package dev.achroma.app.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.achroma.app.core.AchromaSession
import dev.achroma.app.core.str
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.json.JSONObject
import kotlin.math.hypot
import kotlin.math.sqrt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AchromaApp(
    session: AchromaSession,
    snap: JSONObject,
    onUpdate: (JSONObject) -> Unit,
    onPickTiff: () -> Unit,
    onPickRef: () -> Unit,
    onPickProfile: () -> Unit,
    onPickCompareProfile: () -> Unit,
    onImportColProj: () -> Unit,
    onExportColProj: () -> Unit,
    onExportHtml: () -> Unit,
    onExportCsv: () -> Unit
) {
    val effectiveNeutral = snap.optBoolean("effective_neutral_gray", false)
    val route = snap.optString("route", "spot")
    val isTablet = LocalConfiguration.current.screenWidthDp >= 600
    val liveJob = snap.optBoolean("live_job_running", false)
    val installing = snap.optBoolean("installing_argyll", false)
    val receiverActive = snap.optBoolean("wireless_receiver_active", false)

    fun send(type: String) = onUpdate(session.dispatch(type))
    fun sendObj(obj: JSONObject) = onUpdate(session.dispatch(obj))

    // Poll background PTY job or archive installer
    LaunchedEffect(liveJob, installing) {
        while (liveJob || installing) {
            delay(180)
            val prevVer = snap.optLong("snapshot_version", 0)
            val next = withContext(Dispatchers.IO) { session.pollJob() }
            if (next.optLong("snapshot_version", 0) != prevVer) {
                onUpdate(next)
            }
        }
    }

    // Poll desktop LAN Wireless Patch Server when Fullscreen Patch Receiver is active
    LaunchedEffect(receiverActive) {
        while (receiverActive) {
            val next = withContext(Dispatchers.IO) { session.dispatch("poll_wireless_receiver") }
            onUpdate(next)
            delay(180)
        }
    }

    // Dedicated OLED-safe Fullscreen Wireless Patch Receiver mode (Device Under Test)
    if (receiverActive) {
        FullscreenPatchReceiverOverlay(snap = snap, onExit = {
            sendObj(JSONObject().put("type", "set_wireless_receiver_active").put("active", false))
        })
        return
    }

    val destinations = listOf(
        Triple("spot", snap.str("nav-spot", "Spot"), Icons.Outlined.Colorize),
        Triple("printer", snap.str("nav-printer", "Printer"), Icons.Outlined.Print),
        Triple("scanner", snap.str("nav-scanner", "Scanner"), Icons.Outlined.DocumentScanner),
        Triple("display", snap.str("nav-display", "Display"), Icons.Outlined.Monitor),
        Triple("profiles", snap.str("nav-profiles", "Profiles"), Icons.Outlined.Palette)
    )

    AchromaTheme(effectiveNeutralGray = effectiveNeutral) {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = { Text("Achroma", fontWeight = FontWeight.SemiBold) },
                    actions = {
                        FilterChip(
                            selected = snap.optBoolean("neutral_gray_locked", false),
                            onClick = { send("toggle_neutral_gray_lock") },
                            label = {
                                Text(
                                    if (snap.optBoolean("neutral_gray_locked", false))
                                        snap.str("mode-neutral-gray", "Neutral")
                                    else
                                        snap.str("mode-auto-native", "Auto")
                                )
                            }
                        )
                        TextButton(onClick = { send("toggle_locale") }) {
                            Text(snap.str("locale-switch", "中文 / EN"))
                        }
                        IconButton(onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "instruments")) }) {
                            Icon(Icons.Outlined.Usb, contentDescription = snap.str("nav-instruments", "Instruments"))
                        }
                        IconButton(onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "settings")) }) {
                            Icon(Icons.Outlined.Settings, contentDescription = snap.str("nav-settings", "Settings"))
                        }
                    }
                )
            },
            bottomBar = {
                if (!isTablet) {
                    NavigationBar {
                        destinations.forEach { (id, label, icon) ->
                            NavigationBarItem(
                                selected = route == id,
                                onClick = { sendObj(JSONObject().put("type", "navigate").put("route", id)) },
                                icon = { Icon(icon, contentDescription = label) },
                                label = { Text(label, maxLines = 1) }
                            )
                        }
                    }
                }
            }
        ) { innerPadding ->
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                if (isTablet) {
                    NavigationRail {
                        destinations.forEach { (id, label, icon) ->
                            NavigationRailItem(
                                selected = route == id,
                                onClick = { sendObj(JSONObject().put("type", "navigate").put("route", id)) },
                                icon = { Icon(icon, contentDescription = label) },
                                label = { Text(label, maxLines = 1) }
                            )
                        }
                        NavigationRailItem(
                            selected = route == "instruments",
                            onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "instruments")) },
                            icon = { Icon(Icons.Outlined.Usb, contentDescription = null) },
                            label = { Text(snap.str("nav-instruments", "Instruments"), maxLines = 1) }
                        )
                        NavigationRailItem(
                            selected = route == "settings",
                            onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "settings")) },
                            icon = { Icon(Icons.Outlined.Settings, contentDescription = null) },
                            label = { Text(snap.str("nav-settings", "Settings"), maxLines = 1) }
                        )
                    }
                }

                Column(
                    modifier = Modifier
                        .weight(1f)
                        .verticalScroll(rememberScrollState())
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    val notice = snap.optString("notice", "")
                    if (notice.isNotEmpty() && notice != "null") {
                        ElevatedCard {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(12.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(notice, modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                                TextButton(onClick = { send("clear_notice") }) {
                                    Text(snap.str("action-dismiss", "Dismiss"))
                                }
                            }
                        }
                    }

                    when (route) {
                        "printer" -> PrinterScreen(session, snap, ::send, ::sendObj, onImportColProj, onExportColProj)
                        "scanner" -> ScannerScreen(session, snap, ::send, ::sendObj, onPickTiff, onPickRef)
                        "display" -> DisplayScreen(session, snap, ::send, ::sendObj, onExportHtml, onExportCsv)
                        "profiles" -> ProfilesScreen(session, snap, ::send, onPickProfile, onPickCompareProfile)
                        "instruments" -> InstrumentsScreen(session, snap, ::send, ::sendObj)
                        "settings" -> SettingsScreen(snap, ::send)
                        else -> SpotScreen(session, snap, ::send)
                    }
                }
            }
        }
    }
}

@Composable
private fun FullscreenPatchReceiverOverlay(snap: JSONObject, onExit: () -> Unit) {
    val r = snap.optDouble("wireless_receiver_r", 0.5).toFloat().coerceIn(0f, 1f)
    val g = snap.optDouble("wireless_receiver_g", 0.5).toFloat().coerceIn(0f, 1f)
    val b = snap.optDouble("wireless_receiver_b", 0.5).toFloat().coerceIn(0f, 1f)
    val areaFrac = snap.optDouble("wireless_receiver_scale", 0.12).toFloat().coerceIn(0.04f, 1.0f)
    val sideFrac = sqrt(areaFrac).coerceIn(0.20f, 1.0f)
    val status = snap.optString("wireless_receiver_status", "")

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.Black),
        contentAlignment = Alignment.Center
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth(sideFrac)
                .aspectRatio(1f)
                .background(Color(r, g, b, 1f))
        )
        Row(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(24.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = if (status.isNotEmpty()) status else snap.optString("wireless_receiver_url"),
                color = Color(0xFF666666),
                style = MaterialTheme.typography.labelSmall
            )
            OutlinedButton(onClick = onExit) {
                Text(snap.str("wireless-receiver-exit", "Exit"), color = Color(0xFFAAAAAA))
            }
        }
    }
}

@Composable
private fun SpotScreen(session: AchromaSession, snap: JSONObject, send: (String) -> Unit) {
    val xyz = snap.optJSONArray("spot_xyz")
    val lum = xyz?.optDouble(1, 0.0) ?: 0.0
    val cct = snap.optDouble("spot_cct_k", 6500.0)
    val lux = snap.optDouble("spot_lux", 0.0)
    val de = if (snap.isNull("spot_delta_e_ref")) "—" else String.format("%.2f", snap.optDouble("spot_delta_e_ref", 0.0))

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(snap.str("spot-section-live", "Spot & Spectral Meter"), style = MaterialTheme.typography.titleMedium)
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                MetricColumn(snap.str("spot-luminance", "Luminance"), String.format("%.1f cd/m²", lum))
                MetricColumn(snap.str("spot-cct", "CCT"), String.format("%.0f K", cct))
                MetricColumn("Lux", String.format("%.0f lx", lux))
                MetricColumn(snap.str("spot-de", "ΔE2000"), de)
            }
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("spot_spd", 640f, 180f) },
                modifier = Modifier.fillMaxWidth().height(180.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("spot_simulate_reading") }) {
                    Text(snap.str("spot-action-measure", "Measure"))
                }
                FilledTonalButton(onClick = { send("spot_set_reference") }) {
                    Text(snap.str("spot-action-set-ref", "Set Ref"))
                }
                OutlinedButton(onClick = { send("spot_toggle_ambient") }) {
                    Text(
                        if (snap.optBoolean("spot_ambient_mode"))
                            snap.str("spot-mode-ambient", "Ambient")
                        else
                            snap.str("spot-mode-emissive", "Emissive")
                    )
                }
            }
        }
    }
}

@Composable
private fun DisplayScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onExportHtml: () -> Unit,
    onExportCsv: () -> Unit
) {
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("display-section-device", "Display"), style = MaterialTheme.typography.titleMedium)
            Text(snap.optString("primary_display"), style = MaterialTheme.typography.bodyMedium)
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    if (snap.optBoolean("oled_panel_guard"))
                        snap.str("display-oled-on", "OLED Guard On")
                    else
                        snap.str("display-oled-off", "OLED Guard Off")
                )
                Switch(
                    checked = snap.optBoolean("oled_panel_guard"),
                    onCheckedChange = { send("toggle_oled_guard") }
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("srgb_d65" to "sRGB", "display_p3" to "P3", "soft_proof_d50" to "D50", "native" to "Native").forEach { (id, lbl) ->
                    FilterChip(
                        selected = snap.optString("preset") == id,
                        onClick = { sendObj(JSONObject().put("type", "apply_display_preset").put("preset", id)) },
                        label = { Text(lbl) }
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("low" to "-ql", "medium" to "-qm", "high" to "-qh").forEach { (q, lbl) ->
                    FilterChip(
                        selected = snap.optString("display_quality") == q,
                        onClick = { sendObj(JSONObject().put("type", "set_display_quality").put("quality", q)) },
                        label = { Text(lbl) }
                    )
                }
                OutlinedButton(onClick = { send("generate_ccmx_wizard") }) {
                    Text("CCMX 3×3")
                }
            }
            Text(snap.optString("dispcal_cli"), fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodySmall)
        }
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                String.format(
                    "CIE · %.1f%% sRGB · %.1f%% P3 · ΔE %.2f",
                    snap.optDouble("srgb_coverage_pct"),
                    snap.optDouble("p3_coverage_pct"),
                    snap.optDouble("verify_mean_de")
                ),
                style = MaterialTheme.typography.titleMedium
            )
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("display_cie", 600f, 220f) },
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("delta_e_heatmap", 600f, 100f) },
                modifier = Modifier.fillMaxWidth().height(96.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("history_trend", 600f, 120f) },
                modifier = Modifier.fillMaxWidth().height(116.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("record_calibration_snapshot") }) {
                    Text(snap.str("display-action-record-history", "Record"))
                }
                OutlinedButton(onClick = onExportHtml) { Text("HTML") }
                OutlinedButton(onClick = onExportCsv) { Text("CSV") }
                OutlinedButton(onClick = { send("toggle_cie_mode") }) {
                    Text(if (snap.optBoolean("cie_use_uv_1976")) "u'v'" else "xy")
                }
            }
        }
    }
}

@Composable
private fun PrinterScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onImportColProj: () -> Unit,
    onExportColProj: () -> Unit
) {
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("printer-section-workbench", "Printer Strip Workbench"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("printer_project_name")} · ${snap.optString("printer_paper_size")} · Row ${snap.optString("printer_active_row_label")} (${snap.optInt("printer_completed_rows")}/${snap.optInt("printer_rows_per_page")})",
                style = MaterialTheme.typography.bodyMedium
            )
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("printer_strips", 640f, 200f) },
                modifier = Modifier.fillMaxWidth().height(200.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("printer_simulate_strip_pass") }) {
                    Text(snap.str("printer-action-scan-ok", "Pass"))
                }
                FilledTonalButton(onClick = { send("printer_simulate_strip_speed_error") }) {
                    Text(snap.str("printer-action-scan-err", "Speed Err"))
                }
                OutlinedButton(onClick = { send("printer_calibrate_white_tile") }) {
                    Text(snap.str("printer-action-white-tile", "Tile"))
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("rgb" to "RGB", "cmyk" to "CMYK", "gray" to "Gray").forEach { (sp, lbl) ->
                    FilterChip(
                        selected = snap.optString("printer_color_space").equals(sp, ignoreCase = true),
                        onClick = { sendObj(JSONObject().put("type", "set_printer_color_space").put("space", sp)) },
                        label = { Text(lbl) }
                    )
                }
                listOf("A4", "Letter", "A3").forEach { paper ->
                    FilterChip(
                        selected = snap.optString("printer_paper_size") == paper,
                        onClick = { sendObj(JSONObject().put("type", "set_printer_paper_size").put("paper", paper)) },
                        label = { Text(paper) }
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = onExportColProj) { Text(snap.str("printer-action-save-proj", "Save .colproj")) }
                OutlinedButton(onClick = onImportColProj) { Text(snap.str("printer-action-open-proj", "Open .colproj")) }
            }
        }
    }
}

@Composable
private fun ScannerScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onPickTiff: () -> Unit,
    onPickRef: () -> Unit
) {
    val stageW = 480
    val stageH = 300
    val latestSnap by rememberUpdatedState(snap)
    val latestSendObj by rememberUpdatedState(sendObj)
    val latestSend by rememberUpdatedState(send)
    var activeCorner by remember { mutableStateOf<Int?>(null) }

    val bgBitmap = remember(snap.optString("scanner_image_label"), snap.optDouble("scanner_zoom")) {
        rgbaToImageBitmap(session.scannerRgba(stageW, stageH), stageW, stageH)
    }
    val loupeBitmap = remember(snap.optLong("snapshot_version")) {
        val raw = session.scannerLoupeRgba(140)
        if (raw.isNotEmpty()) rgbaToImageBitmap(raw, 140, 140) else null
    }
    val overlayJson = remember(snap.optLong("snapshot_version")) {
        session.chartJson("scanner_overlay", stageW.toFloat(), stageH.toFloat())
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("scanner-section-target", "Scanner 16-bit Workbench"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("scanner_image_label")} · ${snap.optInt("scanner_image_width")}×${snap.optInt("scanner_image_height")} ${snap.optInt("scanner_image_bpp")}-bit · ${snap.optString("scanner_target_cht")} · Zoom ${(snap.optDouble("scanner_zoom", 1.0) * 100).toInt()}%",
                style = MaterialTheme.typography.bodySmall
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onPickTiff) { Text(snap.str("scanner-action-import-tiff", "Import TIFF")) }
                OutlinedButton(onClick = onPickRef) { Text(snap.str("scanner-action-import-ref", "Ref")) }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "scanner_zoom_by").put("factor", 1.25)) }) {
                    Text(snap.str("scanner-zoom-in", "Zoom +"))
                }
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "scanner_zoom_by").put("factor", 0.8)) }) {
                    Text(snap.str("scanner-zoom-out", "Zoom -"))
                }
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "adjust_scanner_shrink").put("delta", -0.05)) }) {
                    Text(snap.str("scanner-margin-down", "-5%"))
                }
                OutlinedButton(onClick = { send("scanner_reset_view") }) {
                    Text(snap.str("scanner-action-reset-view", "Reset"))
                }
            }

            // Use pointerInput(Unit) + rememberUpdatedState so gesture NEVER cancels on state updates
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(240.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .pointerInput(Unit) {
                        detectDragGestures(
                            onDragStart = { startOffset ->
                                val s = latestSnap
                                val zoom = s.optDouble("scanner_zoom", 1.0).toFloat().coerceAtLeast(1f)
                                val span = (1f / zoom).coerceIn(0.15f, 1f)
                                val u0 = 0.5f - span * 0.5f
                                val v0 = 0.5f - span * 0.5f
                                val u = (u0 + (startOffset.x / size.width) * span).coerceIn(0f, 1f)
                                val v = (v0 + (startOffset.y / size.height) * span).coerceIn(0f, 1f)
                                val corners = s.optJSONArray("scanner_corners_norm")
                                var best = 0
                                var bestD = Float.MAX_VALUE
                                if (corners != null) {
                                    for (i in 0 until corners.length()) {
                                        val pt = corners.getJSONArray(i)
                                        val d = hypot(pt.getDouble(0).toFloat() - u, pt.getDouble(1).toFloat() - v)
                                        if (d < bestD) { bestD = d; best = i }
                                    }
                                }
                                activeCorner = best
                            },
                            onDragEnd = {
                                activeCorner = null
                                latestSend("scanner_end_drag")
                            },
                            onDragCancel = {
                                activeCorner = null
                                latestSend("scanner_end_drag")
                            }
                        ) { change, _ ->
                            val idx = activeCorner ?: return@detectDragGestures
                            val s = latestSnap
                            val zoom = s.optDouble("scanner_zoom", 1.0).toFloat().coerceAtLeast(1f)
                            val span = (1f / zoom).coerceIn(0.15f, 1f)
                            val u0 = 0.5f - span * 0.5f
                            val v0 = 0.5f - span * 0.5f
                            val u = (u0 + (change.position.x / size.width) * span).coerceIn(0f, 1f)
                            val v = (v0 + (change.position.y / size.height) * span).coerceIn(0f, 1f)
                            latestSendObj(
                                JSONObject()
                                    .put("type", "scanner_move_corner")
                                    .put("index", idx)
                                    .put("u", u)
                                    .put("v", v)
                                    .put("dragging", true)
                            )
                        }
                    }
            ) {
                bgBitmap?.let {
                    Image(bitmap = it, contentDescription = null, modifier = Modifier.fillMaxSize(), contentScale = ContentScale.FillBounds)
                }
                DrawListCanvas(drawListJson = overlayJson, modifier = Modifier.fillMaxSize())
            }

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                listOf("TL", "TR", "BR", "BL").forEachIndexed { idx, lbl ->
                    FilterChip(
                        selected = !snap.isNull("scanner_active_corner") && snap.optInt("scanner_active_corner") == idx,
                        onClick = { sendObj(JSONObject().put("type", "scanner_select_corner").put("index", idx)) },
                        label = { Text(lbl) }
                    )
                }
                loupeBitmap?.let {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(snap.str("scanner-loupe-label", "2.5x Loupe"), style = MaterialTheme.typography.labelSmall)
                        Image(bitmap = it, contentDescription = null, modifier = Modifier.size(84.dp).clip(RoundedCornerShape(8.dp)))
                    }
                }
            }
        }
    }
}

@Composable
private fun ProfilesScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    onPickProfile: () -> Unit,
    onPickCompareProfile: () -> Unit
) {
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("profiles-section-inspector", "ICC Inspector"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("profile_selected_label")} · ${snap.optString("profile_class")}/${snap.optString("profile_color_space")} · ${snap.optInt("profile_size_bytes")} B",
                style = MaterialTheme.typography.bodySmall
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onPickProfile) { Text(snap.str("profiles-action-import", "Import ICC")) }
                OutlinedButton(onClick = onPickCompareProfile) { Text(snap.str("profiles-action-import-compare", "2nd ICC")) }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilledTonalButton(onClick = { send("set_compare_builtin_p3") }) { Text("P3") }
                FilledTonalButton(onClick = { send("set_compare_builtin_srgb") }) { Text("sRGB") }
                OutlinedButton(onClick = { send("clear_compare_profile") }) { Text(snap.str("profiles-action-clear-compare", "Clear")) }
            }
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("profile_dual_cie", 600f, 220f) },
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snap) { session.chartJson("profile_trc", 600f, 180f) },
                modifier = Modifier.fillMaxWidth().height(170.dp)
            )
        }
    }
}

@Composable
private fun InstrumentsScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit
) {
    val wirelessOn = snap.optBoolean("wireless_running", false)
    var receiverUrl by remember(snap.optString("wireless_receiver_url")) {
        mutableStateOf(snap.optString("wireless_receiver_url", ""))
    }

    // 1. Fullscreen Wireless Patch Receiver (Android as Device Under Test)
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("instruments-section-receiver", "Fullscreen Patch Receiver"), style = MaterialTheme.typography.titleMedium)
            Text(snap.str("wireless-receiver-hint", "Enter desktop server URL"), style = MaterialTheme.typography.bodySmall)
            OutlinedTextField(
                value = receiverUrl,
                onValueChange = { receiverUrl = it },
                singleLine = true,
                placeholder = { Text("http://192.168.1.10:8088") },
                modifier = Modifier.fillMaxWidth()
            )
            Button(
                onClick = {
                    sendObj(JSONObject().put("type", "set_wireless_receiver_url").put("url", receiverUrl))
                    sendObj(JSONObject().put("type", "set_wireless_receiver_active").put("active", true))
                },
                enabled = receiverUrl.isNotBlank()
            ) {
                Text(snap.str("wireless-receiver-enter", "Enter Fullscreen Patch"))
            }
        }
    }

    // 2. Wireless LAN Patch Server + Native Canvas QR Code
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("instruments-section-wireless", "Wireless Patch Server"), style = MaterialTheme.typography.titleMedium)
            Text(
                if (wirelessOn) "${snap.optString("wireless_lan_url")} · Seq #${snap.optLong("wireless_sequence")}"
                else snap.str("wireless-stopped", "Stopped"),
                style = MaterialTheme.typography.bodySmall
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send(if (wirelessOn) "stop_wireless_server" else "start_wireless_server") }) {
                    Text(if (wirelessOn) snap.str("wireless-stop", "Stop") else snap.str("wireless-start", "Start"))
                }
                if (wirelessOn) {
                    FilledTonalButton(onClick = {
                        sendObj(JSONObject().put("type", "set_wireless_patch_color").put("r", 1.0).put("g", 1.0).put("b", 1.0))
                    }) { Text(snap.str("wireless-patch-white", "White")) }
                    FilledTonalButton(onClick = {
                        sendObj(JSONObject().put("type", "set_wireless_patch_color").put("r", 0.5).put("g", 0.5).put("b", 0.5))
                    }) { Text(snap.str("wireless-patch-gray", "50%")) }
                }
            }
            if (wirelessOn) {
                DrawListCanvas(
                    drawListJson = remember(snap.optString("wireless_lan_url")) {
                        session.chartJson("wireless_qr", 180f, 180f)
                    },
                    modifier = Modifier.size(180.dp)
                )
            }
        }
    }

    // 3. Connected USB OTG Instrument
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(snap.str("instruments-section-usb", "USB OTG"), style = MaterialTheme.typography.titleMedium)
            val inst = snap.optString("connected_instrument", "")
            Text(
                if (inst.isNotEmpty() && inst != "null") inst else snap.str("instruments-usb-empty", "No USB instrument"),
                style = MaterialTheme.typography.bodySmall
            )
            OutlinedButton(onClick = { send("rescan_environment") }) {
                Text(snap.str("action-rescan", "Rescan"))
            }
        }
    }
}

@Composable
private fun SettingsScreen(snap: JSONObject, send: (String) -> Unit) {
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(snap.str("settings-section-general", "Settings"), style = MaterialTheme.typography.titleMedium)
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(snap.str("mode-neutral-gray", "Lock Neutral Gray"))
                Switch(
                    checked = snap.optBoolean("neutral_gray_locked", false),
                    onCheckedChange = { send("toggle_neutral_gray_lock") }
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    if (snap.optBoolean("oled_panel_guard"))
                        snap.str("display-oled-on", "OLED Guard On")
                    else
                        snap.str("display-oled-off", "OLED Guard Off")
                )
                Switch(
                    checked = snap.optBoolean("oled_panel_guard", false),
                    onCheckedChange = { send("toggle_oled_guard") }
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("toggle_locale") }) {
                    Text(snap.str("locale-switch", "中文 / EN"))
                }
                FilledTonalButton(onClick = { send("save_default_targets") }) {
                    Text(snap.str("settings-tab-targets", "Save Defaults"))
                }
                OutlinedButton(onClick = { send("reset_config_to_defaults") }) {
                    Text(snap.str("action-reset-defaults", "Reset"))
                }
            }
            Text(snap.optString("config_data_dir"), style = MaterialTheme.typography.labelSmall)
        }
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(snap.str("app-version", "Achroma v1.0.0"), style = MaterialTheme.typography.titleMedium)
            Text(snap.str("settings-about-body", ""), style = MaterialTheme.typography.bodySmall)
        }
    }
}

@Composable
private fun MetricColumn(label: String, value: String) {
    Column {
        Text(label, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        Text(value, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
    }
}

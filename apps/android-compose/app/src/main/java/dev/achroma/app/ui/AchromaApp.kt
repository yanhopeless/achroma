package dev.achroma.app.ui

import androidx.compose.foundation.Image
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
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.achroma.app.core.AchromaSession
import dev.achroma.app.core.str
import org.json.JSONObject
import kotlin.math.hypot

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AchromaApp(
    session: AchromaSession,
    snap: JSONObject,
    onUpdate: (JSONObject) -> Unit,
    onPickTiff: () -> Unit,
    onPickProfile: () -> Unit
) {
    val effectiveNeutral = snap.optBoolean("effective_neutral_gray", false)
    val route = snap.optString("route", "spot")
    val isTablet = LocalConfiguration.current.screenWidthDp >= 600

    fun send(type: String) = onUpdate(session.dispatch(type))
    fun sendObj(obj: JSONObject) = onUpdate(session.dispatch(obj))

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
                        Spacer(Modifier.width(6.dp))
                        TextButton(onClick = { send("toggle_locale") }) {
                            Text(snap.str("locale-switch", "EN / 中文"))
                        }
                        IconButton(onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "instruments")) }) {
                            Icon(Icons.Outlined.Usb, contentDescription = snap.str("nav-instruments", "Instruments"))
                        }
                    }
                )
            },
            bottomBar = {
                if (!isTablet) {
                    NavigationBar {
                        destinations.take(4).forEach { (id, label, icon) ->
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
                                TextButton(onClick = { send("clear_notice") }) { Text("OK") }
                            }
                        }
                    }

                    when (route) {
                        "printer" -> PrinterScreen(session, snap, ::send, ::sendObj)
                        "scanner" -> ScannerScreen(session, snap, ::send, ::sendObj, onPickTiff)
                        "display" -> DisplayScreen(session, snap, ::send, ::sendObj)
                        "profiles" -> ProfilesScreen(session, snap, ::send, onPickProfile)
                        "instruments" -> InstrumentsScreen(snap, ::send, ::sendObj)
                        else -> SpotScreen(session, snap, ::send)
                    }
                }
            }
        }
    }
}

@Composable
private fun SpotScreen(session: AchromaSession, snap: JSONObject, send: (String) -> Unit) {
    val xyz = snap.optJSONArray("spot_xyz")
    val lum = xyz?.optDouble(1, 0.0) ?: 0.0
    val cct = snap.optDouble("spot_cct_k", 6500.0)
    val de = if (snap.isNull("spot_delta_e_ref")) "—" else String.format("%.2f", snap.optDouble("spot_delta_e_ref", 0.0))

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(snap.str("spot-section-live", "Spot & Spectral Meter"), style = MaterialTheme.typography.titleMedium)
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                MetricColumn("Luminance", String.format("%.1f cd/m²", lum))
                MetricColumn("CCT", String.format("%.0f K", cct))
                MetricColumn("ΔE2000", de)
            }
            DrawListCanvas(
                drawListJson = session.chartJson("spot_spd", 640f, 180f),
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
    sendObj: (JSONObject) -> Unit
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
                listOf("srgb_d65" to "sRGB", "display_p3" to "P3", "soft_proof_d50" to "D50").forEach { (id, lbl) ->
                    FilterChip(
                        selected = snap.optString("preset") == id,
                        onClick = { sendObj(JSONObject().put("type", "apply_display_preset").put("preset", id)) },
                        label = { Text(lbl) }
                    )
                }
            }
            Text(snap.optString("dispcal_cli"), fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodySmall)
        }
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                String.format(
                    "CIE Gamut · %.1f%% sRGB · %.1f%% P3",
                    snap.optDouble("srgb_coverage_pct"),
                    snap.optDouble("p3_coverage_pct")
                ),
                style = MaterialTheme.typography.titleMedium
            )
            DrawListCanvas(
                drawListJson = session.chartJson("display_cie", 600f, 220f),
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = session.chartJson("delta_e_heatmap", 600f, 100f),
                modifier = Modifier.fillMaxWidth().height(96.dp)
            )
            DrawListCanvas(
                drawListJson = session.chartJson("history_trend", 600f, 120f),
                modifier = Modifier.fillMaxWidth().height(116.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("record_calibration_snapshot") }) {
                    Text(snap.str("display-action-record-history", "Record"))
                }
                OutlinedButton(onClick = { send("toggle_cie_mode") }) {
                    Text(if (snap.optBoolean("cie_use_uv_1976")) "CIE 1976 u'v'" else "CIE 1931 xy")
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
    sendObj: (JSONObject) -> Unit
) {
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("printer-section-strips", "Printer Strip Workbench"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("printer_project_name")} · Row ${snap.optString("printer_active_row_label")} (${snap.optInt("printer_completed_rows")}/${snap.optInt("printer_rows_per_page")})",
                style = MaterialTheme.typography.bodyMedium
            )
            DrawListCanvas(
                drawListJson = session.chartJson("printer_strips", 640f, 200f),
                modifier = Modifier.fillMaxWidth().height(200.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("printer_simulate_strip_pass") }) {
                    Text(snap.str("printer-action-next-row", "Next Strip"))
                }
                FilledTonalButton(onClick = { send("printer_simulate_strip_speed_error") }) {
                    Text(snap.str("printer-action-sim-speed-err", "Speed Err"))
                }
                OutlinedButton(onClick = { send("printer_calibrate_white_tile") }) {
                    Text("Tile")
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("rgb" to "RGB", "cmyk" to "CMYK").forEach { (sp, lbl) ->
                    FilterChip(
                        selected = snap.optString("printer_color_space").equals(sp, ignoreCase = true),
                        onClick = { sendObj(JSONObject().put("type", "set_printer_color_space").put("space", sp)) },
                        label = { Text(lbl) }
                    )
                }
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
    onPickTiff: () -> Unit
) {
    val stageW = 480
    val stageH = 300
    val bgBitmap = remember(snap) { rgbaToImageBitmap(session.scannerRgba(stageW, stageH), stageW, stageH) }
    val loupeBitmap = remember(snap) {
        val raw = session.scannerLoupeRgba(140)
        if (raw.isNotEmpty()) rgbaToImageBitmap(raw, 140, 140) else null
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("scanner-section-target", "Scanner 16-bit Workbench"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("scanner_image_label")} · ${snap.optInt("scanner_image_width")}×${snap.optInt("scanner_image_height")} ${snap.optInt("scanner_image_bpp")}-bit · ${snap.optString("scanner_target_cht")}",
                style = MaterialTheme.typography.bodySmall
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onPickTiff) { Text(snap.str("scanner-action-import-tiff", "Import TIFF")) }
                OutlinedButton(onClick = { send("scanner_reset_view") }) { Text(snap.str("scanner-action-reset-view", "Reset")) }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(240.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .pointerInput(snap) {
                        detectDragGestures(
                            onDragEnd = { send("scanner_end_drag") }
                        ) { change, _ ->
                            val u = (change.position.x / size.width).coerceIn(0f, 1f)
                            val v = (change.position.y / size.height).coerceIn(0f, 1f)
                            val corners = snap.optJSONArray("scanner_corners_norm")
                            var best = 0
                            var bestD = Float.MAX_VALUE
                            if (corners != null) {
                                for (i in 0 until corners.length()) {
                                    val pt = corners.getJSONArray(i)
                                    val d = hypot(pt.getDouble(0).toFloat() - u, pt.getDouble(1).toFloat() - v)
                                    if (d < bestD) { bestD = d; best = i }
                                }
                            }
                            sendObj(
                                JSONObject()
                                    .put("type", "scanner_move_corner")
                                    .put("index", best)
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
                DrawListCanvas(
                    drawListJson = session.chartJson("scanner_overlay", stageW.toFloat(), stageH.toFloat()),
                    modifier = Modifier.fillMaxSize()
                )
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
                    Image(bitmap = it, contentDescription = "2.5x Loupe", modifier = Modifier.size(84.dp).clip(RoundedCornerShape(8.dp)))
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
    onPickProfile: () -> Unit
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
                FilledTonalButton(onClick = { send("set_compare_builtin_p3") }) { Text("P3") }
                FilledTonalButton(onClick = { send("set_compare_builtin_srgb") }) { Text("sRGB") }
            }
            DrawListCanvas(
                drawListJson = session.chartJson("profile_dual_cie", 600f, 220f),
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = session.chartJson("profile_trc", 600f, 180f),
                modifier = Modifier.fillMaxWidth().height(170.dp)
            )
        }
    }
}

@Composable
private fun InstrumentsScreen(snap: JSONObject, send: (String) -> Unit, sendObj: (JSONObject) -> Unit) {
    val wirelessOn = snap.optBoolean("wireless_running", false)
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
                    }) { Text("White") }
                    FilledTonalButton(onClick = {
                        sendObj(JSONObject().put("type", "set_wireless_patch_color").put("r", 0.5).put("g", 0.5).put("b", 0.5))
                    }) { Text("50%") }
                }
            }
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

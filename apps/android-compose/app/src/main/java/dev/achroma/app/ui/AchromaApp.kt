package dev.achroma.app.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.isSystemInDarkTheme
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
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.hypot
import kotlin.math.sqrt

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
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
    onExportCsv: () -> Unit,
    onExportCubeLut: () -> Unit
) {
    val themeMode = snap.optString("theme_mode", "system")
    val systemDark = isSystemInDarkTheme()
    val route = snap.optString("route", "spot")
    val isTablet = LocalConfiguration.current.screenWidthDp >= 600
    val liveJob = snap.optBoolean("live_job_running", false)
    val installing = snap.optBoolean("installing_argyll", false)
    val receiverActive = snap.optBoolean("wireless_receiver_active", false)
    val spotContinuous = snap.optBoolean("spot_continuous_mode", false)
    var themeMenuOpen by remember { mutableStateOf(false) }

    fun send(type: String) = onUpdate(session.dispatch(type))
    fun sendObj(obj: JSONObject) = onUpdate(session.dispatch(obj))

    // Sync Android OS dark mode to Rust charts when themeMode == "system"
    LaunchedEffect(systemDark, themeMode) {
        if (themeMode == "system" && snap.optBoolean("chart_dark_mode", false) != systemDark) {
            sendObj(JSONObject().put("type", "set_system_dark_mode").put("dark", systemDark))
        }
    }

    // Poll background PTY job or archive installer
    LaunchedEffect(liveJob, installing) {
        var lastVer = snap.optLong("snapshot_version", 0)
        while (liveJob || installing) {
            delay(180)
            val next = withContext(Dispatchers.IO) { session.pollJob() }
            val nextVer = next.optLong("snapshot_version", 0)
            if (nextVer != lastVer) {
                lastVer = nextVer
                onUpdate(next)
            }
        }
    }

    // Continuous spot polling
    LaunchedEffect(spotContinuous, route) {
        while (spotContinuous && route == "spot") {
            delay(1000)
            onUpdate(session.dispatch("spot_simulate_reading"))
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

    val themeLabels = listOf(
        "system" to snap.str("theme-system", "System"),
        "light" to snap.str("theme-light", "Light"),
        "dark" to snap.str("theme-dark", "Dark"),
        "neutral_gray" to snap.str("theme-neutral-gray", "Neutral Gray")
    )

    AchromaTheme(themeMode = themeMode) {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = { Text("Achroma", fontWeight = FontWeight.SemiBold) },
                    actions = {
                        Box {
                            IconButton(onClick = { themeMenuOpen = true }) {
                                Icon(Icons.Outlined.Contrast, contentDescription = snap.str("theme-label", "Appearance"))
                            }
                            DropdownMenu(expanded = themeMenuOpen, onDismissRequest = { themeMenuOpen = false }) {
                                themeLabels.forEach { (slug, label) ->
                                    DropdownMenuItem(
                                        text = {
                                            Text(
                                                if (themeMode == slug) "✓ $label" else label,
                                                fontWeight = if (themeMode == slug) FontWeight.SemiBold else FontWeight.Normal
                                            )
                                        },
                                        onClick = {
                                            themeMenuOpen = false
                                            sendObj(JSONObject().put("type", "set_theme_mode").put("mode", slug))
                                        }
                                    )
                                }
                            }
                        }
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
                            icon = { Icon(Icons.Outlined.Usb, contentDescription = snap.str("nav-instruments", "Instruments")) },
                            label = { Text(snap.str("nav-instruments", "Instruments"), maxLines = 1) }
                        )
                        NavigationRailItem(
                            selected = route == "settings",
                            onClick = { sendObj(JSONObject().put("type", "navigate").put("route", "settings")) },
                            icon = { Icon(Icons.Outlined.Settings, contentDescription = snap.str("nav-settings", "Settings")) },
                            label = { Text(snap.str("nav-settings", "Settings"), maxLines = 1) }
                        )
                    }
                }

                Column(
                    modifier = Modifier
                        .weight(1f)
                        .imePadding()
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
                        "profiles" -> ProfilesScreen(session, snap, ::send, ::sendObj, onPickProfile, onPickCompareProfile, onExportCubeLut)
                        "instruments" -> InstrumentsScreen(session, snap, ::send, ::sendObj)
                        "settings" -> SettingsScreen(snap, ::send, ::sendObj, themeLabels)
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
                .navigationBarsPadding()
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

private fun jsonRgbColor(arr: JSONArray?): Color {
    if (arr == null || arr.length() < 3) return Color(0xFF404040)
    return Color(arr.optInt(0, 128), arr.optInt(1, 128), arr.optInt(2, 128), 255)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun SpotScreen(session: AchromaSession, snap: JSONObject, send: (String) -> Unit) {
    val xyz = snap.optJSONArray("spot_xyz")
    val xy = snap.optJSONArray("spot_xy")
    val uv = snap.optJSONArray("spot_uv")
    val lum = xyz?.optDouble(1, 0.0) ?: 0.0
    val cct = snap.optDouble("spot_cct_k", 6500.0)
    val lux = snap.optDouble("spot_lux", 0.0)
    val criRa = snap.optDouble("spot_cri_ra", 95.0)
    val criR9 = snap.optDouble("spot_cri_r9", 80.0)
    val recNits = snap.optDouble("spot_recommended_nits", 120.0).toInt()
    val de = if (snap.isNull("spot_delta_e_ref")) "—" else String.format("%.2f", snap.optDouble("spot_delta_e_ref", 0.0))

    val measColor = jsonRgbColor(snap.optJSONArray("spot_swatch_rgb"))
    val hasRef = !snap.isNull("spot_ref_swatch_rgb") && snap.optJSONArray("spot_ref_swatch_rgb") != null
    val refColor = if (hasRef) jsonRgbColor(snap.optJSONArray("spot_ref_swatch_rgb")) else Color(0xFF36363A)

    // Localized neutral surround ONLY for visual color swatch comparison
    Surface(
        color = Color(0xFF1E1E1E),
        contentColor = Color(0xFFEAEAEA),
        shape = RoundedCornerShape(14.dp),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(modifier = Modifier.fillMaxWidth().height(88.dp).clip(RoundedCornerShape(10.dp))) {
                val mArr = snap.optJSONArray("spot_swatch_rgb")
                val mHex = if (mArr != null && mArr.length() >= 3)
                    String.format("#%02X%02X%02X", mArr.optInt(0), mArr.optInt(1), mArr.optInt(2))
                else ""
                val rArr = snap.optJSONArray("spot_ref_swatch_rgb")
                val rHex = if (hasRef && rArr != null && rArr.length() >= 3)
                    String.format("#%02X%02X%02X", rArr.optInt(0), rArr.optInt(1), rArr.optInt(2))
                else ""
                Box(modifier = Modifier.weight(1f).fillMaxHeight().background(measColor).padding(8.dp)) {
                    Surface(
                        color = Color(0xB80F1218),
                        shape = RoundedCornerShape(6.dp),
                        modifier = Modifier.align(Alignment.BottomStart)
                    ) {
                        Text(
                            "${snap.str("spot-swatch-measured", "Measured")} $mHex".trim(),
                            color = Color.White,
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.padding(horizontal = 6.dp, vertical = 3.dp)
                        )
                    }
                }
                Spacer(modifier = Modifier.width(2.dp))
                Box(modifier = Modifier.weight(1f).fillMaxHeight().background(refColor).padding(8.dp)) {
                    Surface(
                        color = Color(0xB80F1218),
                        shape = RoundedCornerShape(6.dp),
                        modifier = Modifier.align(Alignment.BottomStart)
                    ) {
                        Text(
                            if (hasRef) "${snap.str("spot-swatch-reference", "Reference")} $rHex".trim()
                            else snap.str("spot-no-ref", "No Ref"),
                            color = Color.White,
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.padding(horizontal = 6.dp, vertical = 3.dp)
                        )
                    }
                }
            }
            Text(
                String.format(
                    "xy %.4f, %.4f · u'v' %.4f, %.4f · Ra %.1f / R9 %.0f",
                    xy?.optDouble(0, 0.3127) ?: 0.3127,
                    xy?.optDouble(1, 0.3290) ?: 0.3290,
                    uv?.optDouble(0, 0.1978) ?: 0.1978,
                    uv?.optDouble(1, 0.4683) ?: 0.4683,
                    criRa,
                    criR9
                ),
                style = MaterialTheme.typography.bodySmall,
                color = Color(0xFFDCDCDC)
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    "${snap.str("spot-ambient-advice", "Recommended")}: $recNits cd/m²",
                    style = MaterialTheme.typography.labelMedium,
                    color = Color(0xFFCCCCCC)
                )
                FilledTonalButton(onClick = { send("apply_recommended_luminance") }) {
                    Text(snap.str("spot-apply-recommended", "Apply"))
                }
            }
        }
    }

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
                drawListJson = remember(snap.optLong("snapshot_version")) { session.chartJson("spot_spd", 640f, 190f) },
                modifier = Modifier.fillMaxWidth().height(190.dp)
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { send("spot_simulate_reading") }) {
                    Text(snap.str("spot-action-measure", "Measure"))
                }
                FilledTonalButton(onClick = { send("spot_set_reference") }) {
                    Text(snap.str("spot-action-set-ref", "Set Ref"))
                }
                val isAmb = snap.optBoolean("spot_ambient_mode")
                FilterChip(
                    selected = !isAmb,
                    onClick = { if (isAmb) send("spot_toggle_ambient") },
                    label = { Text(snap.str("spot-mode-emissive", "Display")) }
                )
                FilterChip(
                    selected = isAmb,
                    onClick = { if (!isAmb) send("spot_toggle_ambient") },
                    label = { Text(snap.str("spot-mode-ambient", "Ambient")) }
                )
                FilterChip(
                    selected = snap.optBoolean("spot_continuous_mode", false),
                    onClick = { send("spot_toggle_continuous") },
                    label = { Text(snap.str("spot-continuous", "Continuous")) }
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DisplayScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onExportHtml: () -> Unit,
    onExportCsv: () -> Unit
) {
    val subtab = snap.optString("display_subtab", "calibrate")
    val latestSnap by rememberUpdatedState(snap)
    val latestSendObj by rememberUpdatedState(sendObj)

    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        FilterChip(
            selected = subtab != "uniformity",
            onClick = { sendObj(JSONObject().put("type", "set_display_subtab").put("tab", "calibrate")) },
            label = { Text(snap.str("display-subtab-calibrate", "Calibrate & Verify")) }
        )
        FilterChip(
            selected = subtab == "uniformity",
            onClick = { sendObj(JSONObject().put("type", "set_display_subtab").put("tab", "uniformity")) },
            label = { Text(snap.str("display-subtab-uniformity", "Uniformity Test")) }
        )
    }

    if (subtab == "uniformity") {
        val uSide = snap.optInt("uniformity_side", 3)
        val selR = snap.optInt("uniformity_selected_row", 1)
        val selC = snap.optInt("uniformity_selected_col", 1)
        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(snap.str("uniformity-title", "Display Uniformity"), style = MaterialTheme.typography.titleMedium)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(
                        selected = uSide == 3,
                        onClick = { sendObj(JSONObject().put("type", "set_uniformity_grid_size").put("side", 3)) },
                        label = { Text(snap.str("uniformity-grid-9", "3×3 (9-pt)")) }
                    )
                    FilterChip(
                        selected = uSide == 5,
                        onClick = { sendObj(JSONObject().put("type", "set_uniformity_grid_size").put("side", 5)) },
                        label = { Text(snap.str("uniformity-grid-25", "5×5 (25-pt)")) }
                    )
                }
                Text(
                    String.format(
                        "Max ΔLum %.1f%% · Max ΔE %.2f · %s",
                        snap.optDouble("uniformity_max_lum_delta_pct", 0.0),
                        snap.optDouble("uniformity_max_de", 0.0),
                        snap.optString("uniformity_status", "—")
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    fontWeight = FontWeight.SemiBold
                )
                DrawListCanvas(
                    drawListJson = remember(snap.optLong("snapshot_version")) { session.chartJson("display_uniformity", 560f, 300f) },
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(270.dp)
                        .pointerInput(Unit) {
                            detectTapGestures { offset ->
                                val side = latestSnap.optInt("uniformity_side", 3).coerceAtLeast(3)
                                val col = ((offset.x / size.width) * side).toInt().coerceIn(0, side - 1)
                                val row = ((offset.y / size.height) * side).toInt().coerceIn(0, side - 1)
                                latestSendObj(JSONObject().put("type", "uniformity_select_cell").put("row", row).put("col", col))
                            }
                        }
                )
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = { send("uniformity_measure_cell") }) {
                        Text("${snap.str("uniformity-measure-cell", "Measure")} (${selR + 1},${selC + 1})")
                    }
                    FilledTonalButton(onClick = { send("uniformity_populate_demo") }) {
                        Text(snap.str("uniformity-measure-demo", "Demo"))
                    }
                    OutlinedButton(onClick = { send("uniformity_reset") }) {
                        Text(snap.str("uniformity-reset", "Reset"))
                    }
                }
            }
        }
        return
    }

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
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf("srgb_d65" to "sRGB", "display_p3" to "P3", "soft_proof_d50" to "D50", "native" to snap.str("curve-native", "Native")).forEach { (id, lbl) ->
                    FilterChip(
                        selected = snap.optString("preset") == id,
                        onClick = { sendObj(JSONObject().put("type", "apply_display_preset").put("preset", id)) },
                        label = { Text(lbl) }
                    )
                }
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf(
                    "low" to snap.str("display-quality-low", "Fast"),
                    "medium" to snap.str("display-quality-medium", "Standard"),
                    "high" to snap.str("display-quality-high", "High")
                ).forEach { (q, lbl) ->
                    FilterChip(
                        selected = snap.optString("display_quality") == q,
                        onClick = { sendObj(JSONObject().put("type", "set_display_quality").put("quality", q)) },
                        label = { Text(lbl) }
                    )
                }
                OutlinedButton(onClick = { send("generate_ccmx_wizard") }) {
                    Text(snap.str("display-ccmx-wizard", "Build CCMX"))
                }
            }
        }
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            val snapVer = snap.optLong("snapshot_version")
            Text(
                String.format(
                    "CIE · %.0f%% / %.0f%% · ΔE %s",
                    snap.optDouble("srgb_coverage_pct"),
                    snap.optDouble("p3_coverage_pct"),
                    if (snap.optString("verify_worst_patch").isEmpty()) snap.str("verify-pending", "Pending")
                    else String.format("%.2f", snap.optDouble("verify_mean_de"))
                ),
                style = MaterialTheme.typography.titleMedium
            )
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("display_cie", 600f, 220f) },
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("display_trc", 600f, 180f) },
                modifier = Modifier.fillMaxWidth().height(170.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("delta_e_heatmap", 600f, 108f) },
                modifier = Modifier.fillMaxWidth().height(104.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("history_trend", 600f, 130f) },
                modifier = Modifier.fillMaxWidth().height(126.dp)
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Button(onClick = { send("record_calibration_snapshot") }) {
                    Text(snap.str("display-action-record-history", "Record"))
                }
                OutlinedButton(onClick = onExportHtml) { Text("HTML") }
                OutlinedButton(onClick = onExportCsv) { Text("CSV") }
                val isUv = snap.optBoolean("cie_use_uv_1976")
                FilterChip(
                    selected = !isUv,
                    onClick = { if (isUv) send("toggle_cie_mode") },
                    label = { Text("xy") }
                )
                FilterChip(
                    selected = isUv,
                    onClick = { if (!isUv) send("toggle_cie_mode") },
                    label = { Text("u'v'") }
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PrinterScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onImportColProj: () -> Unit,
    onExportColProj: () -> Unit
) {
    val latestSnap by rememberUpdatedState(snap)
    val latestSendObj by rememberUpdatedState(sendObj)

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("printer-section-workbench", "Printer Strip Workbench"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("printer_project_name")} · ${snap.optString("printer_paper_size")} · Row ${snap.optString("printer_active_row_label")} (${snap.optInt("printer_completed_rows")}/${snap.optInt("printer_rows_per_page")})",
                style = MaterialTheme.typography.bodyMedium
            )
            Text(snap.str("printer-rescan-row-hint", "Tap any row to rescan"), style = MaterialTheme.typography.labelSmall)
            DrawListCanvas(
                drawListJson = remember(snap.optLong("snapshot_version")) { session.chartJson("printer_strips", 640f, 210f) },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(210.dp)
                    .pointerInput(Unit) {
                        detectTapGestures { offset ->
                            val rows = latestSnap.optInt("printer_rows_per_page", 1).coerceAtLeast(1)
                            val padPx = 10.dp.toPx()
                            val usableH = (size.height - padPx * 2f).coerceAtLeast(1f)
                            val frac = ((offset.y - padPx) / usableH).coerceIn(0f, 0.999f)
                            val rowIdx = (frac * rows).toInt()
                            latestSendObj(JSONObject().put("type", "printer_select_row_for_rescan").put("row", rowIdx))
                        }
                    }
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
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
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf("rgb" to "RGB", "cmyk" to "CMYK", "grayscale" to snap.str("color-space-gray", "Grayscale")).forEach { (sp, lbl) ->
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
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedButton(onClick = onExportColProj) { Text(snap.str("printer-action-save-proj", "Save .colproj")) }
                OutlinedButton(onClick = onImportColProj) { Text(snap.str("printer-action-open-proj", "Open .colproj")) }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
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

    val bgBitmap = remember(snap.optLong("snapshot_version")) {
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
            val clippedPx = snap.optLong("scanner_clipped_pixels", 0L)
            Text(
                if (clippedPx > 0L) "${snap.str("scanner-clip-banner", "Highlight clipping")} ($clippedPx px)"
                else snap.str("scanner-input-ok", "16-bit Linear · No Clipping"),
                style = MaterialTheme.typography.labelSmall,
                color = if (clippedPx > 0L) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Button(onClick = onPickTiff) { Text(snap.str("scanner-action-import-tiff", "Import TIFF")) }
                OutlinedButton(onClick = onPickRef) { Text(snap.str("scanner-action-import-ref", "Ref")) }
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                val curTarget = snap.optString("scanner_target_kind", "It872Reflective")
                listOf(
                    "it8_7_2" to ("It872Reflective" to "IT8.7/2"),
                    "it8_7_1" to ("It871Transmissive" to "IT8.7/1"),
                    "cc24" to ("ColorChecker24" to "CC 24"),
                    "ccsg" to ("ColorCheckerSg" to "CC SG")
                ).forEach { (code, pair) ->
                    FilterChip(
                        selected = curTarget == pair.first,
                        onClick = { sendObj(JSONObject().put("type", "set_scanner_target").put("kind", code)) },
                        label = { Text(pair.second) }
                    )
                }
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                val panMode = snap.optBoolean("scanner_pan_mode", false)
                FilterChip(
                    selected = !panMode,
                    onClick = { sendObj(JSONObject().put("type", "scanner_set_pan_mode").put("pan_mode", false)) },
                    label = { Text(snap.str("scanner-mode-corners", "Corners")) }
                )
                FilterChip(
                    selected = panMode,
                    onClick = { sendObj(JSONObject().put("type", "scanner_set_pan_mode").put("pan_mode", true)) },
                    label = { Text(snap.str("scanner-mode-pan", "Pan")) }
                )
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "scanner_zoom_by").put("factor", 1.25)) }) {
                    Text(snap.str("scanner-zoom-in", "Zoom +"))
                }
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "scanner_zoom_by").put("factor", 0.8)) }) {
                    Text(snap.str("scanner-zoom-out", "Zoom -"))
                }
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "adjust_scanner_shrink").put("delta", -0.05)) }) {
                    Text(snap.str("scanner-margin-down", "-5%"))
                }
                OutlinedButton(onClick = { sendObj(JSONObject().put("type", "adjust_scanner_shrink").put("delta", 0.05)) }) {
                    Text(snap.str("scanner-margin-up", "+5%"))
                }
                OutlinedButton(onClick = { send("scanner_reset_view") }) {
                    Text(snap.str("scanner-action-reset-view", "Reset"))
                }
            }

            // Localized neutral surround ONLY for optical 16-bit target stage
            Surface(color = Color(0xFF1C1C1C), shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(240.dp)
                        .padding(8.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .pointerInput(Unit) {
                            detectDragGestures(
                                onDragStart = { startOffset ->
                                    val s = latestSnap
                                    if (s.optBoolean("scanner_pan_mode", false)) {
                                        activeCorner = null
                                        return@detectDragGestures
                                    }
                                    val zoom = s.optDouble("scanner_zoom", 1.0).toFloat().coerceAtLeast(1f)
                                    val span = (1f / zoom).coerceIn(0.15f, 1f)
                                    val panU = s.optDouble("scanner_pan_u", 0.5).toFloat()
                                    val panV = s.optDouble("scanner_pan_v", 0.5).toFloat()
                                    val u0 = (panU - span * 0.5f).coerceIn(0f, 1f - span)
                                    val v0 = (panV - span * 0.5f).coerceIn(0f, 1f - span)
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
                                    if (activeCorner != null) {
                                        activeCorner = null
                                        latestSend("scanner_end_drag")
                                    }
                                },
                                onDragCancel = {
                                    if (activeCorner != null) {
                                        activeCorner = null
                                        latestSend("scanner_end_drag")
                                    }
                                }
                            ) { change, dragAmount ->
                                val s = latestSnap
                                val zoom = s.optDouble("scanner_zoom", 1.0).toFloat().coerceAtLeast(1f)
                                val span = (1f / zoom).coerceIn(0.15f, 1f)
                                if (s.optBoolean("scanner_pan_mode", false)) {
                                    val du = -(dragAmount.x / size.width) * span
                                    val dv = -(dragAmount.y / size.height) * span
                                    latestSendObj(JSONObject().put("type", "scanner_pan_by").put("du", du).put("dv", dv))
                                    return@detectDragGestures
                                }
                                val idx = activeCorner ?: return@detectDragGestures
                                val panU = s.optDouble("scanner_pan_u", 0.5).toFloat()
                                val panV = s.optDouble("scanner_pan_v", 0.5).toFloat()
                                val u0 = (panU - span * 0.5f).coerceIn(0f, 1f - span)
                                val v0 = (panV - span * 0.5f).coerceIn(0f, 1f - span)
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
                        Image(
                            bitmap = it,
                            contentDescription = snap.str("scanner-section-canvas", "16-bit target"),
                            modifier = Modifier.fillMaxSize(),
                            contentScale = ContentScale.FillBounds
                        )
                    }
                    DrawListCanvas(drawListJson = overlayJson, modifier = Modifier.fillMaxSize())
                }
            }

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                val activeIdx = if (snap.isNull("scanner_active_corner")) 0 else snap.optInt("scanner_active_corner", 0)
                listOf("TL", "TR", "BR", "BL").forEachIndexed { idx, lbl ->
                    FilterChip(
                        selected = activeIdx == idx,
                        onClick = { sendObj(JSONObject().put("type", "scanner_select_corner").put("index", idx)) },
                        label = { Text(lbl) }
                    )
                }
                loupeBitmap?.let {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(snap.str("scanner-loupe-label", "2.5x Loupe"), style = MaterialTheme.typography.labelSmall)
                        Image(
                            bitmap = it,
                            contentDescription = snap.str("scanner-loupe-label", "2.5x Loupe"),
                            modifier = Modifier.size(84.dp).clip(RoundedCornerShape(8.dp))
                        )
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ProfilesScreen(
    session: AchromaSession,
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    onPickProfile: () -> Unit,
    onPickCompareProfile: () -> Unit,
    onExportCubeLut: () -> Unit
) {
    val subtab = snap.optString("profiles_subtab", "inspector")
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        FilterChip(
            selected = subtab != "lut3d",
            onClick = { sendObj(JSONObject().put("type", "set_profiles_subtab").put("tab", "inspector")) },
            label = { Text(snap.str("profiles-subtab-inspector", "ICC Inspector")) }
        )
        FilterChip(
            selected = subtab == "lut3d",
            onClick = { sendObj(JSONObject().put("type", "set_profiles_subtab").put("tab", "lut3d")) },
            label = { Text(snap.str("profiles-subtab-lut3d", "3D LUT (.cube)")) }
        )
    }

    if (subtab == "lut3d") {
        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(snap.str("profiles-section-lut3d", "3D LUT (.cube) Generator"), style = MaterialTheme.typography.titleMedium)
                Text(snap.str("profiles-lut-note", ""), style = MaterialTheme.typography.bodySmall)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf("rec709" to "Rec.709", "srgb" to "sRGB", "display_p3" to "P3", "adobe_rgb" to "Adobe RGB", "rec2020" to "Rec.2020", "rec2020_pq" to "Rec.2020 PQ").forEach { (id, lbl) ->
                        FilterChip(
                            selected = snap.optString("lut_source_space", "rec709") == id,
                            onClick = { sendObj(JSONObject().put("type", "set_lut_source_space").put("space", id)) },
                            label = { Text(lbl) }
                        )
                    }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf(17, 33, 65).forEach { sz ->
                        FilterChip(
                            selected = snap.optInt("lut_grid_size", 33) == sz,
                            onClick = { sendObj(JSONObject().put("type", "set_lut_grid_size").put("size", sz)) },
                            label = { Text("${sz}³") }
                        )
                    }
                    listOf(
                        "perceptual" to snap.str("intent-perceptual", "Perceptual"),
                        "relative" to snap.str("intent-relative", "Relative"),
                        "absolute" to snap.str("intent-absolute", "Absolute")
                    ).forEach { (id, lbl) ->
                        FilterChip(
                            selected = snap.optString("lut_intent", "relative") == id,
                            onClick = { sendObj(JSONObject().put("type", "set_lut_intent").put("intent", id)) },
                            label = { Text(lbl) }
                        )
                    }
                }
                Button(onClick = onExportCubeLut) {
                    Text(snap.str("profiles-lut-export", "Export .cube"))
                }
            }
        }
        return
    }

    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(snap.str("profiles-section-inspector", "ICC Inspector"), style = MaterialTheme.typography.titleMedium)
            Text(
                "${snap.optString("profile_selected_label")} · ICC ${snap.optString("profile_icc_version", "4.3")} · ${snap.optString("profile_class")}/${snap.optString("profile_color_space")} · ${snap.optInt("profile_size_bytes")} B",
                style = MaterialTheme.typography.bodySmall
            )
            val cmpLbl = snap.optString("profile_compare_label", "")
            val hasCmp = !snap.isNull("profile_compare_label") && cmpLbl.isNotEmpty()
            val snapVer = snap.optLong("snapshot_version")
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Button(onClick = onPickProfile) { Text(snap.str("profiles-action-import", "Import ICC")) }
                OutlinedButton(onClick = onPickCompareProfile) { Text(snap.str("profiles-action-import-compare", "Import Compare")) }
                FilterChip(
                    selected = !hasCmp,
                    onClick = { if (hasCmp) send("clear_compare_profile") },
                    label = { Text(snap.str("profiles-action-clear-compare", "None")) }
                )
                FilterChip(
                    selected = hasCmp && cmpLbl.contains("sRGB"),
                    onClick = { send("set_compare_builtin_srgb") },
                    label = { Text("sRGB") }
                )
                FilterChip(
                    selected = hasCmp && cmpLbl.contains("P3"),
                    onClick = { send("set_compare_builtin_p3") },
                    label = { Text("Display P3") }
                )
            }
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("profile_dual_cie", 600f, 220f) },
                modifier = Modifier.fillMaxWidth().height(210.dp)
            )
            DrawListCanvas(
                drawListJson = remember(snapVer) { session.chartJson("profile_trc", 600f, 180f) },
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
                    FilledTonalButton(onClick = {
                        sendObj(JSONObject().put("type", "set_wireless_patch_color").put("r", 1.0).put("g", 0.0).put("b", 0.0))
                    }) { Text(snap.str("wireless-patch-red", "Red")) }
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

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun SettingsScreen(
    snap: JSONObject,
    send: (String) -> Unit,
    sendObj: (JSONObject) -> Unit,
    themeLabels: List<Pair<String, String>>
) {
    val activeTheme = snap.optString("theme_mode", "system")
    ElevatedCard(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(snap.str("settings-section-general", "Settings"), style = MaterialTheme.typography.titleMedium)
            Text(snap.str("theme-label", "Appearance"), style = MaterialTheme.typography.labelMedium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                themeLabels.forEach { (slug, label) ->
                    FilterChip(
                        selected = activeTheme == slug,
                        onClick = { sendObj(JSONObject().put("type", "set_theme_mode").put("mode", slug)) },
                        label = { Text(label) }
                    )
                }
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
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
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
            Text(snap.str("app-version", "Achroma v1.4.0"), style = MaterialTheme.typography.titleMedium)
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

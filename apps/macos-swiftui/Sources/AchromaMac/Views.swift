import AppKit
import SwiftUI
import UniformTypeIdentifiers

func openPanelPath(title: String, extensions: [String]) -> String? {
    let panel = NSOpenPanel()
    panel.title = title
    panel.canChooseFiles = true
    panel.canChooseDirectories = false
    panel.allowsMultipleSelection = false
    if !extensions.isEmpty {
        panel.allowedContentTypes = extensions.compactMap { UTType(filenameExtension: $0) }
    }
    return panel.runModal() == .OK ? panel.url?.path : nil
}

func openDirectoryPanel(title: String) -> String? {
    let panel = NSOpenPanel()
    panel.title = title
    panel.canChooseFiles = false
    panel.canChooseDirectories = true
    panel.allowsMultipleSelection = false
    return panel.runModal() == .OK ? panel.url?.path : nil
}

func savePanelPath(title: String, defaultName: String) -> String? {
    let panel = NSSavePanel()
    panel.title = title
    panel.nameFieldStringValue = defaultName
    return panel.runModal() == .OK ? panel.url?.path : nil
}

struct DisplayDetailView: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                GroupBox(s.t("display-section-device")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(s.primary_display).font(.headline)
                                Text(s.connected_instrument ?? s.t("status-no-instrument"))
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                            Button(s.t("display-action-hud")) { store.showTuningHud = true }
                        }
                        if s.displays.count > 1 {
                            Picker(s.t("display-select-monitor"), selection: Binding(
                                get: { s.selected_display_index },
                                set: { idx in store.send(["type": "select_display", "index": idx]) }
                            )) {
                                ForEach(Array(s.displays.enumerated()), id: \.offset) { idx, d in
                                    Text("\(d.model_name) (\(d.connector))").tag(idx)
                                }
                            }
                        }
                        Toggle(s.oled_panel_guard ? s.t("display-oled-on") : s.t("display-oled-off"), isOn: Binding(
                            get: { s.oled_panel_guard },
                            set: { _ in store.send("toggle_oled_guard") }
                        ))
                    }
                    .padding(6)
                }

                GroupBox(s.t("display-section-pipeline")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 8) {
                            Button(s.t("display-step-dispcal")) { store.send("start_live_dispcal") }
                                .buttonStyle(.borderedProminent)
                            Button(s.t("display-step-dispread")) { store.send("start_live_dispread") }
                            Button(s.t("display-step-colprof")) { store.send("start_live_display_colprof") }
                            Button(s.t("display-step-profcheck")) { store.send("start_live_display_profcheck") }
                            if s.live_job_running {
                                Button(s.t("display-step-stop"), role: .destructive) { store.send("stop_live_job") }
                            }
                        }
                        if let dir = s.active_job_dir {
                            Text(dir).font(.caption2).foregroundStyle(.secondary).textSelection(.enabled)
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("display-section-target")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 8) {
                            presetBtn("srgb_d65", s.t("display-preset-srgb"), s.preset)
                            presetBtn("display_p3", s.t("display-preset-p3"), s.preset)
                            presetBtn("soft_proof_d50", s.t("display-preset-softproof"), s.preset)
                            presetBtn("native", s.t("display-preset-native"), s.preset)
                        }
                        HStack(spacing: 10) {
                            Text(s.t("display-target-wp")).font(.caption)
                            ForEach([("5000K", 5000 as Int?), ("5800K", 5800), ("6500K", 6500), ("Native", nil)], id: \.0) { lbl, k in
                                Button(lbl) {
                                    if let k { store.send(["type": "set_display_white_point", "kelvin": k]) }
                                    else { store.send(["type": "set_display_white_point", "kelvin": NSNull()]) }
                                }
                            }
                            Divider().frame(height: 14)
                            Text(s.t("display-target-lum")).font(.caption)
                            ForEach([("90", 90.0 as Double?), ("120", 120.0), ("160", 160.0), ("Native", nil)], id: \.0) { lbl, n in
                                Button(lbl) {
                                    if let n { store.send(["type": "set_display_luminance", "nits": n]) }
                                    else { store.send(["type": "set_display_luminance", "nits": NSNull()]) }
                                }
                            }
                        }
                        HStack(spacing: 8) {
                            Text(s.t("display-target-curve")).font(.caption)
                            ForEach([("2.2", "gamma22"), ("sRGB", "srgb"), ("L*", "lstar"), ("BT.1886", "bt1886"), ("Native", "native")], id: \.1) { lbl, code in
                                Button(lbl) { store.send(["type": "set_display_tone_curve", "curve": code]) }
                            }
                            Divider().frame(height: 14)
                            ForEach([("display-quality-low", "low"), ("display-quality-medium", "medium"), ("display-quality-high", "high")], id: \.1) { key, code in
                                Button(s.t(key)) { store.send(["type": "set_display_quality", "quality": code]) }
                            }
                        }
                        HStack(spacing: 8) {
                            Button(s.t("display-ccss-import")) {
                                if let p = openPanelPath(title: s.t("display-ccss-import"), extensions: ["ccss", "ccmx"]) {
                                    store.send(["type": "import_display_ccss", "path": p])
                                }
                            }
                            Button(s.t("display-ccmx-wizard")) { store.send("generate_ccmx_wizard") }
                            if s.display_ccss_path != nil {
                                Button(s.t("display-ccss-clear")) { store.send("clear_display_ccss") }
                            }
                        }
                        if let ccmx = s.display_ccmx_summary ?? s.display_ccss_path {
                            Text(ccmx).font(.caption2).foregroundStyle(.secondary)
                        }
                        Text(s.dispcal_cli)
                            .font(.system(.caption, design: .monospaced))
                            .foregroundStyle(.secondary)
                            .textSelection(.enabled)
                    }
                    .padding(6)
                }

                HStack(spacing: 14) {
                    GroupBox(s.cie_use_uv_1976 ? "CIE 1976 u'v'" : "CIE 1931 xy") {
                        VStack(alignment: .leading, spacing: 6) {
                            DrawListCanvas(drawList: store.fetchChart("display_cie", width: 320, height: 210))
                                .frame(height: 210)
                            Text(String(format: "%.1f%% sRGB · %.1f%% P3 · %.1f%% Adobe RGB",
                                        s.srgb_coverage_pct, s.p3_coverage_pct, s.adobe_rgb_coverage_pct))
                                .font(.caption.monospacedDigit())
                                .foregroundStyle(.secondary)
                        }
                        .padding(4)
                    }
                    GroupBox("1D VCGT / TRC") {
                        DrawListCanvas(drawList: store.fetchChart("display_trc", width: 320, height: 210))
                            .frame(height: 210)
                            .padding(4)
                    }
                }

                GroupBox(s.t("display-section-verify")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(String(format: "ΔE2000 %.2f · P95 %.2f · Max %.2f (%@) · %@",
                                    s.verify_mean_de, s.verify_p95_de, s.verify_max_de, s.verify_worst_patch,
                                    s.verify_passed ? s.t("verify-pass") : s.t("verify-fail")))
                            .font(.callout.monospacedDigit())
                        DrawListCanvas(drawList: store.fetchChart("delta_e_heatmap", width: 640, height: 100))
                            .frame(height: 100)
                        DrawListCanvas(drawList: store.fetchChart("history_trend", width: 640, height: 120))
                            .frame(height: 120)
                        HStack(spacing: 8) {
                            Button(s.t("display-action-record-history")) { store.send("record_calibration_snapshot") }
                            Button(s.t("display-action-export-html")) {
                                if let p = savePanelPath(title: s.t("display-action-export-html"), defaultName: "achroma-report.html") {
                                    store.send(["type": "export_html_report", "path": p])
                                }
                            }
                            Button(s.t("display-action-export-csv")) {
                                if let p = savePanelPath(title: s.t("display-action-export-csv"), defaultName: "achroma-history.csv") {
                                    store.send(["type": "export_history_csv", "path": p])
                                }
                            }
                            Button(s.cie_use_uv_1976 ? "CIE 1976 u'v'" : "CIE 1931 xy") { store.send("toggle_cie_mode") }
                            Button(s.t("display-action-terminal")) { store.send("toggle_terminal_drawer") }
                        }
                    }
                    .padding(6)
                }

                if !s.history_entries.isEmpty {
                    GroupBox(s.t("display-section-history")) {
                        VStack(alignment: .leading, spacing: 4) {
                            ForEach(s.history_entries.reversed().prefix(6)) { entry in
                                HStack {
                                    Text(entry.timestamp_utc).font(.caption.monospacedDigit())
                                    Spacer()
                                    Text(String(format: "%.0f K · %.1f cd/m² · ΔE %.2f / %.2f",
                                                entry.white_point_cct_k, entry.luminance_nits, entry.mean_de2000, entry.max_de2000))
                                        .font(.caption.monospacedDigit())
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                        .padding(6)
                    }
                }

                if s.show_terminal_drawer {
                    GroupBox(s.t("display-section-terminal")) {
                        VStack(alignment: .leading, spacing: 8) {
                            Text(s.raw_pty_log.joined(separator: "\n"))
                                .font(.system(.caption, design: .monospaced))
                                .textSelection(.enabled)
                            HStack(spacing: 8) {
                                Button(s.t("pty-key-space")) { store.send(["type": "send_pty_key", "key": "Space"]) }
                                Button(s.t("pty-key-continue")) { store.send(["type": "send_pty_key", "key": "7"]) }
                                Button(s.t("pty-key-esc")) { store.send(["type": "send_pty_key", "key": "Esc"]) }
                                Button(s.t("pty-replay-i1d")) { store.send(["type": "replay_mock", "family": "i1display"]) }
                                Button(s.t("pty-replay-i1p")) { store.send(["type": "replay_mock", "family": "i1pro"]) }
                                Button(s.t("pty-replay-spyder")) { store.send(["type": "replay_mock", "family": "spyder"]) }
                                Button(s.t("pty-replay-munki")) { store.send(["type": "replay_mock", "family": "colormunki"]) }
                            }
                        }
                        .padding(6)
                    }
                }
            }
            .padding(20)
        }
    }

    @ViewBuilder
    private func presetBtn(_ id: String, _ title: String, _ active: String) -> some View {
        if active == id {
            Button(title) { store.send(["type": "apply_display_preset", "preset": id]) }
                .buttonStyle(.borderedProminent)
        } else {
            Button(title) { store.send(["type": "apply_display_preset", "preset": id]) }
        }
    }
}

struct PrinterDetailView: View {
    @ObservedObject var store: AchromaStore
    @State private var projectNameDraft: String = ""

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                GroupBox(s.t("printer-section-chart")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            TextField(s.t("printer-title"), text: $projectNameDraft)
                                .textFieldStyle(.roundedBorder)
                                .onSubmit {
                                    store.send(["type": "set_printer_project_name", "name": projectNameDraft])
                                }
                            Button("OK") {
                                store.send(["type": "set_printer_project_name", "name": projectNameDraft])
                            }
                        }
                        .onAppear { projectNameDraft = s.printer_project_name }

                        Text("\(s.printer_paper_size) · \(s.printer_color_space) · \(s.printer_instrument_code) · \(s.printer_total_patches) patches · \(s.printer_pages)p (\(s.printer_rows_per_page)×\(s.printer_cols_per_row))")
                            .font(.callout.monospacedDigit())

                        HStack(spacing: 8) {
                            ForEach([("RGB", "rgb"), ("CMYK", "cmyk"), ("Grayscale", "gray")], id: \.1) { lbl, code in
                                Button(lbl) { store.send(["type": "set_printer_color_space", "space": code]) }
                            }
                            Divider().frame(height: 16)
                            ForEach(["A4", "Letter", "A3"], id: \.self) { paper in
                                Button(paper) { store.send(["type": "set_printer_paper_size", "paper": paper]) }
                            }
                            Divider().frame(height: 16)
                            ForEach([("i1Pro", "i1"), ("ColorMunki", "CM"), ("SpyderPrint", "SP")], id: \.1) { lbl, code in
                                Button(lbl) { store.send(["type": "set_printer_instrument", "instrument": code]) }
                            }
                        }
                        HStack(spacing: 8) {
                            ForEach([210, 480, 960], id: \.self) { count in
                                Button("\(count)") { store.send(["type": "set_printer_patch_count", "count": count]) }
                            }
                            Divider().frame(height: 16)
                            Toggle(s.t("printer-fwa-toggle"), isOn: Binding(
                                get: { s.printer_fwa },
                                set: { enabled in store.send(["type": "set_printer_fwa", "enabled": enabled]) }
                            ))
                            ForEach(["D50", "D65"], id: \.self) { illum in
                                Button(illum) { store.send(["type": "set_printer_illuminant", "illuminant": illum]) }
                            }
                        }
                        HStack(spacing: 8) {
                            Button(s.t("printer-action-save-proj")) {
                                if let p = savePanelPath(title: s.t("printer-action-save-proj"), defaultName: "\(s.printer_project_name).colproj") {
                                    store.send(["type": "export_col_proj", "path": p])
                                }
                            }
                            Button(s.t("printer-action-open-proj")) {
                                if let p = openPanelPath(title: s.t("printer-action-open-proj"), extensions: ["colproj", "zip"]) {
                                    store.send(["type": "import_col_proj", "path": p])
                                }
                            }
                            Button(s.t("printer-action-export-tiff")) {
                                if let p = savePanelPath(title: s.t("printer-action-export-tiff"), defaultName: "chart_untagged16.tif") {
                                    store.send(["type": "export_untagged_chart_tiff", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("printer-section-pipeline")) {
                    VStack(alignment: .leading, spacing: 8) {
                        HStack(spacing: 8) {
                            Button(s.t("printer-step-targen")) { store.send("start_live_printer_targen") }
                            Button(s.t("printer-step-printtarg")) { store.send("start_live_printer_printtarg") }
                            Button(s.t("printer-step-chartread")) { store.send("start_live_chartread") }
                            Button(s.t("printer-step-colprof")) { store.send("start_live_printer_colprof") }
                        }
                        Text("\(s.printer_targen_cli)\n\(s.printer_printtarg_cli)\n\(s.printer_colprof_cli)")
                            .font(.system(.caption2, design: .monospaced))
                            .foregroundStyle(.secondary)
                    }
                    .padding(6)
                }

                GroupBox(s.t("printer-section-workbench")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Row \(s.printer_active_row_label) (\(s.printer_completed_rows)/\(s.printer_rows_per_page)) · \(s.printer_chartread_cli)")
                            .font(.caption.monospacedDigit())
                        DrawListCanvas(drawList: store.fetchChart("printer_strips", width: 640, height: 210))
                            .frame(height: 210)
                        HStack(spacing: 8) {
                            Button(s.t("printer-action-scan-ok")) { store.send("printer_simulate_strip_pass") }
                                .buttonStyle(.borderedProminent)
                            Button(s.t("printer-action-scan-err")) { store.send("printer_simulate_strip_speed_error") }
                            Button(s.t("printer-action-white-tile")) { store.send("printer_calibrate_white_tile") }
                        }
                    }
                    .padding(6)
                }
            }
            .padding(20)
        }
    }
}

struct ScannerDetailView: View {
    @ObservedObject var store: AchromaStore
    @State private var activeDragCorner: Int? = nil
    private let stageW: CGFloat = 560
    private let stageH: CGFloat = 350

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("scanner-section-target")) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("\(s.scanner_image_label) · \(s.scanner_image_width)×\(s.scanner_image_height) \(s.scanner_image_bpp)-bit · \(s.scanner_target_cht) · Zoom \(Int(s.scanner_zoom * 100))% · Margin \(Int(s.scanner_inner_shrink * 100))%")
                            .font(.callout.monospacedDigit())
                        if !s.scanner_flagged_patches.isEmpty {
                            Text("Outliers: \(s.scanner_flagged_patches.joined(separator: ", "))")
                                .font(.caption)
                                .foregroundStyle(.orange)
                        }
                        HStack(spacing: 8) {
                            Button(s.t("scanner-action-import-tiff")) {
                                if let p = openPanelPath(title: s.t("scanner-action-import-tiff"), extensions: ["tif", "tiff"]) {
                                    store.send(["type": "import_scanner_tiff", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                            Button(s.t("scanner-action-import-ref")) {
                                if let p = openPanelPath(title: s.t("scanner-action-import-ref"), extensions: ["txt", "cie", "it8"]) {
                                    store.send(["type": "set_scanner_ref_path", "path": p])
                                }
                            }
                            ForEach([("IT8.7/2", "it8_7_2"), ("IT8.7/1", "it8_7_1"), ("ColorChecker 24", "cc24"), ("ColorChecker SG", "ccsg")], id: \.1) { lbl, k in
                                Button(lbl) { store.send(["type": "set_scanner_target", "kind": k]) }
                            }
                        }
                        HStack(spacing: 8) {
                            Button(s.t("scanner-zoom-in")) { store.send(["type": "scanner_zoom_by", "factor": 1.25]) }
                            Button(s.t("scanner-zoom-out")) { store.send(["type": "scanner_zoom_by", "factor": 0.8]) }
                            Button(s.t("scanner-margin-down")) { store.send(["type": "adjust_scanner_shrink", "delta": -0.05]) }
                            Button(s.t("scanner-margin-up")) { store.send(["type": "adjust_scanner_shrink", "delta": 0.05]) }
                            Button(s.t("scanner-action-reset-view")) { store.send("scanner_reset_view") }
                            Divider().frame(height: 14)
                            Button(s.t("scanner-step-scanin")) { store.send("start_live_scanner_scanin") }
                            Button(s.t("scanner-step-colprof")) { store.send("start_live_scanner_colprof") }
                        }
                    }
                    .padding(6)
                }

                HStack(alignment: .top, spacing: 16) {
                    ZStack {
                        if let cg = store.fetchScannerImage(width: UInt32(stageW), height: UInt32(stageH)) {
                            Image(decorative: cg, scale: 1.0)
                                .resizable()
                                .frame(width: stageW, height: stageH)
                        }
                        DrawListCanvas(drawList: store.fetchChart("scanner_overlay", width: Float(stageW), height: Float(stageH)))
                            .frame(width: stageW, height: stageH)
                    }
                    .clipShape(RoundedRectangle(cornerRadius: 8))
                    .gesture(
                        DragGesture(minimumDistance: 0)
                            .onChanged { val in
                                let span = max(0.15, min(1.0, 1.0 / max(1.0, s.scanner_zoom)))
                                let u0 = 0.5 - span * 0.5
                                let v0 = 0.5 - span * 0.5
                                let u = Float(min(max(Double(u0) + (val.location.x / stageW) * Double(span), 0), 1))
                                let v = Float(min(max(Double(v0) + (val.location.y / stageH) * Double(span), 0), 1))
                                let idx = activeDragCorner ?? nearestCorner(u: u, v: v, corners: s.scanner_corners_norm)
                                activeDragCorner = idx
                                store.send(["type": "scanner_move_corner", "index": idx, "u": u, "v": v, "dragging": true])
                            }
                            .onEnded { _ in
                                activeDragCorner = nil
                                store.send("scanner_end_drag")
                            }
                    )

                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 6) {
                            ForEach(Array(["TL", "TR", "BR", "BL"].enumerated()), id: \.offset) { idx, lbl in
                                Button(lbl) { store.send(["type": "scanner_select_corner", "index": idx]) }
                            }
                        }
                        if let loupe = store.fetchLoupeImage(size: 148) {
                            Text(s.t("scanner-loupe-label")).font(.caption)
                            Image(decorative: loupe, scale: 1.0)
                                .frame(width: 148, height: 148)
                                .clipShape(RoundedRectangle(cornerRadius: 8))
                        }
                    }
                }
            }
            .padding(20)
        }
    }

    private func nearestCorner(u: Float, v: Float, corners: [[Float]]) -> Int {
        var best = 0
        var bestDist = Float.greatestFiniteMagnitude
        for (i, pt) in corners.enumerated() where pt.count >= 2 {
            let d = hypot(pt[0] - u, pt[1] - v)
            if d < bestDist {
                bestDist = d
                best = i
            }
        }
        return best
    }
}

struct SpotDetailView: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("spot-section-live")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 24) {
                            LabeledContent(s.t("spot-luminance")) {
                                Text(String(format: "%.1f cd/m²", s.spot_xyz.count > 1 ? s.spot_xyz[1] : 0))
                                    .font(.title3.monospacedDigit())
                            }
                            LabeledContent(s.t("spot-cct")) {
                                Text(String(format: "%.0f K", s.spot_cct_k)).font(.title3.monospacedDigit())
                            }
                            LabeledContent("Lux") {
                                Text(String(format: "%.0f lx", s.spot_lux)).font(.title3.monospacedDigit())
                            }
                            LabeledContent(s.t("spot-de")) {
                                Text(s.spot_delta_e_ref.map { String(format: "%.2f", $0) } ?? "—")
                                    .font(.title3.monospacedDigit())
                            }
                        }
                        DrawListCanvas(drawList: store.fetchChart("spot_spd", width: 640, height: 180))
                            .frame(height: 180)
                        HStack(spacing: 8) {
                            Button(s.t("spot-action-measure")) { store.send("spot_simulate_reading") }
                                .buttonStyle(.borderedProminent)
                            Button(s.t("spot-action-set-ref")) { store.send("spot_set_reference") }
                            Button(s.spot_ambient_mode ? s.t("spot-mode-ambient") : s.t("spot-mode-emissive")) {
                                store.send("spot_toggle_ambient")
                            }
                            Button(s.t("spot-action-run-live")) { store.send("start_live_spotread") }
                        }
                    }
                    .padding(6)
                }
            }
            .padding(20)
        }
    }
}

struct ProfilesDetailView: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("profiles-section-inspector")) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("\(s.profile_selected_label) · \(s.profile_class) / \(s.profile_color_space) · \(s.profile_size_bytes) B · VCGT: \(s.profile_has_vcgt ? "Yes" : "No") · MHC2: \(s.profile_has_mhc2 ? "Yes" : "No")")
                            .font(.callout.monospacedDigit())
                        HStack(spacing: 8) {
                            Button(s.t("profiles-action-import")) {
                                if let p = openPanelPath(title: s.t("profiles-action-import"), extensions: ["icc", "icm"]) {
                                    store.send(["type": "import_profile", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                            Button(s.t("profiles-action-import-compare")) {
                                if let p = openPanelPath(title: s.t("profiles-action-import-compare"), extensions: ["icc", "icm"]) {
                                    store.send(["type": "import_compare_profile", "path": p])
                                }
                            }
                            Button(s.t("profiles-action-compare-p3")) { store.send("set_compare_builtin_p3") }
                            Button(s.t("profiles-action-compare-srgb")) { store.send("set_compare_builtin_srgb") }
                            Button(s.t("profiles-action-clear-compare")) { store.send("clear_compare_profile") }
                        }
                    }
                    .padding(6)
                }

                HStack(spacing: 14) {
                    GroupBox(s.t("profiles-section-gamut")) {
                        DrawListCanvas(drawList: store.fetchChart("profile_dual_cie", width: 320, height: 220))
                            .frame(height: 220)
                    }
                    GroupBox("1D TRC / VCGT") {
                        DrawListCanvas(drawList: store.fetchChart("profile_trc", width: 320, height: 220))
                            .frame(height: 220)
                    }
                }

                if !s.installed_profiles.isEmpty {
                    GroupBox(s.t("profiles-section-dirs")) {
                        VStack(alignment: .leading, spacing: 4) {
                            ForEach(s.installed_profiles.prefix(12), id: \.self) { path in
                                HStack {
                                    Text(URL(fileURLWithPath: path).lastPathComponent)
                                        .font(.caption)
                                    Spacer()
                                    Button(s.t("profiles-section-inspector")) {
                                        store.send(["type": "select_system_profile", "path": path])
                                    }
                                    .buttonStyle(.borderless)
                                }
                            }
                        }
                        .padding(6)
                    }
                }

                GroupBox(s.t("profiles-section-deploy")) {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("\(s.deploy_plan.backend_label) · \(s.deploy_plan.notes)").font(.callout)
                        Text(s.deploy_plan.apply_command_preview)
                            .font(.system(.caption, design: .monospaced))
                            .foregroundStyle(.secondary)
                        Button(s.t("profiles-deploy-action")) { store.send("deploy_selected_profile") }
                            .buttonStyle(.borderedProminent)
                    }
                    .padding(6)
                }
            }
            .padding(20)
        }
    }
}

struct InstrumentsDetailView: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("instruments-section-runtime")) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(s.argyll_status).font(.headline)
                        Text(s.installing_argyll ? s.t("status-downloading") : s.argyll_manifest_summary)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        HStack(spacing: 8) {
                            Button(s.t("instruments-action-download")) { store.send("download_official_argyll") }
                                .buttonStyle(.borderedProminent)
                                .disabled(s.installing_argyll)
                            Button(s.t("instruments-action-import-archive")) {
                                if let p = openPanelPath(title: s.t("instruments-action-import-archive"), extensions: ["tgz", "gz", "zip"]) {
                                    store.send(["type": "import_argyll_archive", "path": p])
                                }
                            }
                            Button(s.t("action-rescan")) { store.send("rescan_environment") }
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("instruments-section-wireless")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(s.wireless_running ? "\(s.wireless_lan_url) · Seq #\(s.wireless_sequence)" : s.t("wireless-stopped"))
                            .font(.callout.monospacedDigit())
                        HStack(spacing: 8) {
                            Button(s.wireless_running ? s.t("wireless-stop") : s.t("wireless-start")) {
                                store.send(s.wireless_running ? "stop_wireless_server" : "start_wireless_server")
                            }
                            .buttonStyle(.borderedProminent)
                            if s.wireless_running {
                                Button(s.t("wireless-patch-white")) { store.send(["type": "set_wireless_patch_color", "r": 1.0, "g": 1.0, "b": 1.0]) }
                                Button(s.t("wireless-patch-gray")) { store.send(["type": "set_wireless_patch_color", "r": 0.5, "g": 0.5, "b": 0.5]) }
                                Button(s.t("wireless-patch-red")) { store.send(["type": "set_wireless_patch_color", "r": 1.0, "g": 0.0, "b": 0.0]) }
                            }
                        }
                        if s.wireless_running {
                            DrawListCanvas(drawList: store.fetchChart("wireless_qr", width: 164, height: 164))
                                .frame(width: 164, height: 164)
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("instruments-section-usb")) {
                    VStack(alignment: .leading, spacing: 6) {
                        if s.usb_instruments.isEmpty {
                            Text(s.t("instruments-usb-empty")).font(.callout).foregroundStyle(.secondary)
                        } else {
                            ForEach(s.usb_instruments) { dev in
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(String(format: "%@ (%04x:%04x) · %@", dev.vendor_name, dev.vid, dev.pid, dev.access))
                                        .font(.callout)
                                    Text(dev.remediation_hint ?? dev.device_path)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                    }
                    .padding(6)
                }
            }
            .padding(20)
        }
    }
}

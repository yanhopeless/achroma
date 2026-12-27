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
                                Text(s.connected_instrument ?? "No instrument attached")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                            Button(s.live_job_running ? "Stop dispcal" : "Run dispcal") {
                                store.send(s.live_job_running ? "stop_live_job" : "start_live_dispcal")
                            }
                            .buttonStyle(.borderedProminent)
                        }
                        Toggle(s.oled_panel_guard ? s.t("display-oled-on") : s.t("display-oled-off"), isOn: Binding(
                            get: { s.oled_panel_guard },
                            set: { _ in store.send("toggle_oled_guard") }
                        ))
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
                        Text(String(format: "Mean ΔE %.2f · P95 ΔE %.2f · Max ΔE %.2f (%@) · %@",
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
                                if let p = savePanelPath(title: "Export HTML Report", defaultName: "achroma-report.html") {
                                    store.send(["type": "export_html_report", "path": p])
                                }
                            }
                            Button(s.t("display-action-export-csv")) {
                                if let p = savePanelPath(title: "Export History CSV", defaultName: "achroma-history.csv") {
                                    store.send(["type": "export_history_csv", "path": p])
                                }
                            }
                            Button(s.cie_use_uv_1976 ? "CIE 1976 u'v'" : "CIE 1931 xy") { store.send("toggle_cie_mode") }
                            Button(s.t("display-action-terminal")) { store.send("toggle_terminal_drawer") }
                        }
                    }
                    .padding(6)
                }

                if s.show_terminal_drawer {
                    GroupBox("Raw ArgyllCMS PTY Console") {
                        VStack(alignment: .leading, spacing: 8) {
                            Text(s.raw_pty_log.joined(separator: "\n"))
                                .font(.system(.caption, design: .monospaced))
                                .textSelection(.enabled)
                            HStack(spacing: 8) {
                                Button("Space") { store.send(["type": "send_pty_key", "key": "Space"]) }
                                Button("7") { store.send(["type": "send_pty_key", "key": "7"]) }
                                Button("Esc") { store.send(["type": "send_pty_key", "key": "Esc"]) }
                                Button("Replay i1Display") { store.send(["type": "replay_mock", "family": "i1display"]) }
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

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                GroupBox(s.t("printer-section-chart")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("\(s.printer_project_name) · \(s.printer_color_space) · \(s.printer_total_patches) patches · \(s.printer_pages) pages")
                            .font(.callout.monospacedDigit())
                        HStack(spacing: 8) {
                            ForEach([("RGB", "rgb"), ("CMYK", "cmyk"), ("Grayscale", "gray")], id: \.1) { lbl, code in
                                Button(lbl) { store.send(["type": "set_printer_color_space", "space": code]) }
                            }
                            Divider().frame(height: 16)
                            ForEach([210, 480, 960], id: \.self) { count in
                                Button("\(count)") { store.send(["type": "set_printer_patch_count", "count": count]) }
                            }
                        }
                        HStack(spacing: 8) {
                            Button(s.t("printer-action-save-colproj")) {
                                if let p = savePanelPath(title: "Save .colproj", defaultName: "printer_job.colproj") {
                                    store.send(["type": "export_col_proj", "path": p])
                                }
                            }
                            Button(s.t("printer-action-open-colproj")) {
                                if let p = openPanelPath(title: "Open .colproj", extensions: ["colproj", "zip"]) {
                                    store.send(["type": "import_col_proj", "path": p])
                                }
                            }
                            Button(s.t("printer-action-export-tiff")) {
                                if let p = savePanelPath(title: "Export Untagged 16-bit Chart TIFF", defaultName: "chart_untagged16.tif") {
                                    store.send(["type": "export_untagged_chart_tiff", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("printer-section-strips")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Active Row \(s.printer_active_row_label) (\(s.printer_completed_rows)/\(s.printer_rows_per_page)) · \(s.printer_chartread_cli)")
                            .font(.caption.monospacedDigit())
                        DrawListCanvas(drawList: store.fetchChart("printer_strips", width: 640, height: 210))
                            .frame(height: 210)
                        HStack(spacing: 8) {
                            Button(s.t("printer-action-next-row")) { store.send("printer_simulate_strip_pass") }
                                .buttonStyle(.borderedProminent)
                            Button(s.t("printer-action-sim-speed-err")) { store.send("printer_simulate_strip_speed_error") }
                            Button(s.t("printer-action-white-tile")) { store.send("printer_calibrate_white_tile") }
                            Button("Run chartread") { store.send("start_live_chartread") }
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
    private let stageW: CGFloat = 560
    private let stageH: CGFloat = 350

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("scanner-section-target")) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("\(s.scanner_image_label) · \(s.scanner_image_width)×\(s.scanner_image_height) \(s.scanner_image_bpp)-bit · \(s.scanner_target_cht)")
                            .font(.callout.monospacedDigit())
                        HStack(spacing: 8) {
                            Button(s.t("scanner-action-import-tiff")) {
                                if let p = openPanelPath(title: "Import 16-bit Linear TIFF", extensions: ["tif", "tiff"]) {
                                    store.send(["type": "import_scanner_tiff", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                            ForEach([("IT8.7/2", "it8_7_2"), ("IT8.7/1", "it8_7_1"), ("ColorChecker 24", "cc24"), ("ColorChecker SG", "ccsg")], id: \.1) { lbl, k in
                                Button(lbl) { store.send(["type": "set_scanner_target", "kind": k]) }
                            }
                            Button(s.t("scanner-action-reset-view")) { store.send("scanner_reset_view") }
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
                                let u = Float(min(max(val.location.x / stageW, 0), 1))
                                let v = Float(min(max(val.location.y / stageH, 0), 1))
                                let idx = nearestCorner(u: u, v: v, corners: s.scanner_corners_norm)
                                store.send(["type": "scanner_move_corner", "index": idx, "u": u, "v": v, "dragging": true])
                            }
                            .onEnded { _ in store.send("scanner_end_drag") }
                    )

                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 6) {
                            ForEach(Array(["TL", "TR", "BR", "BL"].enumerated()), id: \.offset) { idx, lbl in
                                Button(lbl) { store.send(["type": "scanner_select_corner", "index": idx]) }
                            }
                        }
                        if let loupe = store.fetchLoupeImage(size: 148) {
                            Text(s.t("scanner-loupe-title")).font(.caption)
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
                            LabeledContent("Luminance") {
                                Text(String(format: "%.1f cd/m²", s.spot_xyz.count > 1 ? s.spot_xyz[1] : 0))
                                    .font(.title3.monospacedDigit())
                            }
                            LabeledContent("CCT") {
                                Text(String(format: "%.0f K", s.spot_cct_k)).font(.title3.monospacedDigit())
                            }
                            LabeledContent("ΔE2000") {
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
                            Button("Run spotread") { store.send("start_live_spotread") }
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
                        Text("\(s.profile_selected_label) · \(s.profile_class) / \(s.profile_color_space) · \(s.profile_size_bytes) B · VCGT: \(s.profile_has_vcgt ? "Yes" : "No")")
                            .font(.callout.monospacedDigit())
                        HStack(spacing: 8) {
                            Button(s.t("profiles-action-import")) {
                                if let p = openPanelPath(title: "Import ICC / ICM Profile", extensions: ["icc", "icm"]) {
                                    store.send(["type": "import_profile", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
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
                        Text(s.argyll_manifest_summary).font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 8) {
                            Button("Download Official 3.5.0") { store.send("download_official_argyll") }
                                .buttonStyle(.borderedProminent)
                            Button("Import .tgz/.zip") {
                                if let p = openPanelPath(title: "Import ArgyllCMS Archive", extensions: ["tgz", "gz", "zip"]) {
                                    store.send(["type": "import_argyll_archive", "path": p])
                                }
                            }
                            Button(s.t("action-rescan")) { store.send("rescan_environment") }
                        }
                    }
                    .padding(6)
                }

                GroupBox(s.t("instruments-section-wireless")) {
                    VStack(alignment: .leading, spacing: 8) {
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
                    }
                    .padding(6)
                }
            }
            .padding(20)
        }
    }
}

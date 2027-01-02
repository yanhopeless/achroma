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

struct KpiTile: View {
    let label: String
    let value: String
    var accent: Color = .primary

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Text(value)
                .font(.title3.weight(.semibold).monospacedDigit())
                .foregroundStyle(accent)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(.quaternary.opacity(0.45), in: RoundedRectangle(cornerRadius: 8))
    }
}

struct DisplayDetailView: View {
    @ObservedObject var store: AchromaStore
    @State private var kelvinInput: String = "6500"
    @State private var nitsInput: String = "120"
    @State private var whiteXInput: String = "0.3127"
    @State private var whiteYInput: String = "0.3290"
    @State private var customGammaInput: String = "2.2"

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                // Top KPI summary strip
                HStack(spacing: 12) {
                    KpiTile(label: s.t("hud-luminance"), value: String(format: "%.1f cd/m²", s.tuning_luminance_nits))
                    KpiTile(label: s.t("hud-cct"), value: String(format: "%.0f K", s.tuning_cct_k))
                    KpiTile(
                        label: "ΔE2000",
                        value: s.verify_worst_patch.isEmpty ? s.t("verify-pending") : String(format: "%.2f (%@)", s.verify_mean_de, s.verify_passed ? s.t("verify-pass") : s.t("verify-fail")),
                        accent: s.verify_worst_patch.isEmpty ? .secondary : (s.verify_passed ? .green : .orange)
                    )
                    KpiTile(label: s.t("kpi-gamut"), value: String(format: "%.0f%% / %.0f%%", s.srgb_coverage_pct, s.p3_coverage_pct))
                }

                // Segmented Sub-Tab: Calibrate & Verify | Uniformity Test
                Picker("", selection: Binding(
                    get: { s.display_subtab },
                    set: { tab in store.send(["type": "set_display_subtab", "tab": tab]) }
                )) {
                    Text(s.t("display-subtab-calibrate")).tag("calibrate")
                    Text(s.t("display-subtab-uniformity")).tag("uniformity")
                }
                .pickerStyle(.segmented)
                .frame(maxWidth: 420)

                if s.display_subtab == "uniformity" {
                    uniformityContent(s)
                } else {
                    calibrateContent(s)
                }
            }
            .padding(20)
        }
        .onAppear {
            kelvinInput = s.display_white_point_k.map { "\($0)" } ?? "6500"
            nitsInput = s.display_luminance_nits.map { String(format: "%.0f", $0) } ?? "120"
            if let x = s.display_white_x { whiteXInput = String(format: "%.4f", x) }
            if let y = s.display_white_y { whiteYInput = String(format: "%.4f", y) }
        }
        .onChange(of: s.display_white_point_k) { _, val in
            if let k = val { kelvinInput = "\(k)" }
        }
        .onChange(of: s.display_luminance_nits) { _, val in
            if let n = val { nitsInput = String(format: "%.0f", n) }
        }
        .onChange(of: s.display_white_x) { _, val in
            if let x = val { whiteXInput = String(format: "%.4f", x) }
        }
        .onChange(of: s.display_white_y) { _, val in
            if let y = val { whiteYInput = String(format: "%.4f", y) }
        }
    }

    @ViewBuilder
    private func uniformityContent(_ s: UiSnapshotDTO) -> some View {
        GroupBox(s.t("uniformity-title")) {
            VStack(alignment: .leading, spacing: 12) {
                HStack(spacing: 12) {
                    Picker("", selection: Binding(
                        get: { Int(s.uniformity_side) },
                        set: { side in store.send(["type": "set_uniformity_grid_size", "side": side]) }
                    )) {
                        Text(s.t("uniformity-grid-9")).tag(3)
                        Text(s.t("uniformity-grid-25")).tag(5)
                    }
                    .pickerStyle(.segmented)
                    .frame(maxWidth: 280)

                    Spacer()

                    Text(String(
                        format: "Max ΔLum %.1f%% · Max ΔE %.2f · %@",
                        s.uniformity_max_lum_delta_pct,
                        s.uniformity_max_de,
                        s.uniformity_status
                    ))
                    .font(.callout.weight(.semibold).monospacedDigit())
                    .foregroundStyle(s.uniformity_passed ? Color.green : Color.secondary)
                }

                Text(s.t("uniformity-criterion"))
                    .font(.caption)
                    .foregroundStyle(.secondary)

                GeometryReader { geo in
                    let uW = max(geo.size.width, 280)
                    let uH: CGFloat = 320
                    DrawListCanvas(drawList: store.fetchChart("display_uniformity", width: Float(uW), height: Float(uH)))
                        .frame(width: uW, height: uH)
                        .contentShape(Rectangle())
                        .gesture(
                            DragGesture(minimumDistance: 0)
                                .onEnded { val in
                                    let side = max(Int(s.uniformity_side), 3)
                                    let col = min(max(Int((val.location.x / uW) * CGFloat(side)), 0), side - 1)
                                    let row = min(max(Int((val.location.y / uH) * CGFloat(side)), 0), side - 1)
                                    store.send(["type": "uniformity_select_cell", "row": row, "col": col])
                                }
                        )
                }
                .frame(height: 320)

                HStack(spacing: 10) {
                    Button("\(s.t("uniformity-measure-cell")) (\(s.uniformity_selected_row + 1),\(s.uniformity_selected_col + 1))") {
                        store.send("uniformity_measure_cell")
                    }
                    .buttonStyle(.borderedProminent)
                    Button(s.t("uniformity-measure-demo")) { store.send("uniformity_populate_demo") }
                    Button(s.t("uniformity-reset"), role: .destructive) { store.send("uniformity_reset") }
                }
            }
            .padding(8)
        }
    }

    private func wizardStageLabel(_ s: UiSnapshotDTO) -> String {
        switch s.auto_cal_stage {
        case "dispcal": return s.t("wizard-stage-dispcal")
        case "osd_confirm": return s.t("wizard-stage-osd-confirm")
        case "dispread": return s.t("wizard-stage-dispread")
        case "colprof": return s.t("wizard-stage-colprof")
        case "profcheck": return s.t("wizard-stage-profcheck")
        case "deploying": return s.t("wizard-stage-deploying")
        case "completed": return s.t("wizard-stage-completed")
        case "failed": return s.t("wizard-stage-failed")
        default: return s.t("wizard-stage-idle")
        }
    }

    @ViewBuilder
    private func calibrateContent(_ s: UiSnapshotDTO) -> some View {
        if !s.argyll_ready {
            GroupBox(s.t("onboarding-title")) {
                HStack(spacing: 12) {
                    Text(s.t("onboarding-body"))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                    Button(s.t("instruments-action-download")) { store.send("download_official_argyll") }
                        .buttonStyle(.borderedProminent)
                        .disabled(s.installing_argyll)
                    Button(s.t("nav-instruments")) { store.send(["type": "navigate", "route": "instruments"]) }
                }
                .padding(6)
            }
        }

        // 1. Hero Bento Deck: 1-Click Auto Calibration Wizard + Live CIE Gamut ABOVE THE FOLD
        HStack(alignment: .top, spacing: 14) {
            GroupBox(s.t("display-section-wizard")) {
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
                    ProgressView(value: Double(s.auto_cal_step_index), total: 5.0)
                    HStack(spacing: 10) {
                        Button(s.t("display-wizard-start")) { store.send("start_auto_calibration") }
                            .buttonStyle(.borderedProminent)
                            .disabled(s.live_job_running && s.auto_cal_stage != "osd_confirm")

                        if s.auto_cal_stage == "osd_confirm" {
                            Button(s.t("display-wizard-osd-done")) { store.send("confirm_osd_tuning_done") }
                                .buttonStyle(.borderedProminent)
                                .tint(.green)
                        }
                        if s.auto_cal_stage != "idle" && s.auto_cal_stage != "completed" {
                            Button(s.t("display-wizard-cancel"), role: .destructive) { store.send("cancel_auto_calibration") }
                        }
                        Spacer()
                        Text("\(s.auto_cal_step_index) / 5 · \(wizardStageLabel(s))")
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                    VStack(alignment: .leading, spacing: 6) {
                        Toggle(s.t("display-wizard-skip-osd"), isOn: Binding(
                            get: { s.skip_osd_tuning },
                            set: { v in store.send(["type": "set_skip_osd_tuning", "skip": v]) }
                        ))
                        Toggle(s.t("display-wizard-auto-deploy"), isOn: Binding(
                            get: { s.auto_deploy_on_pass },
                            set: { v in store.send(["type": "set_auto_deploy_on_pass", "enabled": v]) }
                        ))
                        Toggle(s.oled_panel_guard ? s.t("display-oled-on") : s.t("display-oled-off"), isOn: Binding(
                            get: { s.oled_panel_guard },
                            set: { _ in store.send("toggle_oled_guard") }
                        ))
                    }
                }
                .padding(6)
            }

            GroupBox(s.cie_use_uv_1976 ? "CIE 1976 u'v'" : "CIE 1931 xy") {
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Text(String(format: "%.1f%% sRGB · %.1f%% P3", s.srgb_coverage_pct, s.p3_coverage_pct))
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                        Spacer()
                        Picker("", selection: Binding(
                            get: { s.cie_use_uv_1976 },
                            set: { next in if next != s.cie_use_uv_1976 { store.send("toggle_cie_mode") } }
                        )) {
                            Text("xy").tag(false)
                            Text("u'v'").tag(true)
                        }
                        .pickerStyle(.segmented)
                        .frame(width: 92)
                    }
                    LiveChartView(store: store, kind: "display_cie", height: 214)
                }
                .padding(6)
            }
            .frame(maxWidth: 380)
        }

        // 3. Target Parameters (Native Pickers + Exact Custom K / CIE xy / nits / Gamma)
        GroupBox(s.t("display-section-target")) {
            VStack(alignment: .leading, spacing: 12) {
                Picker(s.t("display-target-preset"), selection: Binding(
                    get: { s.preset },
                    set: { p in store.send(["type": "apply_display_preset", "preset": p]) }
                )) {
                    Text(s.t("display-preset-srgb")).tag("srgb_d65")
                    Text(s.t("display-preset-p3")).tag("display_p3")
                    Text(s.t("display-preset-softproof")).tag("soft_proof_d50")
                    Text(s.t("display-preset-native")).tag("native")
                }
                .pickerStyle(.segmented)

                Grid(alignment: .leading, horizontalSpacing: 14, verticalSpacing: 10) {
                    GridRow {
                        Text(s.t("display-target-wp")).font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 6) {
                            TextField("6500", text: $kelvinInput)
                                .textFieldStyle(.roundedBorder)
                                .frame(width: 78)
                            Button("K") {
                                if let k = Int(kelvinInput) {
                                    store.send(["type": "set_display_white_point", "kelvin": k])
                                }
                            }
                            Button(s.t("curve-native")) {
                                store.send(["type": "set_display_white_point", "kelvin": NSNull()])
                            }
                        }
                        Text(s.t("display-target-xy")).font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 6) {
                            TextField("x", text: $whiteXInput).textFieldStyle(.roundedBorder).frame(width: 68)
                            TextField("y", text: $whiteYInput).textFieldStyle(.roundedBorder).frame(width: 68)
                            Button("xy") {
                                if let x = Double(whiteXInput), let y = Double(whiteYInput) {
                                    store.send(["type": "set_display_white_xy", "x": x, "y": y])
                                }
                            }
                        }
                    }

                    GridRow {
                        Text(s.t("display-target-lum")).font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 6) {
                            TextField("120", text: $nitsInput)
                                .textFieldStyle(.roundedBorder)
                                .frame(width: 78)
                            Button("cd/m²") {
                                if let n = Double(nitsInput) {
                                    store.send(["type": "set_display_luminance", "nits": n])
                                }
                            }
                            Button(s.t("curve-native")) {
                                store.send(["type": "set_display_luminance", "nits": NSNull()])
                            }
                        }
                        Text(s.t("display-target-curve")).font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 6) {
                            Picker("", selection: Binding(
                                get: { s.display_tone_curve.hasPrefix("gamma:") ? "gamma22" : s.display_tone_curve },
                                set: { code in store.send(["type": "set_display_tone_curve", "curve": code]) }
                            )) {
                                Text("Gamma 2.2").tag("gamma22")
                                Text("sRGB").tag("srgb")
                                Text("L*").tag("lstar")
                                Text("BT.1886").tag("bt1886")
                                Text(s.t("curve-pq")).tag("pq")
                                Text(s.t("curve-hlg")).tag("hlg")
                                Text(s.t("curve-native")).tag("native")
                            }
                            .frame(width: 132)
                            TextField("2.2", text: $customGammaInput).textFieldStyle(.roundedBorder).frame(width: 52)
                            Button("γ") {
                                if let g = Double(customGammaInput) {
                                    store.send(["type": "set_display_custom_gamma", "gamma": g])
                                }
                            }
                        }
                    }

                    GridRow {
                        Text(s.t("display-target-quality")).font(.caption).foregroundStyle(.secondary)
                        Picker("", selection: Binding(
                            get: { s.display_quality },
                            set: { q in store.send(["type": "set_display_quality", "quality": q]) }
                        )) {
                            Text(s.t("display-quality-low")).tag("low")
                            Text(s.t("display-quality-medium")).tag("medium")
                            Text(s.t("display-quality-high")).tag("high")
                        }
                        .frame(width: 140)
                        Text(s.t("display-mode-flag")).font(.caption).foregroundStyle(.secondary)
                        Picker("", selection: Binding(
                            get: { s.display_mode_flag },
                            set: { m in store.send(["type": "set_display_mode_flag", "mode": m]) }
                        )) {
                            Text("Auto").tag("")
                            Text("LCD (-yl)").tag("l")
                            Text("CRT/OLED (-yc)").tag("c")
                            Text("Refresh (-yr)").tag("r")
                        }
                        .frame(width: 150)
                    }

                    GridRow {
                        Text(s.t("display-patch-count")).font(.caption).foregroundStyle(.secondary)
                        Picker("", selection: Binding(
                            get: { Int(s.display_patch_count) },
                            set: { n in store.send(["type": "set_display_patch_count", "count": n]) }
                        )) {
                            Text("32").tag(32)
                            Text("64").tag(64)
                            Text("128").tag(128)
                            Text("256").tag(256)
                            Text("512").tag(512)
                        }
                        .frame(width: 140)
                        Text(s.t("display-colprof-algo")).font(.caption).foregroundStyle(.secondary)
                        Picker("", selection: Binding(
                            get: { s.display_colprof_algorithm },
                            set: { a in store.send(["type": "set_display_colprof_algorithm", "algorithm": a]) }
                        )) {
                            Text("Single Curve+Matrix (-as)").tag("single_curve_matrix")
                            Text("Curves+Matrix (-ag)").tag("curves_matrix")
                            Text("XYZ LUT (-ax)").tag("xyz_lut")
                            Text("Lab LUT (-al)").tag("lab_lut")
                        }
                        .frame(width: 190)
                    }

                    GridRow {
                        Text(s.t("display-verify-standard")).font(.caption).foregroundStyle(.secondary)
                        Picker("", selection: Binding(
                            get: { s.verification_standard },
                            set: { st in store.send(["type": "set_verification_standard", "standard": st]) }
                        )) {
                            Text("ISO 12646").tag("iso12646")
                            Text("sRGB").tag("srgb")
                            Text("Display P3").tag("display_p3")
                            Text("Rec.709 / BT.1886").tag("rec709_bt1886")
                            Text("ISO 12647 / FOGRA").tag("iso12647_fogra")
                        }
                        .frame(width: 170)
                        Text("CCSS / CCMX").font(.caption).foregroundStyle(.secondary)
                        HStack(spacing: 6) {
                            Button(s.t("display-ccss-import")) {
                                if let p = openPanelPath(title: s.t("display-ccss-import"), extensions: ["ccss", "ccmx"]) {
                                    store.send(["type": "import_display_ccss", "path": p])
                                }
                            }
                            Button(s.t("display-ccmx-live")) { store.send("start_live_ccxxmake") }
                            Button(s.t("display-oeminst")) { store.send("start_live_oeminst") }
                            if s.display_ccss_path != nil {
                                Button(s.t("display-ccss-clear")) { store.send("clear_display_ccss") }
                            }
                        }
                    }
                }

                Toggle(s.t("display-independent-verify"), isOn: Binding(
                    get: { s.independent_verification },
                    set: { v in store.send(["type": "set_independent_verification", "enabled": v]) }
                ))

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

        // 4. Manual Step Pipeline
        GroupBox(s.t("display-section-pipeline")) {
            VStack(alignment: .leading, spacing: 10) {
                HStack(spacing: 8) {
                    Button(s.t("display-step-dispcal")) { store.send("start_live_dispcal") }
                    Button(s.t("display-step-dispread")) { store.send("start_live_dispread") }
                    Button(s.t("display-step-colprof")) { store.send("start_live_display_colprof") }
                    Button(s.t("display-step-profcheck")) { store.send("start_live_display_profcheck") }
                    Button(s.t("display-bypass-now")) { store.send("execute_calibration_bypass") }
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

        // 5. 1D VCGT / TRC Curve (CIE Gamut is already elevated in the Hero Bento Deck above!)
        GroupBox("1D VCGT / TRC") {
            LiveChartView(store: store, kind: "display_trc", height: 220)
                .padding(4)
        }

        // 6. Verification & History Drift
        GroupBox(s.t("display-section-verify")) {
            VStack(alignment: .leading, spacing: 10) {
                Text(s.verify_worst_patch.isEmpty ? s.t("verify-pending") : String(format: "ΔE2000 %.2f · P95 %.2f · Max %.2f (%@) · %@",
                            s.verify_mean_de, s.verify_p95_de, s.verify_max_de, s.verify_worst_patch,
                            s.verify_passed ? s.t("verify-pass") : s.t("verify-fail")))
                    .font(.callout.monospacedDigit())
                LiveChartView(store: store, kind: "delta_e_heatmap", height: 112)
                LiveChartView(store: store, kind: "history_trend", height: 134)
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
                    Button(s.t("display-export-verify-csv")) {
                        if let p = savePanelPath(title: s.t("display-export-verify-csv"), defaultName: "achroma-patches.csv") {
                            store.send(["type": "export_verification_csv", "path": p])
                        }
                    }
                    Button(s.t("display-export-verify-json")) {
                        if let p = savePanelPath(title: s.t("display-export-verify-json"), defaultName: "achroma-verification.json") {
                            store.send(["type": "export_verification_json", "path": p])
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
}

struct PrinterDetailView: View {
    @ObservedObject var store: AchromaStore
    @State private var projectNameDraft: String = ""

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                HStack(spacing: 12) {
                    KpiTile(label: s.t("printer-paper-size"), value: "\(s.printer_paper_size) · \(s.printer_pages)p")
                    KpiTile(label: s.t("kpi-patches"), value: "\(s.printer_total_patches) (\(s.printer_rows_per_page)×\(s.printer_cols_per_row))")
                    KpiTile(label: s.t("kpi-space"), value: s.printer_color_space.uppercased())
                    KpiTile(label: s.t("kpi-progress"), value: "\(s.printer_active_row_label) (\(s.printer_completed_rows)/\(s.printer_rows_per_page))")
                }

                GroupBox(s.t("printer-section-chart")) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            TextField(s.t("printer-title"), text: $projectNameDraft)
                                .textFieldStyle(.roundedBorder)
                                .onSubmit {
                                    store.send(["type": "set_printer_project_name", "name": projectNameDraft])
                                }
                            Button(s.t("spot-apply-recommended")) {
                                store.send(["type": "set_printer_project_name", "name": projectNameDraft])
                            }
                        }
                        .onAppear { projectNameDraft = s.printer_project_name }
                        .onChange(of: s.printer_project_name) { _, v in projectNameDraft = v }

                        HStack(spacing: 14) {
                            Picker(s.t("printer-color-space"), selection: Binding(
                                get: { s.printer_color_space.lowercased() },
                                set: { code in store.send(["type": "set_printer_color_space", "space": code]) }
                            )) {
                                Text("RGB").tag("rgb")
                                Text("CMYK").tag("cmyk")
                                Text(s.t("color-space-gray")).tag("grayscale")
                            }
                            .frame(width: 160)

                            Picker(s.t("printer-paper-size"), selection: Binding(
                                get: { s.printer_paper_size },
                                set: { p in store.send(["type": "set_printer_paper_size", "paper": p]) }
                            )) {
                                Text("A4").tag("A4")
                                Text("Letter").tag("Letter")
                                Text("A3").tag("A3")
                            }
                            .frame(width: 140)

                            Picker(s.t("printer-instrument"), selection: Binding(
                                get: { s.printer_instrument_code },
                                set: { code in store.send(["type": "set_printer_instrument", "instrument": code]) }
                            )) {
                                Text("i1Pro").tag("i1")
                                Text("ColorMunki").tag("CM")
                                Text("SpyderPrint").tag("SP")
                            }
                            .frame(width: 170)
                        }

                        HStack(spacing: 14) {
                            Picker(s.t("printer-patches"), selection: Binding(
                                get: { Int(s.printer_total_patches) },
                                set: { n in store.send(["type": "set_printer_patch_count", "count": n]) }
                            )) {
                                Text("210").tag(210)
                                Text("480").tag(480)
                                Text("960").tag(960)
                            }
                            .frame(width: 140)

                            Picker(s.t("printer-illuminant"), selection: Binding(
                                get: { s.printer_illuminant },
                                set: { ill in store.send(["type": "set_printer_illuminant", "illuminant": ill]) }
                            )) {
                                Text("D50").tag("D50")
                                Text("D65").tag("D65")
                            }
                            .frame(width: 140)

                            Toggle(s.t("printer-fwa-toggle"), isOn: Binding(
                                get: { s.printer_fwa },
                                set: { enabled in store.send(["type": "set_printer_fwa", "enabled": enabled]) }
                            ))
                        }

                        if s.printer_color_space.lowercased() == "cmyk" {
                            Stepper(
                                "\(s.t("printer-ink-limit")): \(s.printer_ink_limit)%",
                                value: Binding(
                                    get: { Int(s.printer_ink_limit) },
                                    set: { v in store.send(["type": "set_printer_ink_limit", "limit": v]) }
                                ),
                                in: 180...400,
                                step: 10
                            )
                            .frame(maxWidth: 320)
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
                        Text(s.t("printer-rescan-row-hint"))
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        let gridH: CGFloat = 220
                        LiveChartView(store: store, kind: "printer_strips", height: gridH)
                            .contentShape(Rectangle())
                            .gesture(
                                DragGesture(minimumDistance: 0)
                                    .onEnded { val in
                                        let rows = max(Int(s.printer_rows_per_page), 1)
                                        let pad: CGFloat = 10.0
                                        let frac = min(max((val.location.y - pad) / (gridH - pad * 2.0), 0), 0.999)
                                        let rowIdx = Int(frac * CGFloat(rows))
                                        store.send(["type": "printer_select_row_for_rescan", "row": rowIdx])
                                    }
                            )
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
    @State private var lastPanLocation: CGPoint? = nil
    private let stageW: CGFloat = 560
    private let stageH: CGFloat = 350

    private func targetCode(for kind: String) -> String {
        switch kind {
        case "It871Transmissive": return "it8_7_1"
        case "ColorChecker24": return "cc24"
        case "ColorCheckerSg": return "ccsg"
        default: return "it8_7_2"
        }
    }

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox(s.t("scanner-section-target")) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("\(s.scanner_image_label) · \(s.scanner_image_width)×\(s.scanner_image_height) \(s.scanner_image_bpp)-bit · \(s.scanner_target_cht) · Zoom \(Int(s.scanner_zoom * 100))% · Margin \(Int(s.scanner_inner_shrink * 100))%")
                            .font(.callout.monospacedDigit())
                        if !s.scanner_flagged_patches.isEmpty {
                            Text("\(s.t("kpi-outliers")): \(s.scanner_flagged_patches.joined(separator: ", "))")
                                .font(.caption)
                                .foregroundStyle(.orange)
                        }
                        Text(s.scanner_clipped_pixels > 0
                            ? "\(s.t("scanner-clip-banner")) (\(s.scanner_clipped_pixels) px)"
                            : s.t("scanner-input-ok"))
                            .font(.caption)
                            .foregroundStyle(s.scanner_clipped_pixels > 0 ? Color.red : Color.secondary)
                        HStack(spacing: 10) {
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
                            Picker(s.t("scanner-target-label"), selection: Binding(
                                get: { targetCode(for: s.scanner_target_kind) },
                                set: { k in store.send(["type": "set_scanner_target", "kind": k]) }
                            )) {
                                Text("IT8.7/2").tag("it8_7_2")
                                Text("IT8.7/1").tag("it8_7_1")
                                Text("ColorChecker 24").tag("cc24")
                                Text("ColorChecker SG").tag("ccsg")
                            }
                            .frame(width: 210)
                        }
                        HStack(spacing: 8) {
                            Picker("", selection: Binding(
                                get: { s.scanner_pan_mode },
                                set: { pm in store.send(["type": "scanner_set_pan_mode", "pan_mode": pm]) }
                            )) {
                                Text(s.t("scanner-mode-corners")).tag(false)
                                Text(s.t("scanner-mode-pan")).tag(true)
                            }
                            .pickerStyle(.segmented)
                            .frame(width: 240)

                            Button(s.t("scanner-zoom-in")) { store.send(["type": "scanner_zoom_by", "factor": 1.25]) }
                            Button(s.t("scanner-zoom-out")) { store.send(["type": "scanner_zoom_by", "factor": 0.8]) }
                            Button(s.t("scanner-margin-down")) { store.send(["type": "adjust_scanner_shrink", "delta": -0.05]) }
                            Button(s.t("scanner-margin-up")) { store.send(["type": "adjust_scanner_shrink", "delta": 0.05]) }
                            Button(s.t("scanner-action-reset-view")) { store.send("scanner_reset_view") }
                        }
                        HStack(spacing: 8) {
                            Button(s.t("scanner-step-scanin")) { store.send("start_live_scanner_scanin") }
                            Button(s.t("scanner-step-colprof")) { store.send("start_live_scanner_colprof") }
                        }
                    }
                    .padding(6)
                }

                // Localized neutral surround ONLY for the optical 16-bit target stage & loupe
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
                                if s.scanner_pan_mode {
                                    if let prev = lastPanLocation {
                                        let span = max(0.15, min(1.0, 1.0 / max(1.0, Double(s.scanner_zoom))))
                                        let du = Float(-((val.location.x - prev.x) / stageW) * span)
                                        let dv = Float(-((val.location.y - prev.y) / stageH) * span)
                                        store.send(["type": "scanner_pan_by", "du": du, "dv": dv])
                                    }
                                    lastPanLocation = val.location
                                } else {
                                    let span = max(0.15, min(1.0, 1.0 / max(1.0, s.scanner_zoom)))
                                    let u0 = min(max(s.scanner_pan_u - span * 0.5, 0), 1 - span)
                                    let v0 = min(max(s.scanner_pan_v - span * 0.5, 0), 1 - span)
                                    let u = Float(min(max(Double(u0) + (val.location.x / stageW) * Double(span), 0), 1))
                                    let v = Float(min(max(Double(v0) + (val.location.y / stageH) * Double(span), 0), 1))
                                    let idx = activeDragCorner ?? nearestCorner(u: u, v: v, corners: s.scanner_corners_norm)
                                    activeDragCorner = idx
                                    store.send(["type": "scanner_move_corner", "index": idx, "u": u, "v": v, "dragging": true])
                                }
                            }
                            .onEnded { _ in
                                lastPanLocation = nil
                                if activeDragCorner != nil {
                                    activeDragCorner = nil
                                    store.send("scanner_end_drag")
                                }
                            }
                    )

                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 6) {
                            ForEach(Array(["TL", "TR", "BR", "BL"].enumerated()), id: \.offset) { idx, lbl in
                                if (s.scanner_active_corner ?? 0) == idx {
                                    Button(lbl) { store.send(["type": "scanner_select_corner", "index": idx]) }
                                        .buttonStyle(.borderedProminent)
                                } else {
                                    Button(lbl) { store.send(["type": "scanner_select_corner", "index": idx]) }
                                }
                            }
                        }
                        if let loupe = store.fetchLoupeImage(size: 148) {
                            Text(s.t("scanner-loupe-label"))
                                .font(.caption)
                                .foregroundStyle(.white.opacity(0.85))
                            Image(decorative: loupe, scale: 1.0)
                                .frame(width: 148, height: 148)
                                .clipShape(RoundedRectangle(cornerRadius: 8))
                        }
                    }
                }
                .padding(14)
                .background(Color(red: 0.11, green: 0.11, blue: 0.11), in: RoundedRectangle(cornerRadius: 12))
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

    private func swatchColor(_ rgb: [UInt8]) -> Color {
        guard rgb.count >= 3 else { return .gray }
        return Color(.sRGB, red: Double(rgb[0]) / 255.0, green: Double(rgb[1]) / 255.0, blue: Double(rgb[2]) / 255.0, opacity: 1.0)
    }

    var body: some View {
        let s = store.snapshot
        let lum = s.spot_xyz.count > 1 ? s.spot_xyz[1] : 0
        let xyStr = s.spot_xy.count >= 2 ? String(format: "%.4f, %.4f", s.spot_xy[0], s.spot_xy[1]) : "—"
        let uvStr = s.spot_uv.count >= 2 ? String(format: "%.4f, %.4f", s.spot_uv[0], s.spot_uv[1]) : "—"

        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                HStack(spacing: 12) {
                    KpiTile(label: s.t("spot-luminance"), value: String(format: "%.1f cd/m²", lum))
                    KpiTile(label: s.t("spot-cct"), value: String(format: "%.0f K", s.spot_cct_k))
                    KpiTile(label: s.t("spot-de"), value: s.spot_delta_e_ref.map { String(format: "%.2f", $0) } ?? "—")
                    KpiTile(label: s.t("spot-cri"), value: String(format: "Ra %.1f · R9 %.0f", s.spot_cri_ra, s.spot_cri_r9))
                }

                // Localized neutral surround ONLY for visual color swatch comparison
                HStack(spacing: 16) {
                    HStack(spacing: 2) {
                        VStack {
                            Spacer()
                            let mHex = s.spot_swatch_rgb.count >= 3
                                ? String(format: "#%02X%02X%02X", s.spot_swatch_rgb[0], s.spot_swatch_rgb[1], s.spot_swatch_rgb[2])
                                : ""
                            Text("\(s.t("spot-swatch-measured")) \(mHex)")
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .padding(.horizontal, 6)
                                .padding(.vertical, 4)
                                .background(.black.opacity(0.68), in: RoundedRectangle(cornerRadius: 5))
                                .foregroundStyle(.white)
                        }
                        .padding(6)
                        .frame(width: 146, height: 96)
                        .background(swatchColor(s.spot_swatch_rgb))

                        VStack {
                            Spacer()
                            let rText: String = {
                                if let r = s.spot_ref_swatch_rgb, r.count >= 3 {
                                    return String(format: "%@ #%02X%02X%02X", s.t("spot-swatch-reference"), r[0], r[1], r[2])
                                }
                                return s.t("spot-no-ref")
                            }()
                            Text(rText)
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .padding(.horizontal, 6)
                                .padding(.vertical, 4)
                                .background(.black.opacity(0.68), in: RoundedRectangle(cornerRadius: 5))
                                .foregroundStyle(.white)
                        }
                        .padding(6)
                        .frame(width: 146, height: 96)
                        .background(s.spot_ref_swatch_rgb.map(swatchColor) ?? Color(white: 0.22))
                    }
                    .clipShape(RoundedRectangle(cornerRadius: 8))

                    VStack(alignment: .leading, spacing: 6) {
                        Text("CIE 1931 xy: \(xyStr)   ·   CIE 1976 u'v': \(uvStr)")
                            .font(.callout.monospacedDigit())
                            .foregroundStyle(.white)
                        if s.spot_lab.count >= 3 {
                            Text(String(format: "CIE L*a*b*: %.2f, %+.2f, %+.2f   ·   %.0f lx",
                                        s.spot_lab[0], s.spot_lab[1], s.spot_lab[2], s.spot_lux))
                                .font(.caption.monospacedDigit())
                                .foregroundStyle(.white.opacity(0.8))
                        }
                        HStack(spacing: 10) {
                            Text("\(s.t("spot-ambient-advice")): \(Int(s.spot_recommended_nits)) cd/m²")
                                .font(.caption)
                                .foregroundStyle(.white.opacity(0.85))
                            Button(s.t("spot-apply-recommended")) { store.send("apply_recommended_luminance") }
                                .buttonStyle(.borderedProminent)
                                .controlSize(.small)
                        }
                    }
                    Spacer()
                }
                .padding(14)
                .background(Color(red: 0.11, green: 0.11, blue: 0.11), in: RoundedRectangle(cornerRadius: 12))

                GroupBox(s.t("spot-section-live")) {
                    VStack(alignment: .leading, spacing: 12) {
                        LiveChartView(store: store, kind: "spot_spd", height: 204)
                        HStack(spacing: 10) {
                            Button(s.t("spot-action-measure")) { store.send("spot_simulate_reading") }
                                .buttonStyle(.borderedProminent)
                            Button(s.t("spot-action-set-ref")) { store.send("spot_set_reference") }
                            Picker("", selection: Binding(
                                get: { s.spot_ambient_mode },
                                set: { next in if next != s.spot_ambient_mode { store.send("spot_toggle_ambient") } }
                            )) {
                                Text(s.t("spot-mode-emissive")).tag(false)
                                Text(s.t("spot-mode-ambient")).tag(true)
                            }
                            .pickerStyle(.segmented)
                            .frame(width: 150)
                            Toggle(s.t("spot-continuous"), isOn: Binding(
                                get: { s.spot_continuous_mode },
                                set: { _ in store.send("spot_toggle_continuous") }
                            ))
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
    @State private var profileFilter: String = ""

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Picker("", selection: Binding(
                    get: { s.profiles_subtab },
                    set: { tab in store.send(["type": "set_profiles_subtab", "tab": tab]) }
                )) {
                    Text(s.t("profiles-subtab-inspector")).tag("inspector")
                    Text(s.t("profiles-subtab-lut3d")).tag("lut3d")
                }
                .pickerStyle(.segmented)
                .frame(maxWidth: 420)

                if s.profiles_subtab == "lut3d" {
                    GroupBox(s.t("profiles-section-lut3d")) {
                        VStack(alignment: .leading, spacing: 12) {
                            Text(s.t("profiles-lut-note"))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                            HStack(spacing: 14) {
                                Picker(s.t("profiles-lut-source"), selection: Binding(
                                    get: { s.lut_source_space },
                                    set: { sp in store.send(["type": "set_lut_source_space", "space": sp]) }
                                )) {
                                    Text("Rec.709 (BT.1886)").tag("rec709")
                                    Text("sRGB").tag("srgb")
                                    Text("Display P3").tag("display_p3")
                                    Text("Adobe RGB").tag("adobe_rgb")
                                    Text("Rec.2020").tag("rec2020")
                                    Text("Rec.2020 PQ").tag("rec2020_pq")
                                }
                                .frame(width: 220)

                                Picker(s.t("profiles-lut-grid"), selection: Binding(
                                    get: { Int(s.lut_grid_size) },
                                    set: { sz in store.send(["type": "set_lut_grid_size", "size": sz]) }
                                )) {
                                    Text("17×17×17").tag(17)
                                    Text("33×33×33").tag(33)
                                    Text("65×65×65").tag(65)
                                }
                                .frame(width: 170)

                                Picker(s.t("profiles-lut-intent"), selection: Binding(
                                    get: { s.lut_intent },
                                    set: { intent in store.send(["type": "set_lut_intent", "intent": intent]) }
                                )) {
                                    Text(s.t("intent-perceptual")).tag("perceptual")
                                    Text(s.t("intent-relative")).tag("relative")
                                    Text(s.t("intent-absolute")).tag("absolute")
                                }
                                .frame(width: 200)
                            }
                            Button(s.t("profiles-lut-export")) {
                                let defName = "\(s.lut_source_space)_to_\(s.lut_grid_size)cube.cube"
                                if let p = savePanelPath(title: s.t("profiles-lut-export"), defaultName: defName) {
                                    store.send(["type": "export_cube_lut", "path": p])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                        }
                        .padding(8)
                    }
                } else {
                    GroupBox(s.t("profiles-section-inspector")) {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("\(s.profile_selected_label) · ICC \(s.profile_icc_version) · \(s.profile_class) / \(s.profile_color_space) · \(s.profile_rendering_intent) · \(s.profile_size_bytes) B · VCGT: \(s.profile_has_vcgt ? "✓" : "—") · MHC2: \(s.profile_has_mhc2 ? "✓" : "—")")
                                .font(.callout.monospacedDigit())
                            let metaParts: [String] = [
                                s.profile_cct_k.map { String(format: "WP %.0f K", $0) },
                                s.profile_srgb_pct.map { String(format: "sRGB %.1f%%", $0) },
                                s.profile_p3_pct.map { String(format: "P3 %.1f%%", $0) },
                                s.profile_adobe_pct.map { String(format: "AdobeRGB %.1f%%", $0) },
                                s.profile_rec2020_pct.map { String(format: "Rec.2020 %.1f%%", $0) },
                            ].compactMap { $0 }
                            if !metaParts.isEmpty {
                                Text(metaParts.joined(separator: " · "))
                                    .font(.caption.monospacedDigit())
                                    .foregroundStyle(.secondary)
                            }
                            if !s.profile_tags.isEmpty {
                                Text("\(s.t("profiles-tags-label")): \(s.profile_tags.joined(separator: ", "))")
                                    .font(.caption2.monospaced())
                                    .foregroundStyle(.secondary)
                            }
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
                                Spacer()
                                let cmpSel: String = {
                                    guard let lbl = s.profile_compare_label else { return "none" }
                                    if lbl.contains("sRGB") { return "srgb" }
                                    if lbl.contains("P3") { return "p3" }
                                    return "custom"
                                }()
                                Picker("", selection: Binding(
                                    get: { cmpSel },
                                    set: { next in
                                        switch next {
                                        case "srgb": store.send("set_compare_builtin_srgb")
                                        case "p3": store.send("set_compare_builtin_p3")
                                        default: store.send("clear_compare_profile")
                                        }
                                    }
                                )) {
                                    Text(s.t("profiles-action-clear-compare")).tag("none")
                                    Text("sRGB").tag("srgb")
                                    Text("Display P3").tag("p3")
                                }
                                .pickerStyle(.segmented)
                                .frame(width: 240)
                            }
                        }
                        .padding(6)
                    }

                    HStack(spacing: 14) {
                        GroupBox(s.t("profiles-section-gamut")) {
                            LiveChartView(store: store, kind: "profile_dual_cie", height: 225)
                        }
                        GroupBox("1D TRC / VCGT") {
                            LiveChartView(store: store, kind: "profile_trc", height: 225)
                        }
                    }

                    if !s.installed_profiles.isEmpty {
                        GroupBox(s.t("profiles-section-dirs")) {
                            VStack(alignment: .leading, spacing: 6) {
                                TextField(s.t("profiles-search-placeholder"), text: $profileFilter)
                                    .textFieldStyle(.roundedBorder)
                                let q = profileFilter.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
                                let filtered = s.installed_profiles.filter {
                                    q.isEmpty || URL(fileURLWithPath: $0).lastPathComponent.lowercased().contains(q)
                                }
                                ForEach(filtered.prefix(40), id: \.self) { path in
                                    let name = URL(fileURLWithPath: path).lastPathComponent
                                    HStack {
                                        Text(name).font(.caption)
                                        Spacer()
                                        Button(name == s.profile_selected_label ? s.t("action-active") : s.t("action-inspect")) {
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
                            HStack(spacing: 8) {
                                Button(s.t("profiles-deploy-action")) { store.send("deploy_selected_profile") }
                                    .buttonStyle(.borderedProminent)
                                Button(s.t("profiles-deploy-bypass")) { store.send("execute_calibration_bypass") }
                            }
                        }
                        .padding(6)
                    }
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

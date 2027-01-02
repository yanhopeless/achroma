import SwiftUI
import UIKit
import UniformTypeIdentifiers

struct IOSKpiChip: View {
    let label: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(label).font(.caption2).foregroundStyle(.secondary)
            Text(value).font(.headline.monospacedDigit())
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 10))
    }
}

struct IOSSpotView: View {
    @ObservedObject var store: AchromaIOSStore

    private func swatchColor(_ rgb: [UInt8]) -> Color {
        guard rgb.count >= 3 else { return Color(white: 0.28) }
        return Color(.sRGB, red: Double(rgb[0]) / 255.0, green: Double(rgb[1]) / 255.0, blue: Double(rgb[2]) / 255.0, opacity: 1.0)
    }

    var body: some View {
        let s = store.snapshot
        let lum = s.spot_xyz.count > 1 ? s.spot_xyz[1] : 0
        let xyStr = s.spot_xy.count >= 2 ? String(format: "%.4f, %.4f", s.spot_xy[0], s.spot_xy[1]) : "—"
        let uvStr = s.spot_uv.count >= 2 ? String(format: "%.4f, %.4f", s.spot_uv[0], s.spot_uv[1]) : "—"

        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                HStack(spacing: 10) {
                    IOSKpiChip(label: s.t("spot-luminance"), value: String(format: "%.1f cd/m²", lum))
                    IOSKpiChip(label: s.t("spot-cct"), value: String(format: "%.0f K", s.spot_cct_k))
                }
                HStack(spacing: 10) {
                    IOSKpiChip(label: s.t("spot-de"), value: s.spot_delta_e_ref.map { String(format: "%.2f", $0) } ?? "—")
                    IOSKpiChip(label: s.t("spot-cri"), value: String(format: "Ra %.1f · R9 %.0f", s.spot_cri_ra, s.spot_cri_r9))
                }

                // Localized neutral swatch comparison frame (#1C1C1C)
                VStack(alignment: .leading, spacing: 10) {
                    HStack(spacing: 2) {
                        ZStack(alignment: .bottomLeading) {
                            swatchColor(s.spot_swatch_rgb)
                            let mHex = s.spot_swatch_rgb.count >= 3
                                ? String(format: "#%02X%02X%02X", s.spot_swatch_rgb[0], s.spot_swatch_rgb[1], s.spot_swatch_rgb[2])
                                : ""
                            Text("\(s.t("spot-swatch-measured")) \(mHex)")
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .padding(.horizontal, 6)
                                .padding(.vertical, 4)
                                .background(.black.opacity(0.68), in: RoundedRectangle(cornerRadius: 5))
                                .foregroundStyle(.white)
                                .padding(7)
                        }
                        .frame(maxWidth: .infinity, minHeight: 88)

                        ZStack(alignment: .bottomLeading) {
                            s.spot_ref_swatch_rgb.map(swatchColor) ?? Color(white: 0.22)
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
                                .padding(7)
                        }
                        .frame(maxWidth: .infinity, minHeight: 88)
                    }
                    .clipShape(RoundedRectangle(cornerRadius: 8))

                    Text("xy \(xyStr) · u'v' \(uvStr) · \(Int(s.spot_lux)) lx")
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.white.opacity(0.9))

                    HStack {
                        Text("\(s.t("spot-ambient-advice")): \(Int(s.spot_recommended_nits)) cd/m²")
                            .font(.caption)
                            .foregroundStyle(.white.opacity(0.85))
                        Spacer()
                        Button(s.t("spot-apply-recommended")) { store.send("apply_recommended_luminance") }
                            .buttonStyle(.borderedProminent)
                            .controlSize(.small)
                    }
                }
                .padding(14)
                .background(Color(red: 0.11, green: 0.11, blue: 0.11), in: RoundedRectangle(cornerRadius: 12))

                VStack(alignment: .leading, spacing: 10) {
                    Text(s.t("spot-section-live")).font(.headline)
                    IOSLiveChartView(store: store, kind: "spot_spd", height: 190)
                    HStack(spacing: 8) {
                        Button(s.t("spot-action-measure")) { store.send("spot_simulate_reading") }
                            .buttonStyle(.borderedProminent)
                        Button(s.t("spot-action-set-ref")) { store.send("spot_set_reference") }
                            .buttonStyle(.bordered)
                    }
                    Picker("", selection: Binding(
                        get: { s.spot_ambient_mode },
                        set: { next in if next != s.spot_ambient_mode { store.send("spot_toggle_ambient") } }
                    )) {
                        Text(s.t("spot-mode-emissive")).tag(false)
                        Text(s.t("spot-mode-ambient")).tag(true)
                    }
                    .pickerStyle(.segmented)
                    Toggle(s.t("spot-continuous"), isOn: Binding(
                        get: { s.spot_continuous_mode },
                        set: { _ in store.send("spot_toggle_continuous") }
                    ))
                }
                .padding(14)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
            }
            .padding(16)
        }
    }
}

struct IOSDisplayView: View {
    @ObservedObject var store: AchromaIOSStore
    @State private var exportDoc: AchromaExportDocument? = nil
    @State private var exportFilename: String = "achroma-report.html"
    @State private var exportType: UTType = .html
    @State private var showExporter: Bool = false

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Picker("", selection: Binding(
                    get: { s.display_subtab },
                    set: { tab in store.send(["type": "set_display_subtab", "tab": tab]) }
                )) {
                    Text(s.t("display-subtab-calibrate")).tag("calibrate")
                    Text(s.t("display-subtab-uniformity")).tag("uniformity")
                }
                .pickerStyle(.segmented)

                if s.display_subtab == "uniformity" {
                    uniformityCard(s)
                } else {
                    calibrateCards(s)
                }
            }
            .padding(16)
        }
        .fileExporter(
            isPresented: $showExporter,
            document: exportDoc ?? AchromaExportDocument(),
            contentType: exportType,
            defaultFilename: exportFilename
        ) { _ in }
    }

    @ViewBuilder
    private func uniformityCard(_ s: UiSnapshotDTO) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(s.t("uniformity-title")).font(.headline)
            Picker("", selection: Binding(
                get: { Int(s.uniformity_side) },
                set: { side in store.send(["type": "set_uniformity_grid_size", "side": side]) }
            )) {
                Text(s.t("uniformity-grid-9")).tag(3)
                Text(s.t("uniformity-grid-25")).tag(5)
            }
            .pickerStyle(.segmented)

            Text(String(
                format: "Max ΔLum %.1f%% · Max ΔE %.2f · %@",
                s.uniformity_max_lum_delta_pct,
                s.uniformity_max_de,
                s.uniformity_status
            ))
            .font(.subheadline.weight(.semibold).monospacedDigit())

            GeometryReader { geo in
                let w = max(geo.size.width, 200)
                let h: CGFloat = 260
                IOSDrawListCanvas(drawList: store.fetchChart("display_uniformity", width: Float(w), height: Float(h)))
                    .frame(width: w, height: h)
                    .contentShape(Rectangle())
                    .gesture(
                        DragGesture(minimumDistance: 0)
                            .onEnded { val in
                                let side = max(Int(s.uniformity_side), 3)
                                let col = min(max(Int((val.location.x / w) * CGFloat(side)), 0), side - 1)
                                let row = min(max(Int((val.location.y / h) * CGFloat(side)), 0), side - 1)
                                store.send(["type": "uniformity_select_cell", "row": row, "col": col])
                            }
                    )
            }
            .frame(height: 260)

            HStack(spacing: 8) {
                Button("\(s.t("uniformity-measure-cell")) (\(s.uniformity_selected_row + 1),\(s.uniformity_selected_col + 1))") {
                    store.send("uniformity_measure_cell")
                }
                .buttonStyle(.borderedProminent)
                Button(s.t("uniformity-measure-demo")) { store.send("uniformity_populate_demo") }
                    .buttonStyle(.bordered)
                Button(s.t("uniformity-reset"), role: .destructive) { store.send("uniformity_reset") }
                    .buttonStyle(.bordered)
            }
        }
        .padding(14)
        .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }

    @ViewBuilder
    private func calibrateCards(_ s: UiSnapshotDTO) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(s.t("display-section-device")).font(.headline)
            Text(s.primary_display).font(.subheadline).foregroundStyle(.secondary)
            Toggle(s.oled_panel_guard ? s.t("display-oled-on") : s.t("display-oled-off"), isOn: Binding(
                get: { s.oled_panel_guard },
                set: { _ in store.send("toggle_oled_guard") }
            ))
            Picker(s.t("display-target-preset"), selection: Binding(
                get: { s.preset },
                set: { p in store.send(["type": "apply_display_preset", "preset": p]) }
            )) {
                Text("sRGB").tag("srgb_d65")
                Text("P3").tag("display_p3")
                Text("D50").tag("soft_proof_d50")
                Text(s.t("curve-native")).tag("native")
            }
            .pickerStyle(.segmented)
            Picker(s.t("display-target-quality"), selection: Binding(
                get: { s.display_quality },
                set: { q in store.send(["type": "set_display_quality", "quality": q]) }
            )) {
                Text(s.t("display-quality-low")).tag("low")
                Text(s.t("display-quality-medium")).tag("medium")
                Text(s.t("display-quality-high")).tag("high")
            }
            .pickerStyle(.segmented)
        }
        .padding(14)
        .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))

        VStack(alignment: .leading, spacing: 10) {
            Text(String(format: "CIE · %.1f%% sRGB · %.1f%% P3 · ΔE %@", s.srgb_coverage_pct, s.p3_coverage_pct,
                        s.verify_worst_patch.isEmpty ? s.t("verify-pending") : String(format: "%.2f", s.verify_mean_de)))
                .font(.headline.monospacedDigit())
            IOSLiveChartView(store: store, kind: "display_cie", height: 210)
            IOSLiveChartView(store: store, kind: "display_trc", height: 176)
            IOSLiveChartView(store: store, kind: "delta_e_heatmap", height: 108)
            IOSLiveChartView(store: store, kind: "history_trend", height: 130)
            HStack(spacing: 8) {
                Button(s.t("display-action-record-history")) { store.send("record_calibration_snapshot") }
                    .buttonStyle(.borderedProminent)
                Button("HTML") {
                    if let data = store.generateExportData(commandType: "export_html_report", tempName: "achroma-report.html") {
                        exportDoc = AchromaExportDocument(data: data)
                        exportFilename = "achroma-report.html"
                        exportType = .html
                        showExporter = true
                    }
                }
                .buttonStyle(.bordered)
                Button("CSV") {
                    if let data = store.generateExportData(commandType: "export_history_csv", tempName: "achroma-history.csv") {
                        exportDoc = AchromaExportDocument(data: data)
                        exportFilename = "achroma-history.csv"
                        exportType = .commaSeparatedText
                        showExporter = true
                    }
                }
                .buttonStyle(.bordered)
                Picker("", selection: Binding(
                    get: { s.cie_use_uv_1976 },
                    set: { next in if next != s.cie_use_uv_1976 { store.send("toggle_cie_mode") } }
                )) {
                    Text("xy").tag(false)
                    Text("u'v'").tag(true)
                }
                .pickerStyle(.segmented)
                .frame(width: 96)
            }
        }
        .padding(14)
        .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
    }
}

struct IOSProfilesView: View {
    @ObservedObject var store: AchromaIOSStore
    @State private var importKind: String = "primary"
    @State private var showImporter: Bool = false
    @State private var lutDoc: AchromaExportDocument? = nil
    @State private var showLutExporter: Bool = false

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Picker("", selection: Binding(
                    get: { s.profiles_subtab },
                    set: { tab in store.send(["type": "set_profiles_subtab", "tab": tab]) }
                )) {
                    Text(s.t("profiles-subtab-inspector")).tag("inspector")
                    Text(s.t("profiles-subtab-lut3d")).tag("lut3d")
                }
                .pickerStyle(.segmented)

                if s.profiles_subtab == "lut3d" {
                    VStack(alignment: .leading, spacing: 12) {
                        Text(s.t("profiles-section-lut3d")).font(.headline)
                        Text(s.t("profiles-lut-note")).font(.caption).foregroundStyle(.secondary)
                        Picker(s.t("profiles-lut-source"), selection: Binding(
                            get: { s.lut_source_space },
                            set: { sp in store.send(["type": "set_lut_source_space", "space": sp]) }
                        )) {
                            Text("Rec.709").tag("rec709")
                            Text("sRGB").tag("srgb")
                            Text("P3").tag("display_p3")
                            Text("Adobe RGB").tag("adobe_rgb")
                            Text("Rec.2020").tag("rec2020")
                            Text("Rec.2020 PQ").tag("rec2020_pq")
                        }
                        .pickerStyle(.menu)

                        Picker(s.t("profiles-lut-grid"), selection: Binding(
                            get: { Int(s.lut_grid_size) },
                            set: { sz in store.send(["type": "set_lut_grid_size", "size": sz]) }
                        )) {
                            Text("17³").tag(17)
                            Text("33³").tag(33)
                            Text("65³").tag(65)
                        }
                        .pickerStyle(.segmented)

                        Picker(s.t("profiles-lut-intent"), selection: Binding(
                            get: { s.lut_intent },
                            set: { intent in store.send(["type": "set_lut_intent", "intent": intent]) }
                        )) {
                            Text(s.t("intent-perceptual")).tag("perceptual")
                            Text(s.t("intent-relative")).tag("relative")
                            Text(s.t("intent-absolute")).tag("absolute")
                        }
                        .pickerStyle(.segmented)

                        Button(s.t("profiles-lut-export")) {
                            if let data = store.generateExportData(commandType: "export_cube_lut", tempName: "achroma_3dlut.cube") {
                                lutDoc = AchromaExportDocument(data: data)
                                showLutExporter = true
                            }
                        }
                        .buttonStyle(.borderedProminent)
                    }
                    .padding(14)
                    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
                } else {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(s.t("profiles-section-inspector")).font(.headline)
                        Text("\(s.profile_selected_label) · ICC \(s.profile_icc_version) · \(s.profile_class)/\(s.profile_color_space) · \(s.profile_rendering_intent) · \(s.profile_size_bytes) B")
                            .font(.caption.monospacedDigit())
                            .foregroundStyle(.secondary)
                        HStack(spacing: 8) {
                            Button(s.t("profiles-action-import")) {
                                importKind = "primary"
                                showImporter = true
                            }
                            .buttonStyle(.borderedProminent)
                            Button(s.t("profiles-action-import-compare")) {
                                importKind = "compare"
                                showImporter = true
                            }
                            .buttonStyle(.bordered)
                        }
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
                        IOSLiveChartView(store: store, kind: "profile_dual_cie", height: 210)
                        IOSLiveChartView(store: store, kind: "profile_trc", height: 174)
                    }
                    .padding(14)
                    .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
                }
            }
            .padding(16)
        }
        .fileImporter(isPresented: $showImporter, allowedContentTypes: [.data]) { result in
            if case let .success(url) = result,
               let staged = store.stageImportedFile(url: url, tempName: importKind == "compare" ? "compare.icc" : "primary.icc") {
                let cmd = importKind == "compare" ? "import_compare_profile" : "import_profile"
                store.send(["type": cmd, "path": staged])
            }
        }
        .fileExporter(
            isPresented: $showLutExporter,
            document: lutDoc ?? AchromaExportDocument(),
            contentType: .plainText,
            defaultFilename: "\(s.lut_source_space)_\(s.lut_grid_size)cube.cube"
        ) { _ in }
    }
}

struct IOSScannerView: View {
    @ObservedObject var store: AchromaIOSStore
    @State private var activeCorner: Int? = nil
    @State private var lastPan: CGPoint? = nil
    @State private var importType: String = "tiff"
    @State private var showImporter: Bool = false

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
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 10) {
                    Text(s.t("scanner-section-target")).font(.headline)
                    Text("\(s.scanner_image_label) · \(s.scanner_image_width)×\(s.scanner_image_height) \(s.scanner_image_bpp)-bit · Zoom \(Int(s.scanner_zoom * 100))%")
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.secondary)
                    Text(s.scanner_clipped_pixels > 0
                        ? "\(s.t("scanner-clip-banner")) (\(s.scanner_clipped_pixels) px)"
                        : s.t("scanner-input-ok"))
                        .font(.caption2)
                        .foregroundStyle(s.scanner_clipped_pixels > 0 ? Color.red : Color.secondary)
                    HStack(spacing: 8) {
                        Button(s.t("scanner-action-import-tiff")) { importType = "tiff"; showImporter = true }
                            .buttonStyle(.borderedProminent)
                        Button(s.t("scanner-action-import-ref")) { importType = "ref"; showImporter = true }
                            .buttonStyle(.bordered)
                        Picker(s.t("scanner-target-label"), selection: Binding(
                            get: { targetCode(for: s.scanner_target_kind) },
                            set: { k in store.send(["type": "set_scanner_target", "kind": k]) }
                        )) {
                            Text("IT8.7/2").tag("it8_7_2")
                            Text("IT8.7/1").tag("it8_7_1")
                            Text("CC 24").tag("cc24")
                            Text("CC SG").tag("ccsg")
                        }
                        .pickerStyle(.menu)
                    }
                    Picker("", selection: Binding(
                        get: { s.scanner_pan_mode },
                        set: { pm in store.send(["type": "scanner_set_pan_mode", "pan_mode": pm]) }
                    )) {
                        Text(s.t("scanner-mode-corners")).tag(false)
                        Text(s.t("scanner-mode-pan")).tag(true)
                    }
                    .pickerStyle(.segmented)
                    HStack(spacing: 8) {
                        Button(s.t("scanner-zoom-in")) { store.send(["type": "scanner_zoom_by", "factor": 1.25]) }.buttonStyle(.bordered)
                        Button(s.t("scanner-zoom-out")) { store.send(["type": "scanner_zoom_by", "factor": 0.8]) }.buttonStyle(.bordered)
                        Button(s.t("scanner-margin-down")) { store.send(["type": "adjust_scanner_shrink", "delta": -0.05]) }.buttonStyle(.bordered)
                        Button(s.t("scanner-margin-up")) { store.send(["type": "adjust_scanner_shrink", "delta": 0.05]) }.buttonStyle(.bordered)
                        Button(s.t("scanner-action-reset-view")) { store.send("scanner_reset_view") }.buttonStyle(.bordered)
                    }
                }
                .padding(14)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))

                // Localized neutral surround ONLY for optical 16-bit target viewport
                VStack(alignment: .leading, spacing: 10) {
                    GeometryReader { geo in
                        let w = max(geo.size.width, 200)
                        let h: CGFloat = 240
                        ZStack {
                            if let uiImg = store.fetchScannerImage(width: 480, height: 300) {
                                Image(uiImage: uiImg)
                                    .resizable()
                                    .frame(width: w, height: h)
                            }
                            IOSDrawListCanvas(drawList: store.fetchChart("scanner_overlay", width: Float(w), height: Float(h)))
                                .frame(width: w, height: h)
                        }
                        .clipShape(RoundedRectangle(cornerRadius: 8))
                        .highPriorityGesture(
                            DragGesture(minimumDistance: 0)
                                .onChanged { val in
                                    let span = max(0.15, min(1.0, 1.0 / max(1.0, Double(s.scanner_zoom))))
                                    if s.scanner_pan_mode {
                                        if let prev = lastPan {
                                            let du = Float(-((val.location.x - prev.x) / w) * span)
                                            let dv = Float(-((val.location.y - prev.y) / h) * span)
                                            store.send(["type": "scanner_pan_by", "du": du, "dv": dv])
                                        }
                                        lastPan = val.location
                                    } else {
                                        let u0 = min(max(Double(s.scanner_pan_u) - span * 0.5, 0), 1 - span)
                                        let v0 = min(max(Double(s.scanner_pan_v) - span * 0.5, 0), 1 - span)
                                        let u = Float(min(max(u0 + (val.location.x / w) * span, 0), 1))
                                        let v = Float(min(max(v0 + (val.location.y / h) * span, 0), 1))
                                        let idx = activeCorner ?? nearestCorner(u: u, v: v, corners: s.scanner_corners_norm)
                                        activeCorner = idx
                                        store.send(["type": "scanner_move_corner", "index": idx, "u": u, "v": v, "dragging": true])
                                    }
                                }
                                .onEnded { _ in
                                    lastPan = nil
                                    if activeCorner != nil {
                                        activeCorner = nil
                                        store.send("scanner_end_drag")
                                    }
                                }
                        )
                    }
                    .frame(height: 240)

                    HStack(spacing: 10) {
                        ForEach(Array(["TL", "TR", "BR", "BL"].enumerated()), id: \.offset) { idx, lbl in
                            Button(lbl) { store.send(["type": "scanner_select_corner", "index": idx]) }
                                .buttonStyle(.bordered)
                                .tint((s.scanner_active_corner ?? 0) == idx ? .accentColor : .gray)
                        }
                        Spacer()
                        if let loupe = store.fetchLoupeImage(size: 120) {
                            Image(uiImage: loupe)
                                .resizable()
                                .frame(width: 76, height: 76)
                                .clipShape(RoundedRectangle(cornerRadius: 8))
                        }
                    }
                }
                .padding(12)
                .background(Color(red: 0.11, green: 0.11, blue: 0.11), in: RoundedRectangle(cornerRadius: 12))
            }
            .padding(16)
        }
        .fileImporter(isPresented: $showImporter, allowedContentTypes: [.data, .tiff, .plainText]) { result in
            if case let .success(url) = result {
                let name = importType == "tiff" ? "target.tif" : "ref.txt"
                if let staged = store.stageImportedFile(url: url, tempName: name) {
                    let cmd = importType == "tiff" ? "import_scanner_tiff" : "set_scanner_ref_path"
                    store.send(["type": cmd, "path": staged])
                }
            }
        }
    }

    private func nearestCorner(u: Float, v: Float, corners: [[Float]]) -> Int {
        var best = 0
        var bestDist = Float.greatestFiniteMagnitude
        for (i, pt) in corners.enumerated() where pt.count >= 2 {
            let d = hypot(pt[0] - u, pt[1] - v)
            if d < bestDist { bestDist = d; best = i }
        }
        return best
    }
}

struct IOSPrinterView: View {
    @ObservedObject var store: AchromaIOSStore
    @State private var showImportProj: Bool = false
    @State private var projDoc: AchromaExportDocument? = nil
    @State private var showExportProj: Bool = false

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 10) {
                    Text(s.t("printer-section-workbench")).font(.headline)
                    Text("\(s.printer_project_name) · \(s.printer_paper_size) · Row \(s.printer_active_row_label) (\(s.printer_completed_rows)/\(s.printer_rows_per_page))")
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.secondary)
                    Text(s.t("printer-rescan-row-hint")).font(.caption2).foregroundStyle(.secondary)

                    GeometryReader { geo in
                        let w = max(geo.size.width, 200)
                        let h: CGFloat = 210
                        IOSDrawListCanvas(drawList: store.fetchChart("printer_strips", width: Float(w), height: Float(h)))
                            .frame(width: w, height: h)
                            .contentShape(Rectangle())
                            .gesture(
                                DragGesture(minimumDistance: 0)
                                    .onEnded { val in
                                        let rows = max(Int(s.printer_rows_per_page), 1)
                                        let pad: CGFloat = 10.0
                                        let frac = min(max((val.location.y - pad) / max(h - pad * 2.0, 1.0), 0), 0.999)
                                        let rowIdx = Int(frac * CGFloat(rows))
                                        store.send(["type": "printer_select_row_for_rescan", "row": rowIdx])
                                    }
                            )
                    }
                    .frame(height: 210)

                    HStack(spacing: 8) {
                        Button(s.t("printer-action-scan-ok")) { store.send("printer_simulate_strip_pass") }
                            .buttonStyle(.borderedProminent)
                        Button(s.t("printer-action-scan-err")) { store.send("printer_simulate_strip_speed_error") }
                            .buttonStyle(.bordered)
                        Button(s.t("printer-action-white-tile")) { store.send("printer_calibrate_white_tile") }
                            .buttonStyle(.bordered)
                    }

                    HStack(spacing: 10) {
                        Picker(s.t("printer-color-space"), selection: Binding(
                            get: { s.printer_color_space.lowercased() },
                            set: { sp in store.send(["type": "set_printer_color_space", "space": sp]) }
                        )) {
                            Text("RGB").tag("rgb")
                            Text("CMYK").tag("cmyk")
                            Text(s.t("color-space-gray")).tag("grayscale")
                        }
                        .pickerStyle(.segmented)
                        Picker(s.t("printer-paper-size"), selection: Binding(
                            get: { s.printer_paper_size },
                            set: { p in store.send(["type": "set_printer_paper_size", "paper": p]) }
                        )) {
                            Text("A4").tag("A4")
                            Text("Letter").tag("Letter")
                            Text("A3").tag("A3")
                        }
                        .pickerStyle(.menu)
                    }

                    HStack(spacing: 8) {
                        Button(s.t("printer-action-save-proj")) {
                            if let data = store.generateExportData(commandType: "export_col_proj", tempName: "job.colproj") {
                                projDoc = AchromaExportDocument(data: data)
                                showExportProj = true
                            }
                        }
                        .buttonStyle(.bordered)
                        Button(s.t("printer-action-open-proj")) { showImportProj = true }
                            .buttonStyle(.bordered)
                    }
                }
                .padding(14)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
            }
            .padding(16)
        }
        .fileImporter(isPresented: $showImportProj, allowedContentTypes: [.data, .zip]) { result in
            if case let .success(url) = result,
               let staged = store.stageImportedFile(url: url, tempName: "import.colproj") {
                store.send(["type": "import_col_proj", "path": staged])
            }
        }
        .fileExporter(
            isPresented: $showExportProj,
            document: projDoc ?? AchromaExportDocument(),
            contentType: .zip,
            defaultFilename: "\(s.printer_project_name).colproj"
        ) { _ in }
    }
}

struct IOSInstrumentsView: View {
    @ObservedObject var store: AchromaIOSStore
    @State private var receiverUrl: String = ""

    var body: some View {
        let s = store.snapshot
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 10) {
                    Text(s.t("instruments-section-receiver")).font(.headline)
                    Text(s.t("wireless-receiver-hint")).font(.caption).foregroundStyle(.secondary)
                    TextField("http://192.168.1.10:8088", text: $receiverUrl)
                        .textFieldStyle(.roundedBorder)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                        .textInputAutocapitalization(.never)
                    Button(s.t("wireless-receiver-enter")) {
                        store.send(["type": "set_wireless_receiver_url", "url": receiverUrl])
                        store.send(["type": "set_wireless_receiver_active", "active": true])
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(receiverUrl.trimmingCharacters(in: .whitespaces).isEmpty)
                }
                .padding(14)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))

                VStack(alignment: .leading, spacing: 10) {
                    Text(s.t("instruments-section-wireless")).font(.headline)
                    Text(s.wireless_running ? "\(s.wireless_lan_url) · Seq #\(s.wireless_sequence)" : s.t("wireless-stopped"))
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.secondary)
                    HStack(spacing: 8) {
                        Button(s.wireless_running ? s.t("wireless-stop") : s.t("wireless-start")) {
                            store.send(s.wireless_running ? "stop_wireless_server" : "start_wireless_server")
                        }
                        .buttonStyle(.borderedProminent)
                        if s.wireless_running {
                            Button(s.t("wireless-patch-white")) { store.send(["type": "set_wireless_patch_color", "r": 1.0, "g": 1.0, "b": 1.0]) }
                                .buttonStyle(.bordered)
                            Button(s.t("wireless-patch-gray")) { store.send(["type": "set_wireless_patch_color", "r": 0.5, "g": 0.5, "b": 0.5]) }
                                .buttonStyle(.bordered)
                            Button(s.t("wireless-patch-red")) { store.send(["type": "set_wireless_patch_color", "r": 1.0, "g": 0.0, "b": 0.0]) }
                                .buttonStyle(.bordered)
                        }
                    }
                    if s.wireless_running {
                        IOSDrawListCanvas(drawList: store.fetchChart("wireless_qr", width: 176, height: 176))
                            .frame(width: 176, height: 176)
                    }
                }
                .padding(14)
                .background(Color(uiColor: .secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 12))
            }
            .padding(16)
        }
        .onAppear {
            if receiverUrl.isEmpty { receiverUrl = s.wireless_receiver_url }
        }
        .onChange(of: s.wireless_receiver_url) { _, newUrl in
            if !newUrl.isEmpty { receiverUrl = newUrl }
        }
    }
}

struct IOSSettingsView: View {
    @ObservedObject var store: AchromaIOSStore

    var body: some View {
        let s = store.snapshot
        Form {
            Section(s.t("settings-section-general")) {
                Picker(s.t("theme-label"), selection: Binding(
                    get: { s.theme_mode },
                    set: { mode in store.send(["type": "set_theme_mode", "mode": mode]) }
                )) {
                    Text(s.t("theme-system")).tag("system")
                    Text(s.t("theme-light")).tag("light")
                    Text(s.t("theme-dark")).tag("dark")
                    Text(s.t("theme-neutral-gray")).tag("neutral_gray")
                }
                Toggle(s.oled_panel_guard ? s.t("display-oled-on") : s.t("display-oled-off"), isOn: Binding(
                    get: { s.oled_panel_guard },
                    set: { _ in store.send("toggle_oled_guard") }
                ))
                Button(s.t("locale-switch")) { store.send("toggle_locale") }
                Button(s.t("settings-tab-targets")) { store.send("save_default_targets") }
                Button(s.t("action-reset-defaults"), role: .destructive) { store.send("reset_config_to_defaults") }
            }
            Section(s.t("app-version")) {
                Text(s.t("settings-about-body")).font(.footnote).foregroundStyle(.secondary)
                Text(s.config_data_dir).font(.caption2).foregroundStyle(.tertiary)
            }
        }
    }
}

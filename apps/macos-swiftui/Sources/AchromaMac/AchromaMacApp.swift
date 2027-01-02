import SwiftUI

@main
struct AchromaMacApp: App {
    @StateObject private var store = AchromaStore()

    var body: some Scene {
        WindowGroup("Achroma") {
            MainSplitShell(store: store)
                .frame(minWidth: 1080, minHeight: 720)
        }
        .commands {
            CommandGroup(after: .sidebar) {
                Button(store.snapshot.t("display-action-hud")) { store.showTuningHud.toggle() }
                    .keyboardShortcut("h", modifiers: [.shift, .command])
                Button(store.snapshot.t("shell-inspector-toggle")) { store.showInspector.toggle() }
                    .keyboardShortcut("i", modifiers: [.option, .command])
                Button(store.snapshot.t("theme-neutral-gray")) {
                    let next = store.snapshot.theme_mode == "neutral_gray" ? "system" : "neutral_gray"
                    store.send(["type": "set_theme_mode", "mode": next])
                }
                .keyboardShortcut("g", modifiers: [.shift, .command])
                Button(store.snapshot.t("action-rescan")) { store.send("rescan_environment") }
                    .keyboardShortcut("r", modifiers: [.command])
            }
        }

        Settings {
            MacSettingsView(store: store)
                .frame(width: 600, height: 460)
        }

        MenuBarExtra("Achroma", systemImage: "eyedropper.halffull") {
            Text(store.snapshot.primary_display)
            Text(String(format: "ΔE %.2f · %.0f K", store.snapshot.verify_mean_de, store.snapshot.tuning_cct_k))
            Divider()
            Button(store.snapshot.t("display-action-hud")) { store.showTuningHud.toggle() }
            Button(store.snapshot.t("theme-neutral-gray")) {
                let next = store.snapshot.theme_mode == "neutral_gray" ? "system" : "neutral_gray"
                store.send(["type": "set_theme_mode", "mode": next])
            }
            Button(store.snapshot.t("action-rescan")) { store.send("rescan_environment") }
            Divider()
            Button(store.snapshot.t("menu-quit")) { NSApplication.shared.terminate(nil) }
        }
    }
}

struct MainSplitShell: View {
    @ObservedObject var store: AchromaStore
    @Environment(\.colorScheme) private var colorScheme

    private func studioTint(for s: UiSnapshotDTO) -> Color {
        if s.effective_neutral_gray {
            return Color(white: 0.84)
        }
        return s.chart_dark_mode
            ? Color(red: 0.302, green: 0.553, blue: 0.965)
            : Color(red: 0.145, green: 0.388, blue: 0.922)
    }

    private func studioCanvasBg(for s: UiSnapshotDTO) -> Color {
        if s.effective_neutral_gray {
            return Color(red: 0.11, green: 0.11, blue: 0.11)
        }
        return s.chart_dark_mode
            ? Color(red: 0.075, green: 0.086, blue: 0.106)
            : Color(red: 0.957, green: 0.965, blue: 0.976)
    }

    private func preferredScheme(for mode: String) -> ColorScheme? {
        switch mode {
        case "light": return .light
        case "dark", "neutral_gray": return .dark
        default: return nil
        }
    }

    private func syncSystemTheme() {
        guard store.snapshot.theme_mode == "system" else { return }
        let isDark = colorScheme == .dark
        if store.snapshot.chart_dark_mode != isDark {
            store.send(["type": "set_system_dark_mode", "dark": isDark])
        }
    }

    var body: some View {
        let s = store.snapshot
        let selection = Binding<String?>(
            get: { s.route },
            set: { newVal in
                if let r = newVal, r != s.route {
                    store.send(["type": "navigate", "route": r])
                }
            }
        )

        NavigationSplitView {
            List(selection: selection) {
                Section(s.t("group-calibration")) {
                    Label(s.t("nav-display"), systemImage: "display").tag("display")
                    Label(s.t("nav-printer"), systemImage: "printer").tag("printer")
                    Label(s.t("nav-scanner"), systemImage: "scanner").tag("scanner")
                }
                Section(s.t("group-tools")) {
                    Label(s.t("nav-spot"), systemImage: "eyedropper.halffull").tag("spot")
                    Label(s.t("nav-profiles"), systemImage: "paintpalette").tag("profiles")
                }
                Section(s.t("nav-instruments")) {
                    Label(s.t("nav-instruments"), systemImage: "cable.connector").tag("instruments")
                }
            }
            .listStyle(.sidebar)
            .navigationSplitViewColumnWidth(min: 204, ideal: 228, max: 264)
        } detail: {
            VStack(spacing: 0) {
                if let notice = s.notice {
                    HStack {
                        Image(systemName: "info.circle")
                        Text(notice).font(.caption)
                        Spacer()
                        Button(s.t("action-dismiss")) { store.send("clear_notice") }.buttonStyle(.borderless)
                    }
                    .padding(.horizontal, 16)
                    .padding(.vertical, 8)
                    .background(Color.accentColor.opacity(0.14))
                }

                Group {
                    switch s.route {
                    case "printer": PrinterDetailView(store: store)
                    case "scanner": ScannerDetailView(store: store)
                    case "spot": SpotDetailView(store: store)
                    case "profiles": ProfilesDetailView(store: store)
                    case "instruments": InstrumentsDetailView(store: store)
                    default: DisplayDetailView(store: store)
                    }
                }
            }
            .background(studioCanvasBg(for: s))
            .inspector(isPresented: $store.showInspector) {
                InspectorPane(store: store)
                    .inspectorColumnWidth(min: 248, ideal: 280, max: 330)
            }
        }
        .tint(studioTint(for: s))
        .sheet(isPresented: $store.showTuningHud) {
            TuningHudSheet(store: store)
        }
        .preferredColorScheme(preferredScheme(for: s.theme_mode))
        .onAppear { syncSystemTheme() }
        .onChange(of: colorScheme) { _, _ in syncSystemTheme() }
        .onChange(of: s.theme_mode) { _, _ in syncSystemTheme() }
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Picker(s.t("theme-label"), selection: Binding(
                    get: { s.theme_mode },
                    set: { mode in store.send(["type": "set_theme_mode", "mode": mode]) }
                )) {
                    Text(s.t("theme-system")).tag("system")
                    Text(s.t("theme-light")).tag("light")
                    Text(s.t("theme-dark")).tag("dark")
                    Text(s.t("theme-neutral-gray")).tag("neutral_gray")
                }
                .pickerStyle(.menu)
                .frame(width: 150)

                Button(s.t("locale-switch")) { store.send("toggle_locale") }
                Button {
                    store.showInspector.toggle()
                } label: {
                    Label(s.t("shell-inspector-toggle"), systemImage: "sidebar.right")
                }
            }
        }
    }
}

struct TuningHudSheet: View {
    @ObservedObject var store: AchromaStore

    private func guidanceText(_ s: UiSnapshotDTO) -> String {
        if !s.tuning_is_live {
            return s.t("hud-waiting-live")
        }
        if s.tuning_delta_e <= 1.0 {
            return s.t("hud-hint-ok")
        }
        let targetK = Double(s.display_white_point_k ?? 6500)
        if s.tuning_cct_k > targetK + 80.0 {
            return s.t("hud-hint-cool")
        }
        if s.tuning_cct_k < targetK - 80.0 {
            return s.t("hud-hint-warm")
        }
        return s.t("hud-hint-ok")
    }

    var body: some View {
        let s = store.snapshot
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Text(s.t("hud-title")).font(.headline)
                Text(s.tuning_is_live ? s.t("badge-live-data") : s.t("badge-sample-data"))
                    .font(.caption2.weight(.semibold))
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background((s.tuning_is_live ? Color.green : Color.secondary).opacity(0.22), in: Capsule())
                Spacer()
                Button(s.t("action-close")) { store.showTuningHud = false }
            }
            HStack(spacing: 20) {
                LabeledContent(s.t("hud-luminance")) {
                    Text(String(format: "%.1f cd/m²", s.tuning_luminance_nits)).font(.title3.monospacedDigit())
                }
                LabeledContent(s.t("hud-cct")) {
                    Text(String(format: "%.0f K", s.tuning_cct_k)).font(.title3.monospacedDigit())
                }
                LabeledContent(s.t("hud-de")) {
                    Text(String(format: "%.2f", s.tuning_delta_e)).font(.title3.monospacedDigit())
                }
            }
            Text(guidanceText(s))
                .font(.caption)
                .foregroundStyle(s.tuning_is_live && s.tuning_delta_e <= 1.0 ? .green : .orange)
            GroupBox(s.t("hud-rgb-gain")) {
                VStack(alignment: .leading, spacing: 8) {
                    gainRow("R", s.tuning_r_pct, .red)
                    gainRow("G", s.tuning_g_pct, .green)
                    gainRow("B", s.tuning_b_pct, .blue)
                }
                .padding(6)
            }
            HStack(spacing: 6) {
                Button(s.t("hud-osd-black")) { store.send(["type": "send_pty_key", "key": "1\n"]) }
                Button(s.t("hud-osd-white-point")) { store.send(["type": "send_pty_key", "key": "2\n"]) }
                Button(s.t("hud-osd-white-level")) { store.send(["type": "send_pty_key", "key": "3\n"]) }
                Button(s.t("hud-osd-check-all")) { store.send(["type": "send_pty_key", "key": "6\n"]) }
            }
            .controlSize(.small)
            HStack(spacing: 8) {
                Button(s.t("pty-key-space")) { store.send(["type": "send_pty_key", "key": "Space"]) }
                    .buttonStyle(.borderedProminent)
                Button(s.t("pty-key-continue")) { store.send(["type": "send_pty_key", "key": "7"]) }
                if s.auto_cal_stage == "osd_confirm" {
                    Button(s.t("display-wizard-osd-done")) { store.send("confirm_osd_tuning_done") }
                        .buttonStyle(.borderedProminent)
                        .tint(.green)
                }
                Button(s.t("pty-key-esc")) { store.send(["type": "send_pty_key", "key": "Esc"]) }
            }
        }
        .padding(20)
        .frame(width: 520)
        .background(Color(red: 0.11, green: 0.11, blue: 0.11))
        .preferredColorScheme(.dark)
    }

    private func gainRow(_ ch: String, _ pct: Double, _ tint: Color) -> some View {
        HStack {
            Text(String(format: "%@ %+.1f%%", ch, pct))
                .font(.caption.monospacedDigit())
                .frame(width: 72, alignment: .leading)
            ProgressView(value: min(max((pct + 5.0) / 10.0, 0), 1))
                .tint(tint)
        }
    }
}

struct InspectorPane: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        Form {
            Section(s.t("display-section-device")) {
                LabeledContent(s.t("display-select-monitor"), value: s.primary_display)
                LabeledContent(s.t("hud-luminance"), value: String(format: "%.1f cd/m²", s.tuning_luminance_nits))
                LabeledContent(s.t("hud-cct"), value: String(format: "%.0f K", s.tuning_cct_k))
                LabeledContent("ΔE2000", value: String(format: "%.2f", s.verify_mean_de))
                if let p = s.active_prompt {
                    Text(p).font(.caption).foregroundStyle(.orange)
                }
                if let cur = s.patch_progress_current, let tot = s.patch_progress_total {
                    ProgressView(value: Double(cur), total: Double(max(tot, 1)))
                    Text("\(s.t("kpi-patches")) \(cur) / \(tot)").font(.caption2.monospacedDigit())
                }
            }
            Section(s.t("profiles-section-gamut")) {
                LabeledContent("sRGB", value: String(format: "%.1f%%", s.srgb_coverage_pct))
                LabeledContent("Display P3", value: String(format: "%.1f%%", s.p3_coverage_pct))
                LabeledContent("Adobe RGB", value: String(format: "%.1f%%", s.adobe_rgb_coverage_pct))
            }
            Section(s.t("instruments-section-runtime")) {
                Text(s.argyll_status).font(.caption)
                if let jobDir = s.active_job_dir {
                    Text(jobDir).font(.caption2).foregroundStyle(.secondary).textSelection(.enabled)
                }
                Text(s.dispcal_cli).font(.system(.caption2, design: .monospaced)).foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
    }
}

struct MacSettingsView: View {
    @ObservedObject var store: AchromaStore
    @State private var customArgyll: String = ""
    @State private var customJobs: String = ""

    var body: some View {
        let s = store.snapshot
        TabView {
            Form {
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
                Toggle(s.t("display-wizard-skip-osd"), isOn: Binding(
                    get: { s.skip_osd_tuning },
                    set: { v in store.send(["type": "set_skip_osd_tuning", "skip": v]) }
                ))
                Toggle(s.t("display-wizard-auto-deploy"), isOn: Binding(
                    get: { s.auto_deploy_on_pass },
                    set: { v in store.send(["type": "set_auto_deploy_on_pass", "enabled": v]) }
                ))
                Toggle(s.t("settings-vcgt-guard"), isOn: Binding(
                    get: { s.vcgt_tray_guard_active },
                    set: { _ in store.send("toggle_vcgt_guard") }
                ))
                Button(s.t("locale-switch")) { store.send("toggle_locale") }
                Text(s.config_data_dir).font(.caption2).foregroundStyle(.secondary)
            }
            .padding()
            .tabItem { Label(s.t("settings-tab-general"), systemImage: "gearshape") }

            Form {
                LabeledContent(s.t("display-target-wp"), value: s.display_white_point_k.map { "\($0) K" } ?? s.t("curve-native"))
                LabeledContent(s.t("display-target-lum"), value: s.display_luminance_nits.map { String(format: "%.0f cd/m²", $0) } ?? s.t("curve-native"))
                LabeledContent(s.t("display-target-curve"), value: s.display_tone_curve)
                LabeledContent(s.t("display-target-quality"), value: s.display_quality)
                Toggle(s.t("display-independent-verify"), isOn: Binding(
                    get: { s.independent_verification },
                    set: { v in store.send(["type": "set_independent_verification", "enabled": v]) }
                ))
                HStack {
                    Button(s.t("settings-tab-targets")) { store.send("save_default_targets") }
                        .buttonStyle(.borderedProminent)
                    Button(s.t("action-reset-defaults"), role: .destructive) {
                        store.send("reset_config_to_defaults")
                    }
                }
            }
            .padding()
            .tabItem { Label(s.t("settings-tab-targets"), systemImage: "slider.horizontal.3") }

            Form {
                Text(s.argyll_status).font(.headline)
                Text(s.argyll_manifest_summary).font(.caption).foregroundStyle(.secondary)
                HStack {
                    TextField(s.t("settings-argyll-path"), text: $customArgyll)
                        .onSubmit {
                            let trimmed = customArgyll.trimmingCharacters(in: .whitespacesAndNewlines)
                            store.send(["type": "set_custom_argyll_dir", "path": trimmed.isEmpty ? NSNull() : trimmed])
                        }
                    Button(s.t("action-browse")) {
                        if let dir = openDirectoryPanel(title: s.t("settings-argyll-path")) {
                            customArgyll = dir
                            store.send(["type": "set_custom_argyll_dir", "path": dir])
                        }
                    }
                    Button(s.t("spot-apply-recommended")) {
                        let trimmed = customArgyll.trimmingCharacters(in: .whitespacesAndNewlines)
                        store.send(["type": "set_custom_argyll_dir", "path": trimmed.isEmpty ? NSNull() : trimmed])
                    }
                }
                HStack {
                    TextField(s.t("settings-jobs-path"), text: $customJobs)
                        .onSubmit {
                            let trimmed = customJobs.trimmingCharacters(in: .whitespacesAndNewlines)
                            store.send(["type": "set_custom_jobs_dir", "path": trimmed.isEmpty ? NSNull() : trimmed])
                        }
                    Button(s.t("action-browse")) {
                        if let dir = openDirectoryPanel(title: s.t("settings-jobs-path")) {
                            customJobs = dir
                            store.send(["type": "set_custom_jobs_dir", "path": dir])
                        }
                    }
                    Button(s.t("spot-apply-recommended")) {
                        let trimmed = customJobs.trimmingCharacters(in: .whitespacesAndNewlines)
                        store.send(["type": "set_custom_jobs_dir", "path": trimmed.isEmpty ? NSNull() : trimmed])
                    }
                }
                HStack {
                    Button(s.t("instruments-action-download")) { store.send("download_official_argyll") }
                    Button(s.t("action-rescan")) { store.send("rescan_environment") }
                }
            }
            .padding()
            .onAppear {
                customArgyll = s.config_custom_argyll_dir
                customJobs = s.config_custom_jobs_dir
            }
            .onChange(of: s.config_custom_argyll_dir) { _, v in customArgyll = v }
            .onChange(of: s.config_custom_jobs_dir) { _, v in customJobs = v }
            .tabItem { Label(s.t("settings-tab-runtime"), systemImage: "terminal") }

            VStack(alignment: .leading, spacing: 10) {
                Text(s.t("app-version")).font(.headline)
                Text(s.t("settings-about-body")).font(.callout).foregroundStyle(.secondary)
            }
            .padding()
            .tabItem { Label(s.t("settings-tab-about"), systemImage: "info.circle") }
        }
    }
}

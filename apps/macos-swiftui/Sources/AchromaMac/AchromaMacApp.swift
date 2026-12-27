import SwiftUI

@main
struct AchromaMacApp: App {
    @StateObject private var store = AchromaStore()

    var body: some Scene {
        WindowGroup("Achroma") {
            MainSplitShell(store: store)
                .frame(minWidth: 1020, minHeight: 680)
        }
        .commands {
            CommandGroup(after: .sidebar) {
                Button("Toggle Inspector") { store.showInspector.toggle() }
                    .keyboardShortcut("i", modifiers: [.option, .command])
                Button("Lock Neutral Gray") { store.send("toggle_neutral_gray_lock") }
                    .keyboardShortcut("g", modifiers: [.shift, .command])
                Button("Rescan Hardware") { store.send("rescan_environment") }
                    .keyboardShortcut("r", modifiers: [.command])
            }
        }

        Settings {
            MacSettingsView(store: store)
                .frame(width: 520, height: 340)
        }

        MenuBarExtra("Achroma", systemImage: "eyedropper.halffull") {
            Text(store.snapshot.primary_display)
            Text(String(format: "ΔE %.2f · %.0f K", store.snapshot.verify_mean_de, store.snapshot.tuning_cct_k))
            Divider()
            Button("Toggle Neutral Gray") { store.send("toggle_neutral_gray_lock") }
            Button("Rescan Hardware") { store.send("rescan_environment") }
            Divider()
            Button("Quit Achroma") { NSApplication.shared.terminate(nil) }
        }
    }
}

struct MainSplitShell: View {
    @ObservedObject var store: AchromaStore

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
                Section("Calibration") {
                    Label(s.t("nav-display"), systemImage: "display").tag("display")
                    Label(s.t("nav-printer"), systemImage: "printer").tag("printer")
                    Label(s.t("nav-scanner"), systemImage: "scanner").tag("scanner")
                }
                Section("Tools") {
                    Label(s.t("nav-spot"), systemImage: "eyedropper.halffull").tag("spot")
                    Label(s.t("nav-profiles"), systemImage: "paintpalette").tag("profiles")
                }
                Section("Instruments") {
                    Label(s.t("nav-instruments"), systemImage: "cable.connector").tag("instruments")
                }
            }
            .listStyle(.sidebar)
            .navigationSplitViewColumnWidth(min: 200, ideal: 224, max: 260)
        } detail: {
            VStack(spacing: 0) {
                if let notice = s.notice {
                    HStack {
                        Image(systemName: "info.circle")
                        Text(notice).font(.caption)
                        Spacer()
                        Button("Dismiss") { store.send("clear_notice") }.buttonStyle(.borderless)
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
            .background(s.effective_neutral_gray ? Color(red: 0.11, green: 0.11, blue: 0.11) : Color.clear)
            .inspector(isPresented: $store.showInspector) {
                InspectorPane(store: store)
                    .inspectorColumnWidth(min: 240, ideal: 272, max: 320)
            }
        }
        .preferredColorScheme(s.effective_neutral_gray ? .dark : nil)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Toggle(isOn: Binding(
                    get: { s.neutral_gray_locked },
                    set: { _ in store.send("toggle_neutral_gray_lock") }
                )) {
                    Label(s.t("mode-neutral-gray"), systemImage: "circle.lefthalf.filled")
                }
                Button(s.t("locale-switch")) { store.send("toggle_locale") }
                Button {
                    store.showInspector.toggle()
                } label: {
                    Label("Inspector", systemImage: "sidebar.right")
                }
            }
        }
    }
}

struct InspectorPane: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        Form {
            Section("Active Display") {
                LabeledContent("Display", value: s.primary_display)
                LabeledContent("Luminance", value: String(format: "%.1f cd/m²", s.tuning_luminance_nits))
                LabeledContent("CCT", value: String(format: "%.0f K", s.tuning_cct_k))
                LabeledContent("Mean ΔE", value: String(format: "%.2f", s.verify_mean_de))
            }
            Section("Gamut Coverage") {
                LabeledContent("sRGB", value: String(format: "%.1f%%", s.srgb_coverage_pct))
                LabeledContent("Display P3", value: String(format: "%.1f%%", s.p3_coverage_pct))
                LabeledContent("Adobe RGB", value: String(format: "%.1f%%", s.adobe_rgb_coverage_pct))
            }
            Section("ArgyllCMS") {
                Text(s.argyll_status).font(.caption)
                Text(s.dispcal_cli).font(.system(.caption2, design: .monospaced)).foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
    }
}

struct MacSettingsView: View {
    @ObservedObject var store: AchromaStore

    var body: some View {
        let s = store.snapshot
        TabView {
            Form {
                Toggle("Lock Zero-Chroma Neutral Gray", isOn: Binding(
                    get: { s.neutral_gray_locked },
                    set: { _ in store.send("toggle_neutral_gray_lock") }
                ))
                Toggle("OLED ABL Guard (10% APL Window)", isOn: Binding(
                    get: { s.oled_panel_guard },
                    set: { _ in store.send("toggle_oled_guard") }
                ))
                Button(s.t("locale-switch")) { store.send("toggle_locale") }
            }
            .padding()
            .tabItem { Label("General", systemImage: "gearshape") }

            Form {
                Text(s.argyll_status).font(.headline)
                Text(s.argyll_manifest_summary).font(.caption).foregroundStyle(.secondary)
                Button("Download Official 3.5.0") { store.send("download_official_argyll") }
                Button(s.t("action-rescan")) { store.send("rescan_environment") }
            }
            .padding()
            .tabItem { Label("ArgyllCMS", systemImage: "terminal") }
        }
    }
}

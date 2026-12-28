import SwiftUI
import UIKit

@main
struct AchromaIOSApp: App {
    @StateObject private var store = AchromaIOSStore()

    var body: some Scene {
        WindowGroup {
            AchromaIOSRootView(store: store)
        }
    }
}

struct AchromaIOSRootView: View {
    @ObservedObject var store: AchromaIOSStore
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.horizontalSizeClass) private var sizeClass
    @State private var showInstrumentsSheet: Bool = false
    @State private var showSettingsSheet: Bool = false

    private func studioTint(for s: UiSnapshotDTO) -> Color {
        if s.effective_neutral_gray {
            return Color(white: 0.84)
        }
        return s.chart_dark_mode
            ? Color(red: 0.302, green: 0.553, blue: 0.965)
            : Color(red: 0.145, green: 0.388, blue: 0.922)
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
        Group {
            if s.wireless_receiver_active {
                IOSFullscreenPatchReceiver(store: store)
            } else if sizeClass == .regular {
                iPadSplitShell(s)
            } else {
                iPhoneTabShell(s)
            }
        }
        .sheet(isPresented: $showInstrumentsSheet) {
            NavigationStack {
                IOSInstrumentsView(store: store)
                    .navigationTitle(s.t("nav-instruments"))
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar {
                        ToolbarItem(placement: .confirmationAction) {
                            Button(s.t("action-close")) { showInstrumentsSheet = false }
                        }
                    }
            }
            .tint(studioTint(for: s))
            .preferredColorScheme(preferredScheme(for: s.theme_mode))
        }
        .sheet(isPresented: $showSettingsSheet) {
            NavigationStack {
                IOSSettingsView(store: store)
                    .navigationTitle(s.t("nav-settings"))
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar {
                        ToolbarItem(placement: .confirmationAction) {
                            Button(s.t("action-close")) { showSettingsSheet = false }
                        }
                    }
            }
            .tint(studioTint(for: s))
            .preferredColorScheme(preferredScheme(for: s.theme_mode))
        }
        .tint(studioTint(for: s))
        .preferredColorScheme(s.wireless_receiver_active ? .dark : preferredScheme(for: s.theme_mode))
        .onAppear { syncSystemTheme() }
        .onChange(of: colorScheme) { _, _ in syncSystemTheme() }
        .onChange(of: s.theme_mode) { _, _ in syncSystemTheme() }
    }

    @ViewBuilder
    private func iPhoneTabShell(_ s: UiSnapshotDTO) -> some View {
        // iOS HIG: keep iPhone TabView strictly <= 5 top-level destinations (no legacy "More" overflow tab)
        let primaryRoutes = Set(["spot", "display", "profiles", "scanner", "printer"])
        let routeBinding = Binding<String>(
            get: { primaryRoutes.contains(s.route) ? s.route : "spot" },
            set: { r in store.send(["type": "navigate", "route": r]) }
        )
        TabView(selection: routeBinding) {
            navTab(title: s.t("nav-spot"), s: s, compactTools: true) { IOSSpotView(store: store) }
                .tabItem { Label(s.t("nav-spot"), systemImage: "eyedropper.halffull") }
                .tag("spot")

            navTab(title: s.t("nav-display"), s: s, compactTools: true) { IOSDisplayView(store: store) }
                .tabItem { Label(s.t("nav-display"), systemImage: "display") }
                .tag("display")

            navTab(title: s.t("nav-profiles"), s: s, compactTools: true) { IOSProfilesView(store: store) }
                .tabItem { Label(s.t("nav-profiles"), systemImage: "paintpalette") }
                .tag("profiles")

            navTab(title: s.t("nav-scanner"), s: s, compactTools: true) { IOSScannerView(store: store) }
                .tabItem { Label(s.t("nav-scanner"), systemImage: "scanner") }
                .tag("scanner")

            navTab(title: s.t("nav-printer"), s: s, compactTools: true) { IOSPrinterView(store: store) }
                .tabItem { Label(s.t("nav-printer"), systemImage: "printer") }
                .tag("printer")
        }
    }

    @ViewBuilder
    private func iPadSplitShell(_ s: UiSnapshotDTO) -> some View {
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
                Section(s.t("group-tools")) {
                    Label(s.t("nav-spot"), systemImage: "eyedropper.halffull").tag("spot")
                    Label(s.t("nav-profiles"), systemImage: "paintpalette").tag("profiles")
                }
                Section(s.t("group-calibration")) {
                    Label(s.t("nav-display"), systemImage: "display").tag("display")
                    Label(s.t("nav-printer"), systemImage: "printer").tag("printer")
                    Label(s.t("nav-scanner"), systemImage: "scanner").tag("scanner")
                }
                Section(s.t("nav-instruments")) {
                    Label(s.t("nav-instruments"), systemImage: "antenna.radiowaves.left.and.right").tag("instruments")
                    Label(s.t("nav-settings"), systemImage: "gearshape").tag("settings")
                }
            }
            .navigationTitle("Achroma")
        } detail: {
            navTab(title: s.t("nav-\(s.route)"), s: s) {
                switch s.route {
                case "display": IOSDisplayView(store: store)
                case "profiles": IOSProfilesView(store: store)
                case "scanner": IOSScannerView(store: store)
                case "printer": IOSPrinterView(store: store)
                case "instruments": IOSInstrumentsView(store: store)
                case "settings": IOSSettingsView(store: store)
                default: IOSSpotView(store: store)
                }
            }
        }
    }

    @ViewBuilder
    private func navTab<Content: View>(
        title: String,
        s: UiSnapshotDTO,
        compactTools: Bool = false,
        @ViewBuilder content: () -> Content
    ) -> some View {
        NavigationStack {
            VStack(spacing: 0) {
                if let notice = s.notice {
                    HStack {
                        Image(systemName: "info.circle")
                        Text(notice).font(.caption)
                        Spacer()
                        Button(s.t("action-dismiss")) { store.send("clear_notice") }
                            .font(.caption.weight(.semibold))
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, 8)
                    .background(Color.accentColor.opacity(0.14))
                }
                content()
            }
            .background(s.effective_neutral_gray ? Color(red: 0.11, green: 0.11, blue: 0.11) : Color(uiColor: .systemGroupedBackground))
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                if compactTools {
                    ToolbarItemGroup(placement: .topBarLeading) {
                        Button {
                            showInstrumentsSheet = true
                        } label: {
                            Image(systemName: "antenna.radiowaves.left.and.right")
                        }
                        .accessibilityLabel(s.t("nav-instruments"))

                        Button {
                            showSettingsSheet = true
                        } label: {
                            Image(systemName: "gearshape")
                        }
                        .accessibilityLabel(s.t("nav-settings"))
                    }
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Menu {
                        ForEach([
                            ("system", s.t("theme-system")),
                            ("light", s.t("theme-light")),
                            ("dark", s.t("theme-dark")),
                            ("neutral_gray", s.t("theme-neutral-gray")),
                        ], id: \.0) { slug, lbl in
                            Button {
                                store.send(["type": "set_theme_mode", "mode": slug])
                            } label: {
                                if s.theme_mode == slug {
                                    Label(lbl, systemImage: "checkmark")
                                } else {
                                    Text(lbl)
                                }
                            }
                        }
                    } label: {
                        Image(systemName: "circle.lefthalf.filled")
                    }
                    .accessibilityLabel(s.t("theme-label"))

                    Button(s.t("locale-switch")) { store.send("toggle_locale") }
                        .font(.caption)
                }
            }
        }
    }
}

/// OLED-safe Fullscreen Wireless Patch Receiver (iPhone / iPad as Device Under Test).
struct IOSFullscreenPatchReceiver: View {
    @ObservedObject var store: AchromaIOSStore

    var body: some View {
        let s = store.snapshot
        let patchColor = Color(
            .sRGB,
            red: Double(min(max(s.wireless_receiver_r, 0), 1)),
            green: Double(min(max(s.wireless_receiver_g, 0), 1)),
            blue: Double(min(max(s.wireless_receiver_b, 0), 1)),
            opacity: 1.0
        )
        let areaFrac = Double(min(max(s.wireless_receiver_scale, 0.04), 1.0))
        let sideFrac = min(max(sqrt(areaFrac), 0.20), 1.0)

        GeometryReader { geo in
            let side = min(geo.size.width, geo.size.height) * sideFrac
            ZStack {
                Color.black.ignoresSafeArea()
                Rectangle()
                    .fill(patchColor)
                    .frame(width: side, height: side)
                VStack {
                    Spacer()
                    HStack(spacing: 12) {
                        Text(s.wireless_receiver_status.isEmpty ? s.wireless_receiver_url : s.wireless_receiver_status)
                            .font(.caption2)
                            .foregroundStyle(.gray)
                        Button(s.t("wireless-receiver-exit")) {
                            store.send(["type": "set_wireless_receiver_active", "active": false])
                        }
                        .buttonStyle(.bordered)
                        .tint(.gray)
                    }
                    .padding(.bottom, 28)
                }
            }
        }
        .statusBarHidden(true)
    }
}

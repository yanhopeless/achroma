# Achroma English engineering copy (concise, instrument-grade)

app-name = Achroma

# Navigation groups & routes
group-calibration = Calibration
group-tools = Tools
group-connected = Connected Instruments

nav-display = Display
nav-printer = Printer
nav-scanner = Scanner
nav-spot = Spot & Spectral
nav-profiles = Profiles
nav-instruments = Instruments
nav-settings = Settings

# Header & theme modes
mode-neutral-gray = Lock Neutral Gray
mode-auto-native = Follow System Look
mode-neutral-auto-active = Neutral Gray (Measurement Auto)
locale-switch = 中文 / EN
shell-inspector-toggle = Inspector
shell-menu-title = Main Menu
shell-shortcuts-hint = Shortcuts: Mod+, Preferences · Mod+H Tuning HUD · Mod+` Terminal · Alt+Mod+I Inspector
shell-collapse-nav = Collapse Sidebar

# General status
status-no-instrument = No supported color instrument detected. Connect via USB and choose Rescan.
status-instrument-ready = {$model} · {$transport} · Ready
status-argyll-missing = ArgyllCMS 3.0+ not found. Download official 3.5.x to app data directory or select a local path.
status-argyll-legacy = Legacy ArgyllCMS ({$version}) found on PATH. Install standalone 3.5.x into app data without modifying system packages.
status-argyll-ready = ArgyllCMS {$version}

# Display module
display-title = Display Calibration & Verification
display-breadcrumb = 1. Device & Meter  ›  2. Targets  ›  3. Hardware Tuning  ›  4. Verify & History
display-section-device = Target Display & Instrument
display-section-target = Calibration Targets
display-section-cli = ArgyllCMS Command Preview
display-section-verify = Verification Report (ΔE2000)
display-section-history = Calibration History & Drift Trend
display-section-terminal = Raw Terminal Escape Hatch (PTY)
display-oled-on = OLED ABL Guard: ON (10%)
display-oled-off = OLED ABL Guard: OFF
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = Print Soft-Proof (D50 · 90 cd/m² · L*)
display-preset-native = Native Profile Only
display-action-hud = Open Tuning HUD
display-action-start = Start Measurement
display-action-terminal = Terminal Drawer
display-action-record-history = Record Snapshot
display-action-export-html = Export HTML Report
display-action-export-csv = Export History CSV
display-preflight-wayland = Wayland session detected: ICC verification and compositor registration are available; direct VCGT calibration requires X11.
display-preflight-oled = OLED panel: keep patch area at or below 10% over a black background to avoid ABL brightness limiting.
display-verify-line = ΔE2000 mean {$mean} · 95th {$p95} · max {$max} ({$patch}) · {$status}
display-history-summary = {$count} recorded runs · Latest {$cct} K · Mean ΔE {$mean}
display-history-empty = No history entries yet for this display. Click Record Snapshot to save to local ledger.
verify-pass = PASS
verify-fail = FAIL

# Raw PTY keys
pty-key-space = Key: Space
pty-key-continue = Key: 7 (Continue)
pty-key-esc = Key: Esc
pty-replay-i1d = Replay i1Display Sample

# Tuning HUD
hud-title = Hardware White Point & Luminance Tuning
hud-hint-cool = White point too cool (current {$current} K, target {$target} K): reduce display blue gain.
hud-hint-warm = White point too warm (current {$current} K, target {$target} K): increase display blue gain.
hud-hint-ok = White point and luminance are within tolerance. Ready for automated measurement.

# Printer module
printer-title = Printer Profiling (.colproj)
printer-breadcrumb = 1. Target Sheet  ›  2. Unmanaged Print  ›  3. Strip Scan  ›  4. Build Profile
printer-resume-note = Allow inkjet charts to dry 12–24 hours before reading. Projects persist as .colproj archives for resume on desktop or Android.
printer-section-chart = Target Sheet Layout & Unmanaged Print
printer-section-workbench = Strip Scan Workbench (chartread -r)
printer-sheet-summary = {$name} · {$pages} page(s) {$paper} · {$rows} rows × {$cols} cols · {$channel}
printer-row-status = Row {$row} ({$done} / {$total}) · Direction: L → R · CLI: {$cli}
printer-action-scan-ok = Simulate Strip Read (Pass)
printer-action-scan-err = Simulate Speed Error
printer-action-white-tile = Calibrate White Tile
printer-action-export-tiff = Export Untagged 16-bit Chart TIFF
printer-action-save-proj = Save .colproj Archive
printer-action-open-proj = Open .colproj Archive
printer-strip-error = Strip {$row} ({$index} / {$total}) read failed: scan too fast. Return instrument to row start and scan at steady speed.

# Scanner module
scanner-title = Scanner & Camera Target Profiling
scanner-breadcrumb = 1. Import 16-bit TIFF  ›  2. 4-Corner Fiducials  ›  3. Build & Check
scanner-section-target = Target Template & 16-bit Pre-Flight Audit
scanner-section-canvas = 16-bit Viewport & 4-Corner Fiducials (Drag Handles for 2.5× Loupe)
scanner-action-import-tiff = Import 16-bit TIFF
scanner-action-reset-view = Reset View & Corners
scanner-zoom-in = Zoom +
scanner-zoom-out = Zoom -
scanner-margin-down = Margin -5%
scanner-margin-up = Margin +5%
scanner-target-summary = {$label} ({$cht}) · Margin {$shrink}% · Zoom {$zoom}% · {$file} ({$w}×{$h}, {$bits}-bit)
scanner-outliers-line = Flagged variance / dust outliers: {$list}
scanner-loupe-label = 2.5× Corner Loupe · {$corner} ({$x}, {$y})
scanner-input-ok = Uncompressed 16-bit linear TIFF; no highlight clipping or unexpected embedded ICC detected.
scanner-clip-warning = {$count} clipped highlight pixel(s) (>= 65500 / 65535); reduce scan exposure.

# Spot & Spectral
spot-title = Spot & Spectral Meter
spot-section-live = Live Telemetry & SPD (380–730 nm)
spot-no-ref = No reference set
spot-de-ref = ΔE2000 vs Ref: {$de}
spot-mode-ambient = Mode: Ambient (-a)
spot-mode-emissive = Mode: Emissive (-yl)
spot-action-measure = Trigger Reading
spot-action-set-ref = Set Reference

# ICC Profiles & Dual Comparator
profiles-title = ICC Profiles & Dual-Gamut Comparator
profiles-section-dirs = System & Local ICC Profiles
profiles-section-inspector = Profile Inspector (moxcms + vcgt/MHC2)
profiles-section-gamut = Dual-ICC Gamut Overlay
profiles-action-import = Import Local .icc / .icm
profiles-action-compare-p3 = Compare: Built-in Display P3
profiles-action-compare-srgb = Compare: Built-in sRGB
profiles-action-clear-compare = Clear Comparison
profiles-empty = 0 ICC files in {$dir} (built-in sRGB / P3 references loaded for inspection)
profiles-found = {$count} system profile(s) found; select an entry below to inspect tags & VCGT
profiles-meta-line = Class: {$class} · Space: {$space} · Size: {$size} B · VCGT: {$vcgt} · MHC2: {$mhc2}

# Instruments & Wireless Patch Server
instruments-title = Instruments, Runtime & Wireless Patch Server
instruments-section-runtime = ArgyllCMS 3.0+ Runtime
instruments-section-usb = USB Hardware & Permission Probe
instruments-section-wireless = LAN Wireless Patch Server (Phone / TV / Browser)
instruments-usb-empty = No matching color instrument VID/PID found on USB bus.
instruments-manifest-line = Official {$version} archive: {$url}
instruments-manifest-none = No prebuilt archive manifest for this target.
wireless-start = Start LAN Patch Server
wireless-stop = Stop Patch Server
wireless-stopped = Stopped. Start to pair a phone or TV browser as an OLED-safe full-screen patch client.
wireless-running = Listening: {$url} · Patch Scale: {$scale}% · Seq #{$seq}
wireless-patch-white = Send White (100%)
wireless-patch-gray = Send 50% Gray
wireless-patch-red = Send Red Primary

# Native Wayland Color Management & Test Patch Window
wayland-section-title = Native Wayland Color Pipeline (wp_color_manager_v1)
wayland-status-cm = Connected: {$compositor} · wp_color_manager_v1 v{$ver} · {$depth} · Identity patch ready
wayland-status-basic = Connected: {$compositor} · Compositor / colord ICC path (no wp_color_manager_v1 global)
wayland-status-inactive = Not in a Wayland session (auto-enables wp_color_manager_v1 & 10-bit SHM patch under native Wayland)
wayland-dweb-title = ArgyllCMS Wayland Patch Bridge (-dweb:8088)
wayland-dweb-sub = Bypasses XWayland and browser color conversion via Achroma's native Wayland patch surface
wayland-patch-open = Open Native Wayland Patch Window
wayland-patch-close = Close Wayland Patch
wayland-patch-fullscreen = Fullscreen on Target Output
wayland-patch-windowed = Windowed Patch
profiles-section-deploy = OS & Wayland Compositor Deployment
profiles-deploy-action = Deploy to Active Output
profiles-deploy-bypass = Calibration Bypass Command

# Preferences & Developer Shell Preview
settings-title = Preferences
settings-tab-general = General & Look
settings-tab-runtime = Argyll Runtime
settings-tab-preview = Platform Shells
settings-section-general = Appearance, Locale & VCGT Guard
settings-section-shell-preview = Multi-Platform Native Shell Preview (Defaults Strictly to Host OS)
settings-shell-auto = Auto (Host OS)
settings-shell-win = Windows (Fluent 2)
settings-shell-mac = macOS (Apple HIG)
settings-shell-linux = Linux (Libadwaita)
settings-shell-android-phone = Android Phone (M3)
settings-shell-android-tablet = Android Tablet (M3)

# Tray & Dialog Actions
tray-vcgt-active = VCGT Guard: Active
tray-vcgt-paused = VCGT Guard: Paused

dialog-cancel = Cancel
dialog-install = Install Profile
action-rescan = Rescan
action-close = Close

# Achroma English engineering copy (concise, instrument-grade)

app-name = Achroma
app-version = Achroma v1.2.0 · Apache-2.0

# Navigation groups & routes
group-calibration = Calibration
group-tools = Tools
group-devices = Devices
group-connected = Connected Instruments

nav-display = Display
nav-printer = Printer
nav-scanner = Scanner
nav-spot = Spot & Spectral
nav-profiles = Profiles
nav-instruments = Instruments
nav-settings = Settings

# Header & 4 explicit theme modes (no unexpected dark flash on tab switches)
theme-label = Appearance
theme-system = System
theme-light = Light
theme-dark = Dark
theme-neutral-gray = Neutral Gray
mode-neutral-gray = Neutral Gray
mode-auto-native = System
mode-neutral-auto-active = Neutral Gray
locale-switch = 中文 / EN
shell-inspector-toggle = Inspector
shell-menu-title = Main Menu
shell-shortcuts-hint = Shortcuts: Mod+, Preferences · Mod+H Tuning HUD · Mod+` Terminal · Alt+Mod+I Inspector
shell-collapse-nav = Collapse Sidebar
action-dismiss = Dismiss
action-reset-defaults = Reset Defaults
action-browse = Browse
action-inspect = Inspect
action-active = Active

# KPI labels & wizard stages
kpi-gamut = Gamut Coverage
kpi-space = Color Space
kpi-patches = Patches
kpi-progress = Strip Progress
kpi-file = Active Image
kpi-resolution = Resolution
kpi-zoom = Zoom / Margin
kpi-outliers = Outliers
display-target-preset = Calibration Preset
printer-color-space = Color Space
printer-instrument = Instrument
printer-patches = Patch Count
printer-illuminant = Illuminant
scanner-target-label = Target Template
spot-swatch-stage-title = Neutral Surround Swatch Comparison
instruments-runtime-hint = Runs standalone ArgyllCMS CLI tools in isolated PTY subprocesses (AGPL-3.0 separated)
wizard-stage-idle = Idle
wizard-stage-dispcal = Calibrating white point & gray ramp (dispcal)
wizard-stage-osd-confirm = Waiting for OSD tuning confirmation
wizard-stage-dispread = Measuring profiling patches (dispread)
wizard-stage-colprof = Building ICC profile (colprof)
wizard-stage-profcheck = Verifying ΔE2000 accuracy (profcheck)
wizard-stage-deploying = Deploying ICC profile
wizard-stage-completed = Closed-loop calibration complete
wizard-stage-failed = Failed
wizard-step-1 = 1. White
wizard-step-2 = 2. OSD
wizard-step-3 = 3. Read
wizard-step-4 = 4. Profile
wizard-step-5 = 5. Verify
display-section-advanced = Advanced Manual Pipeline & PTY
spot-section-telemetry = Chromaticity & Ambient Advisor

# General status
status-no-instrument = No supported color instrument detected. Connect via USB and choose Rescan.
status-instrument-ready = {$model} · {$transport} · Ready
status-argyll-missing = ArgyllCMS 3.0+ not found. Download official 3.5.0 to app data directory or select a local path.
status-argyll-legacy = Legacy ArgyllCMS ({$version}) found on PATH. Install standalone 3.5.0 into app data without modifying system packages.
status-argyll-ready = ArgyllCMS {$version}
status-downloading = Downloading & verifying ArgyllCMS 3.5.0 in background…

# Display module
display-title = Display Calibration & Verification
display-subtab-calibrate = Calibrate & Verify
display-subtab-uniformity = Uniformity Test
display-breadcrumb = 1. Device & Meter  ›  2. Targets  ›  3. Hardware Tuning  ›  4. Profile & Verify
display-section-device = Target Display & Instrument
display-section-target = Calibration Targets & Exact Numeric Parameters
display-section-wizard = One-Click Closed-Loop Calibration Wizard
display-section-pipeline = Manual Step Commands (dispcal → dispread → colprof → profcheck)
display-section-cli = ArgyllCMS Command Preview
display-section-verify = Verification Report (ΔE2000)
display-section-history = Calibration History & Drift Trend
display-section-terminal = Raw Terminal Escape Hatch (PTY)
display-select-monitor = Target Display
display-oled-on = OLED ABL Guard: ON (10%)
display-oled-off = OLED ABL Guard: OFF
display-oled-sub = 10% patch area over black surround to avoid OLED Auto Brightness Limiter (ABL)
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = Print Soft-Proof (D50 · 90 cd/m² · L*)
display-preset-native = Native Profile Only
display-target-wp = White Point (K)
display-target-xy = Custom White Point CIE (x, y)
display-target-lum = Target Luminance (cd/m²)
display-target-curve = Tone Response Curve
display-target-gamma = Custom Gamma
display-target-quality = Calibration Quality
display-quality-low = Fast (-ql)
display-quality-medium = Medium (-qm)
display-quality-high = High (-qh)
display-ccss-import = Import CCSS / CCMX
display-ccss-clear = Clear Spectral Correction
display-ccmx-wizard = Build 3×3 CCMX Matrix
display-wizard-start = Start Auto Calibration
display-wizard-osd-done = OSD Tuned — Continue Auto Run
display-wizard-cancel = Cancel Auto Wizard
display-wizard-skip-osd = Skip OSD Tuning (Laptop / Fixed Panel)
display-wizard-auto-deploy = Auto-Deploy ICC & Save History on Pass
display-step-dispcal = 1. Calibrate (dispcal)
display-step-dispread = 2. Read (dispread)
display-step-colprof = 3. Profile (colprof)
display-step-profcheck = 4. Verify (profcheck)
display-step-stop = Stop Active Job
display-action-hud = Tuning HUD
display-action-start = Start Measurement
display-action-terminal = Terminal Drawer
display-action-record-history = Record Snapshot
display-action-export-html = Export HTML Report
display-action-export-csv = Export History CSV
display-preflight-wayland = Native Wayland session: wp_color_manager_v1 identity patch surface and compositor ICC deployment active.
display-preflight-oled = OLED panel: keep patch area at or below 10% over a black background to avoid ABL brightness limiting.
display-verify-line = ΔE2000 mean {$mean} · 95th {$p95} · max {$max} ({$patch}) · {$status}
display-history-summary = {$count} recorded runs · Latest {$cct} K · Mean ΔE {$mean}
display-history-empty = No history entries yet for this display. Click Record Snapshot to save to local ledger.
verify-pass = PASS
verify-fail = FAIL

# Display Uniformity (ISO 12646)
uniformity-title = Display Luminance & White-Point Uniformity (ISO 12646)
uniformity-grid-9 = 9-Point (3×3)
uniformity-grid-25 = 25-Point (5×5)
uniformity-measure-cell = Measure Selected Cell
uniformity-measure-demo = Populate Reference Grid
uniformity-reset = Reset Grid
uniformity-criterion = ISO 12646 criterion: luminance deviation ≤ 10% and white-point ΔE2000 ≤ 3.0 vs center

# Raw PTY keys & sample replays
pty-key-space = Key: Space
pty-key-continue = Key: 7 (Continue)
pty-key-esc = Key: Esc
pty-replay-i1d = Replay i1Display
pty-replay-i1p = Replay i1Pro
pty-replay-spyder = Replay Spyder
pty-replay-munki = Replay ColorMunki

# Tuning HUD
hud-title = Hardware White Point & Luminance Tuning
hud-luminance = Luminance
hud-cct = Color Temp (CCT)
hud-de = White Point ΔE
hud-rgb-gain = RGB Channel Offset (Adjust Display OSD Gains)
hud-hint-cool = White point too cool (current {$current} K, target {$target} K): reduce display blue gain.
hud-hint-warm = White point too warm (current {$current} K, target {$target} K): increase display blue gain.
hud-hint-ok = White point and luminance are within tolerance. Ready for automated measurement.

# Printer module
printer-title = Printer Profiling (.colproj)
printer-breadcrumb = 1. Target Sheet  ›  2. Unmanaged Print  ›  3. Strip Scan  ›  4. Build Profile
printer-resume-note = Allow inkjet charts to dry 12–24 hours. Click any row on the strip map to re-scan it immediately.
printer-section-chart = Target Sheet Layout & Unmanaged Print
printer-section-workbench = Strip Scan Workbench (chartread -r)
printer-section-pipeline = Closed-Loop Printer Pipeline (targen → printtarg → chartread → colprof)
printer-paper-size = Paper Size
printer-fwa-toggle = Optical Brightener Compensation (-f FWA)
printer-ink-limit = Total Ink Limit (CMYK)
printer-step-targen = 1. Generate Patches (targen)
printer-step-printtarg = 2. Layout Chart (printtarg)
printer-step-chartread = 3. Read Strips (chartread)
printer-step-colprof = 4. Build ICC (colprof)
printer-rescan-row-hint = Click any row on the strip map to re-scan from that row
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
scanner-breadcrumb = 1. Import 16-bit TIFF  ›  2. 4-Corner Fiducials  ›  3. scanin & Profile
scanner-section-target = Target Template & 16-bit Pre-Flight Audit
scanner-section-canvas = 16-bit Viewport & 4-Corner Fiducials (Neutral Surround)
scanner-mode-corners = Drag Corners Mode
scanner-mode-pan = Pan Canvas Mode
scanner-action-import-tiff = Import 16-bit TIFF
scanner-action-import-ref = Select Reference File (.txt/.cie)
scanner-action-reset-view = Reset View & Corners
scanner-step-scanin = 1. Extract Patches (scanin)
scanner-step-colprof = 2. Build ICC (colprof)
scanner-zoom-in = Zoom +
scanner-zoom-out = Zoom -
scanner-margin-down = Margin -5%
scanner-margin-up = Margin +5%
scanner-target-summary = {$label} ({$cht}) · Margin {$shrink}% · Zoom {$zoom}% · {$file} ({$w}×{$h}, {$bits}-bit)
scanner-outliers-line = Flagged variance / dust outliers: {$list}
scanner-loupe-label = 2.5× Corner Loupe
scanner-input-ok = Uncompressed 16-bit linear TIFF; no highlight clipping or unexpected embedded ICC detected.
scanner-clip-warning = {$count} clipped highlight pixel(s) (>= 65500 / 65535); reduce scan exposure.

# Spot & Spectral
spot-title = Spot & Spectral Meter
spot-section-live = Live Telemetry & SPD (380–730 nm)
spot-swatch-measured = Measured
spot-swatch-reference = Reference
spot-luminance = Luminance
spot-cct = CCT
spot-de = ΔE2000
spot-cri = CRI (Est.)
spot-ambient-advice = Ambient Target Luminance
spot-apply-recommended = Apply to Display Target
spot-continuous = Continuous Polling
spot-no-ref = No reference set
spot-de-ref = ΔE2000 vs Ref: {$de}
spot-mode-ambient = Mode: Ambient (-a)
spot-mode-emissive = Mode: Emissive (-yl)
spot-action-measure = Trigger Reading
spot-action-set-ref = Set Reference
spot-action-run-live = Run Live spotread

# ICC Profiles, Dual Comparator & 3D LUT (.cube)
profiles-title = ICC Profiles & 3D LUT
profiles-subtab-inspector = ICC Inspector & Compare
profiles-subtab-lut3d = 3D LUT (.cube) Export
profiles-section-dirs = System & Local ICC Profiles
profiles-section-inspector = Profile Inspector (moxcms + vcgt/MHC2)
profiles-section-gamut = Dual-ICC Gamut Overlay
profiles-section-deploy = OS & Wayland Compositor Deployment
profiles-section-lut3d = 3D LUT (.cube) Video / Grading Export
profiles-lut-source = Source Color Space
profiles-lut-grid = 3D Cube Size
profiles-lut-intent = Rendering Intent
profiles-lut-export = Export .cube 3D LUT
profiles-lut-note = Compatible with DaVinci Resolve, madVR, OBS, and ReShade. Uses ArgyllCMS collink when available with pure-Rust moxcms fallback.
profiles-action-import = Import Primary .icc / .icm
profiles-action-import-compare = Import 2nd Compare ICC
profiles-action-compare-p3 = Compare: Built-in Display P3
profiles-action-compare-srgb = Compare: Built-in sRGB
profiles-action-clear-compare = Clear Comparison
profiles-deploy-action = Deploy to Active Output
profiles-deploy-apply-cmd = Apply Command
profiles-deploy-bypass = Calibration Bypass Command
profiles-empty = 0 ICC files in {$dir} (built-in sRGB / P3 references loaded for inspection)
profiles-found = {$count} system profile(s) found; select an entry below to inspect tags & VCGT
profiles-meta-line = Class: {$class} · Space: {$space} · Size: {$size} B · VCGT: {$vcgt} · MHC2: {$mhc2}

# Instruments, Runtime & Wireless Patch Server
instruments-title = Instruments, Runtime & Wireless Patch Server
instruments-section-runtime = ArgyllCMS 3.5+ Runtime
instruments-section-usb = USB Hardware & Permission Probe
instruments-section-wireless = LAN Wireless Patch Server (Phone / TV / Browser)
instruments-section-receiver = Fullscreen Wireless Patch Receiver (Device Under Test)
instruments-action-download = Download Official ArgyllCMS 3.5.0
instruments-action-import-archive = Import Offline .tgz / .zip
instruments-usb-empty = No matching color instrument VID/PID found on USB bus.
instruments-manifest-line = Official {$version} archive: {$url}
instruments-manifest-none = No prebuilt archive manifest for this target (install system package or select local bin directory).
wireless-start = Start LAN Patch Server
wireless-stop = Stop Patch Server
wireless-stopped = Stopped. Start to pair a phone or TV browser as an OLED-safe full-screen patch client.
wireless-running = Listening: {$url} · Patch Scale: {$scale}% · Seq #{$seq}
wireless-patch-white = Send White (100%)
wireless-patch-gray = Send 50% Gray
wireless-patch-red = Send Red Primary
wireless-receiver-enter = Enter Fullscreen Patch Receiver
wireless-receiver-exit = Exit Fullscreen Patch
wireless-receiver-hint = Enter desktop server URL (e.g. http://192.x.x.x:port) to render OLED-safe fullscreen patches.

# Native Wayland Color Management & Test Patch Window
wayland-section-title = Native Wayland Color Pipeline (wp_color_manager_v1)
wayland-status-cm = Connected: {$compositor} · wp_color_manager_v1 v{$ver} · {$depth} · Identity patch ready
wayland-status-basic = Connected: {$compositor} · Compositor / colord ICC path (no wp_color_manager_v1 global)
wayland-status-inactive = Not in a Wayland session (auto-enables wp_color_manager_v1 & 10-bit SHM patch under native Wayland)
wayland-dweb-title = ArgyllCMS Wayland Patch Bridge (-dweb)
wayland-dweb-sub = Automatically launches native 10-bit Wayland identity patch surface when dispcal/dispread starts
wayland-patch-open = Open Native Wayland Patch Window
wayland-patch-close = Close Wayland Patch
wayland-patch-fullscreen = Fullscreen on Target Output
wayland-patch-windowed = Windowed Patch

# Preferences & Persistence
settings-title = Preferences
settings-tab-general = General & Appearance
settings-tab-targets = Default Targets
settings-tab-runtime = Argyll & Paths
settings-tab-about = About Achroma
settings-section-general = Appearance, Locale & Persistent Config (config.toml)
settings-neutral-lock-sub = Zero-chroma dark gray applies only when explicitly selected as Appearance; switching tabs never flips window theme
settings-vcgt-guard = Tray VCGT Guard (Reapply Gamma LUT after games/wake)
settings-argyll-path = Custom ArgyllCMS bin Directory
settings-jobs-path = Session Jobs Directory
settings-dweb-port = Wayland -dweb Bridge Port
settings-about-body = Achroma v1.2.0 (Apache-2.0) pairs a pure-Rust color science core with five true OS-native UI shells (Linux, macOS, Windows, Android, iOS). Desktop Standard releases aggregate official standalone ArgyllCMS 3.5.0 external binaries (AGPL-3.0; see bundled License.txt).

# Tray & Dialog Actions
tray-vcgt-active = VCGT Guard: Active
tray-vcgt-paused = VCGT Guard: Paused

dialog-cancel = Cancel
dialog-install = Install Profile
action-rescan = Rescan
action-close = Close

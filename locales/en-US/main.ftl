# Achroma English UI copy (concise, instrument-grade)

app-name = Achroma
app-version = Achroma v1.4.0 · Apache-2.0

# Navigation groups & routes
group-calibration = Calibration
group-tools = Tools
group-devices = Devices
group-connected = Instruments

nav-display = Display
nav-printer = Printer
nav-scanner = Scanner
nav-spot = Spot & Spectral
nav-profiles = Profiles
nav-instruments = Instruments
nav-settings = Settings

# Header & Appearance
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
shell-menu-title = Menu
shell-shortcuts-hint = Shortcuts: Mod+, Preferences · Mod+H Tuning HUD · Mod+R Rescan
shell-collapse-nav = Collapse Sidebar
action-dismiss = Dismiss
action-reset-defaults = Reset Defaults
action-browse = Browse
action-inspect = Inspect
action-active = Active

# Sidebar compact status
sidebar-argyll-ready = ArgyllCMS Ready
sidebar-argyll-missing = ArgyllCMS Unavailable

# KPI labels & wizard stages
kpi-gamut = Gamut (sRGB / P3)
kpi-space = Color Space
kpi-patches = Patches
kpi-progress = Progress
kpi-file = Image
kpi-resolution = Resolution
kpi-zoom = Zoom / Area
kpi-outliers = Outliers
display-target-preset = Preset
printer-color-space = Color Space
printer-instrument = Instrument
printer-patches = Patches
printer-illuminant = Illuminant
scanner-target-label = Target
spot-swatch-stage-title = Swatch Comparison
instruments-runtime-hint = Runs as an isolated external process
wizard-stage-idle = Ready
wizard-stage-dispcal = Calibrating white & gray
wizard-stage-osd-confirm = Waiting for OSD confirmation
wizard-stage-dispread = Measuring patches
wizard-stage-colprof = Building ICC profile
wizard-stage-profcheck = Verifying ΔE2000
wizard-stage-deploying = Applying ICC profile
wizard-stage-completed = Calibration complete
wizard-stage-failed = Failed
wizard-step-1 = White
wizard-step-2 = OSD
wizard-step-3 = Read
wizard-step-4 = Profile
wizard-step-5 = Verify
display-section-advanced = Manual Steps & Terminal
spot-section-telemetry = Chromaticity & Ambient

# General status
status-no-instrument = No meter connected
status-instrument-ready = {$model} · {$transport} · Ready
status-argyll-missing = ArgyllCMS 3.0+ not found. Download 3.5.0 or choose a local directory.
status-argyll-missing-library = ArgyllCMS needs {$library}. Install the missing system library and rescan.
status-argyll-missing-xss = ArgyllCMS needs libXss.so.1. On Ubuntu or Debian, install libxss1 and rescan.
status-argyll-legacy = System PATH has older ArgyllCMS ({$version}); install standalone 3.5.0 instead.
status-argyll-ready = ArgyllCMS {$version}
status-downloading = Downloading & verifying SHA-256 for ArgyllCMS 3.5.0…

# Display module
display-title = Display Calibration
display-subtab-calibrate = Calibrate & Verify
display-subtab-uniformity = Uniformity
display-breadcrumb = Device · Targets · Tune · Profile & Verify
display-section-device = Display & Meter
display-section-target = Calibration Targets
display-section-wizard = Auto Calibration
display-section-pipeline = Manual Commands
display-section-cli = Command Preview
display-section-verify = Verification (ΔE2000)
display-section-history = Drift History
display-section-terminal = Terminal Output (PTY)
display-select-monitor = Target Display
display-oled-on = OLED ABL Guard: On
display-oled-off = OLED ABL Guard: Off
display-oled-sub = Keeps patch area at 10% over black to avoid OLED ABL brightness limiting
display-preset-srgb = sRGB · D65 / 120 nit
display-preset-p3 = Display P3 · D65 / 120 nit
display-preset-softproof = Soft-Proof · D50 / 90 nit
display-preset-native = Native Gamut
display-target-wp = White Point (K)
display-target-xy = Custom CIE (x, y)
display-target-lum = Luminance (cd/m²)
display-target-curve = Tone Curve
display-target-gamma = Custom Gamma
display-target-quality = Quality
display-quality-low = Fast
display-quality-medium = Standard
display-quality-high = High
display-ccss-import = Spectral Correction (CCSS / CCMX)
display-ccss-clear = Clear
display-ccmx-wizard = Create CCMX example
display-ccmx-example = CCMX example (not applied)
display-ccmx-live = Measure CCMX (ccxxmake)
display-oeminst = Import OEM Corrections (oeminst)
display-mode-flag = Measurement Mode
display-patch-count = Profiling Patches
display-colprof-algo = Profile Algorithm
display-verify-standard = Verification Standard
display-independent-verify = Independent validation chart
display-bypass-now = Calibration Bypass
display-wizard-start = Start Calibration
display-wizard-osd-done = OSD Done — Continue
display-wizard-cancel = Stop
display-wizard-skip-osd = Skip OSD Tuning
display-wizard-auto-deploy = Auto-Apply ICC on Pass
display-step-dispcal = White & Gray (dispcal)
display-step-dispread = Read Patches (dispread)
display-step-colprof = Build ICC (colprof)
display-step-profcheck = Verify (profcheck)
display-step-stop = Stop Job
display-action-hud = Tuning HUD
display-action-start = Measure
display-action-terminal = Terminal
display-action-record-history = Save Snapshot
display-action-export-html = Export HTML
display-action-export-csv = Export CSV
display-preflight-wayland = Native Wayland: wp_color_manager_v1 patch surface and ICC deployment active
display-preflight-oled = OLED panel: keep patch area at 10% over black to avoid ABL
display-verify-line = Mean {$mean} · P95 {$p95} · Max {$max} ({$patch}) · {$status}
display-history-summary = {$count} runs · Latest {$cct} K · Mean ΔE {$mean}
display-history-empty = No recorded runs yet
verify-pass = PASS
verify-fail = FAIL
verify-pending = Pending
uniformity-sample = Sample
uniformity-need-reading = Take a new emissive reading with the live meter in Spot before recording this cell.

# Display Uniformity (ISO 12646)
uniformity-title = Display Uniformity (ISO 12646)
uniformity-grid-9 = 9-Point (3×3)
uniformity-grid-25 = 25-Point (5×5)
uniformity-measure-cell = Measure Cell
uniformity-measure-demo = Sample Grid
uniformity-reset = Reset
uniformity-criterion = Criterion: ΔLum ≤ 10% and white-point ΔE2000 ≤ 3.0 vs center

# Raw PTY keys & sample replays
pty-key-space = Space
pty-key-continue = Continue (7)
pty-key-esc = Esc
pty-replay-i1d = Replay i1Display
pty-replay-i1p = Replay i1Pro
pty-replay-spyder = Replay Spyder
pty-replay-munki = Replay ColorMunki

# Tuning HUD
hud-title = Hardware White Point & Luminance
hud-luminance = Luminance
hud-cct = CCT
hud-de = White ΔE
hud-rgb-gain = RGB Gain Offset
hud-hint-cool = Too cool ({$current} K vs {$target} K): lower blue gain
hud-hint-warm = Too warm ({$current} K vs {$target} K): raise blue gain
hud-hint-ok = Within tolerance — ready to continue
hud-osd-black = 1 Black Level
hud-osd-white-point = 2 White Point
hud-osd-white-level = 3 White Level
hud-osd-check-all = 6 Check All
hud-waiting-live = Waiting for live instrument telemetry

# Printer module
printer-title = Project Name
printer-breadcrumb = Chart · Print · Scan · Profile
printer-resume-note = Let inkjet prints dry 12–24 h; click any strip row to re-scan it
printer-section-chart = Chart Setup
printer-section-workbench = Strip Scan Workbench
printer-section-pipeline = Measure & Build
printer-paper-size = Paper Size
printer-fwa-toggle = Optical Brightener (FWA)
printer-ink-limit = Total Ink Limit (CMYK)
printer-step-targen = Generate
printer-step-printtarg = Layout
printer-step-chartread = Read Strips
printer-step-colprof = Build ICC
printer-rescan-row-hint = Click any row to select and re-scan
printer-sheet-summary = {$name} · {$pages}p {$paper} · {$rows}×{$cols} · {$channel}
printer-row-status = Row {$row} ({$done}/{$total}) · L → R
printer-action-scan-ok = Simulate Pass
printer-action-scan-err = Simulate Speed Error
printer-action-white-tile = Calibrate Tile
printer-action-export-tiff = Export 16-bit Chart
printer-action-save-proj = Save Project
printer-action-open-proj = Open Project
printer-strip-error = Row {$row} ({$index}/{$total}) scanned too fast — return to start and scan steadily

# Scanner module
scanner-title = Scanner Profiling
scanner-breadcrumb = Image · Fiducials · Profile
scanner-section-target = Target & Source
scanner-section-canvas = 16-bit Viewport & Fiducials
scanner-mode-corners = Corners
scanner-mode-pan = Pan
scanner-action-import-tiff = Import TIFF
scanner-action-import-ref = Import Reference
scanner-action-reset-view = Reset
scanner-step-scanin = Extract Patches
scanner-step-colprof = Build ICC
scanner-zoom-in = +
scanner-zoom-out = −
scanner-margin-down = Area −5%
scanner-margin-up = Area +5%
scanner-target-summary = {$label} ({$cht}) · Area {$shrink}% · Zoom {$zoom}% · {$file} ({$w}×{$h}, {$bits}-bit)
scanner-outliers-line = Outliers: {$list}
scanner-loupe-label = 2.5× Corner Loupe
scanner-input-ok = 16-bit Linear · No Clipping · Untagged
scanner-clip-warning = {$count} clipped pixels (≥ 65500) — lower scan exposure

# Spot & Spectral
spot-title = Spot & Spectral
spot-section-live = Spectral Distribution (380–730 nm)
spot-swatch-measured = Measured
spot-swatch-reference = Reference
spot-luminance = Luminance
spot-cct = CCT
spot-de = ΔE2000
spot-cri = CRI
spot-ambient-advice = Suggested Luminance
spot-apply-recommended = Apply
spot-continuous = Continuous
spot-no-ref = No Reference
spot-de-ref = ΔE2000 vs Ref: {$de}
spot-mode-ambient = Ambient
spot-mode-emissive = Display
spot-action-measure = Measure
spot-action-set-ref = Set Ref
spot-action-run-live = Live Meter

# ICC Profiles, Dual Comparator & 3D LUT (.cube)
profiles-title = Profiles & 3D LUT
profiles-subtab-inspector = Inspector & Compare
profiles-subtab-lut3d = 3D LUT Export (.cube)
profiles-section-dirs = System Profiles
profiles-section-inspector = Profile Inspector
profiles-section-gamut = Gamut Comparison
profiles-section-deploy = Apply Profile
profiles-section-lut3d = 3D LUT Export (.cube)
profiles-lut-source = Source Space
profiles-lut-grid = Cube Size
profiles-lut-intent = Rendering Intent
profiles-lut-export = Export .cube
profiles-lut-note = Compatible with DaVinci Resolve, OBS, mpv, and madVR
profiles-action-import = Import ICC
profiles-action-import-compare = Import Compare
profiles-action-compare-p3 = Display P3
profiles-action-compare-srgb = sRGB
profiles-action-clear-compare = None
profiles-deploy-action = Apply to Display
profiles-deploy-apply-cmd = Apply Command
profiles-deploy-bypass = Calibration Bypass
profiles-empty = No ICC profiles in {$dir} (using built-in reference)
profiles-found = {$count} profile(s) found
profiles-meta-line = {$class} · {$space} · {$size} B · VCGT {$vcgt} · MHC2 {$mhc2}

# Instruments, Runtime & Wireless Patch Server
instruments-title = Instruments
instruments-section-runtime = ArgyllCMS Runtime
instruments-section-usb = USB Instruments
instruments-section-wireless = Wireless Patch Server
instruments-section-receiver = Fullscreen Patch Receiver
instruments-action-download = Download 3.5.0
instruments-action-import-archive = Import Archive
instruments-usb-empty = No supported USB meters detected
instruments-manifest-line = Official {$version}: {$url}
instruments-manifest-none = No prebuilt archive for this architecture; use a local directory
wireless-start = Start Server
wireless-stop = Stop Server
wireless-stopped = Scan QR from a phone or TV browser to display fullscreen test patches
wireless-running = {$url} · Scale {$scale}% · #{$seq}
wireless-patch-white = White
wireless-patch-gray = 50% Gray
wireless-patch-red = Red
wireless-receiver-enter = Fullscreen Patch Receiver
wireless-receiver-exit = Exit Fullscreen
wireless-receiver-hint = Enter desktop server URL to receive OLED-safe fullscreen patches

# Native Wayland Color Management & Test Patch Window
wayland-section-title = Wayland Color Pipeline
wayland-status-cm = {$compositor} · wp_color_manager_v1 v{$ver} · {$depth}
wayland-status-basic = {$compositor} · Compositor / colord ICC
wayland-status-inactive = X11 session (native Wayland patch auto-enables on Wayland)
wayland-dweb-title = Wayland Patch Bridge (-dweb)
wayland-dweb-sub = Launches native 10-bit Wayland patch window during measurement
wayland-patch-open = Open Test Patch
wayland-patch-close = Close Patch
wayland-patch-fullscreen = Fullscreen
wayland-patch-windowed = Windowed

# Preferences & Persistence
settings-title = Preferences
settings-tab-general = General
settings-tab-targets = Defaults
settings-tab-runtime = Runtime & Paths
settings-tab-about = About
settings-section-general = Appearance & Language
settings-neutral-lock-sub = Full-window zero-chroma gray applies only when Neutral Gray is explicitly selected
settings-vcgt-guard = VCGT Guard (Reapply LUT after wake or fullscreen apps)
settings-argyll-path = ArgyllCMS bin Directory
settings-jobs-path = Session Jobs Directory
settings-dweb-port = Wayland Bridge Port
settings-about-body = Achroma v1.4.0 (Apache-2.0). Pure-Rust core with native OS interfaces. Desktop Standard packages include standalone ArgyllCMS 3.5.0 binaries (AGPL-3.0; see bundled License.txt).

# Tray & Dialog Actions
tray-vcgt-active = VCGT Guard: Active
tray-vcgt-paused = VCGT Guard: Paused

dialog-cancel = Cancel
dialog-install = Install Profile
action-rescan = Rescan
action-close = Close

# v1.4.0 UI controls, localized runtime notices & onboarding
menu-preferences = Preferences
menu-hud = Tuning HUD
menu-rescan = Rescan Environment
menu-quit = Quit Achroma
onboarding-title = ArgyllCMS 3.0+ Required
onboarding-body = Download SHA-256 verified official ArgyllCMS 3.5.0 or choose your local bin directory in Settings to run live calibrations.
profiles-search-placeholder = Filter profiles…
profiles-builtin-p3 = Built-in Display P3
profiles-builtin-srgb = Built-in sRGB
profiles-vcgt-autostart = Install Login VCGT Loader
profiles-tags-label = Tags
profiles-icc-version = Version
intent-perceptual = Perceptual
intent-relative = Relative Colorimetric
intent-absolute = Absolute Colorimetric
color-space-gray = Grayscale
curve-native = Native
curve-pq = PQ (ST.2084 HDR)
curve-hlg = HLG (HDR)
badge-sample-data = Sample Data
badge-live-data = Live Telemetry
scanner-clip-banner = Highlight clipping detected ({$pct}%) — lower scan exposure
display-export-verify-csv = Export Patches CSV
display-export-verify-json = Export Verify JSON

# Runtime prompts & notices (localized)
prompt-white-tile = Place spectrophotometer on white reference tile and press Space.
prompt-interactive-menu = Interactive menu ready: adjust display OSD gains, then click Continue (7).
prompt-place-sensor = Place instrument on display patch window and press Space.
prompt-ready-strip = Ready to scan strip {$row} (L → R).
notice-job-busy = Finish or stop the current ArgyllCMS job first.
notice-job-stopped = Stopped active ArgyllCMS job.
notice-job-started = Started live ArgyllCMS PTY job: {$tool}
notice-job-failed = {$tool} exited with an error. Check the PTY console.
notice-verify-passed = Verification passed (mean ΔE {$mean}, max ΔE {$max}).
notice-verify-failed = Verification failed (mean ΔE {$mean}, max ΔE {$max}). Profile not applied.
notice-verify-missing = profcheck returned no valid CIEDE2000 summary.
notice-profile-built = Built & inspected ICC profile: {$path}
notice-argyll-missing = ArgyllCMS 3.0+ not found. Download/Import 3.5.0 or use Mock Replay to preview {$tool}.
notice-argyll-legacy = ArgyllCMS {$version} is below 3.0.0. Install official 3.5.0 in Instruments or Settings.
notice-argyll-installed = Installed {$count} ArgyllCMS files into {$dir}
notice-argyll-downloading = Downloading & verifying ArgyllCMS {$version} in background…
notice-argyll-already-running = ArgyllCMS download or installation is already in progress…
notice-config-reset = Reset preferences to factory defaults.
notice-defaults-saved = Saved current calibration targets as startup defaults.
notice-argyll-dir-saved = Saved ArgyllCMS directory and rescanned runtime.
notice-jobs-dir-saved = Saved session jobs directory.
notice-snapshot-saved = Saved calibration history snapshot #{$index}.
notice-verify-first = Run profile verification before saving a snapshot or exporting a report.
notice-scanner-need-tiff = Import a 16-bit target TIFF file first before running scanin.
notice-scanner-need-ref = Select a target reference file (.txt/.cie) before running scanin.
notice-lut-exported = Exported {$size}³ 3D LUT (.cube): {$path}
notice-lut-failed = 3D LUT export failed: {$err}
notice-tiff-exported = Exported untagged 16-bit chart TIFF: {$path}
notice-tiff-need-argyll = Run printtarg (or install ArgyllCMS) first to export a printable scannable chart TIFF.
notice-colproj-saved = Saved .colproj archive ({$count} files): {$path}
notice-colproj-failed = .colproj operation failed: {$err}
notice-html-saved = Saved HTML verification report: {$path}
notice-csv-saved = Exported CSV data: {$path}
notice-json-saved = Exported JSON verification report: {$path}
notice-ambient-applied = Applied ambient-recommended luminance: {$nits} cd/m²

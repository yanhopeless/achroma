# Achroma English engineering copy (concise, instrument-grade)

app-name = Achroma

nav-display = Display
nav-printer = Printer
nav-scanner = Scanner
nav-spot = Spot & Spectral
nav-profiles = Profiles
nav-instruments = Instruments
nav-settings = Settings

mode-neutral-gray = Neutral Gray
mode-system-theme = System Theme
locale-switch = 中文 / EN

status-no-instrument = No supported color instrument detected. Connect via USB and choose Rescan.
status-instrument-ready = {$model} · {$transport} · Ready
status-argyll-missing = ArgyllCMS 3.0+ not found. Download official 3.5.x to app data directory or select a local path.
status-argyll-legacy = Legacy ArgyllCMS ({$version}) found on PATH. Install standalone 3.5.x into app data without modifying system packages.
status-argyll-ready = ArgyllCMS {$version}

display-title = Display Calibration & Verification
display-section-device = Target Display & Instrument
display-section-target = Calibration Targets
display-section-cli = ArgyllCMS Command Preview
display-section-verify = Verification Report (ΔE2000)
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
display-preflight-wayland = Wayland session detected: ICC verification and compositor registration are available; direct VCGT calibration requires X11.
display-preflight-oled = OLED panel: keep patch area at or below 10% over a black background to avoid ABL brightness limiting.
display-verify-line = ΔE2000 mean {$mean} · 95th {$p95} · max {$max} ({$patch}) · {$status}
verify-pass = PASS
verify-fail = FAIL

pty-key-space = Key: Space
pty-key-continue = Key: 7 (Continue)
pty-key-esc = Key: Esc
pty-replay-i1d = Replay i1Display Sample

hud-title = Hardware White Point & Luminance Tuning
hud-hint-cool = White point too cool (current {$current} K, target {$target} K): reduce display blue gain.
hud-hint-warm = White point too warm (current {$current} K, target {$target} K): increase display blue gain.
hud-hint-ok = White point and luminance are within tolerance. Ready for automated measurement.

printer-title = Printer Profiling (.colproj)
printer-resume-note = Allow inkjet charts to dry 12–24 hours before reading. Projects persist as .colproj archives for resume on desktop or Android.
printer-section-chart = Target Sheet Layout & Unmanaged Print
printer-section-workbench = Strip Scan Workbench (chartread -r)
printer-sheet-summary = {$name} · {$pages} page(s) {$paper} · {$rows} rows × {$cols} cols · {$channel}
printer-row-status = Row {$row} ({$done} / {$total}) · Direction: L → R · CLI: {$cli}
printer-action-scan-ok = Simulate Strip Read (Pass)
printer-action-scan-err = Simulate Speed Error
printer-action-white-tile = Calibrate White Tile
printer-strip-error = Strip {$row} ({$index} / {$total}) read failed: scan too fast. Return instrument to row start and scan at steady speed.

scanner-title = Scanner & Camera Target Profiling
scanner-section-target = Target Template & Sampling Margin
scanner-section-canvas = 4-Corner Fiducial Alignment & .cht Sampling Boxes
scanner-margin-down = Margin -5%
scanner-margin-up = Margin +5%
scanner-target-summary = {$label} ({$cht}) · Inner margin {$shrink}% · {$audit}
scanner-outliers-line = Flagged variance / dust outliers: {$list}
scanner-input-ok = Uncompressed 16-bit linear TIFF; no highlight clipping or unexpected embedded ICC detected.

spot-title = Spot & Spectral Meter
spot-section-live = Live Telemetry & SPD (380–730 nm)
spot-no-ref = No reference set
spot-de-ref = ΔE2000 vs Ref: {$de}
spot-mode-ambient = Mode: Ambient (-a)
spot-mode-emissive = Mode: Emissive (-yl)
spot-action-measure = Trigger Reading
spot-action-set-ref = Set Reference

profiles-title = ICC Profiles & Gamut Inspector
profiles-section-dirs = System ICC Directories
profiles-section-gamut = CIE 1976 u'v' Gamut Comparator
profiles-empty = 0 ICC profiles found in {$dir}
profiles-found = {$count} profile(s): {$list}

instruments-title = Instruments & ArgyllCMS Runtime
instruments-section-runtime = ArgyllCMS 3.0+ Runtime
instruments-section-usb = USB Hardware & Permission Probe
instruments-usb-empty = No matching color instrument VID/PID found on USB bus.
instruments-manifest-line = Official {$version} archive: {$url}
instruments-manifest-none = No prebuilt archive manifest for this target.

settings-title = Preferences
settings-section-general = Appearance, Locale & VCGT Guard

tray-vcgt-active = VCGT Guard: Active
tray-vcgt-paused = VCGT Guard: Paused

dialog-cancel = Cancel
dialog-install = Install Profile
action-rescan = Rescan
action-close = Close

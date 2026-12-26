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
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = Print Soft-Proof (D50 · 90 cd/m² · L*)
display-preset-native = Native Profile Only
display-action-hud = Open Tuning HUD
display-action-start = Start Measurement
display-action-verify = Verify Only
display-preflight-wayland = Wayland session detected: ICC verification and compositor registration are available; direct VCGT calibration requires X11.
display-preflight-oled = OLED panel: keep patch area at or below 10% over a black background to avoid ABL brightness limiting.

hud-title = Hardware White Point & Luminance Tuning
hud-hint-cool = White point too cool (current {$current} K, target {$target} K): reduce display blue gain.
hud-hint-warm = White point too warm (current {$current} K, target {$target} K): increase display blue gain.
hud-hint-ok = White point and luminance are within tolerance. Ready for automated measurement.

printer-title = Printer Profiling (.colproj)
printer-resume-note = Allow inkjet charts to dry 12–24 hours before reading. Projects persist as .colproj archives for resume on desktop or Android.
printer-strip-error = Strip {$row} ({$index} / {$total}) read failed: scan too fast. Return instrument to row start and scan at steady speed.

scanner-title = Scanner & Camera Target Profiling
scanner-clip-warning = Highlight clipping detected ({$count} white patches >= 65500 / 65535). Lower scanner exposure and re-import.
scanner-input-ok = Uncompressed 16-bit linear TIFF; no highlight clipping or unexpected embedded ICC detected.

spot-title = Spot & Spectral Meter
spot-action-measure = Trigger Reading
spot-action-white-tile = Calibrate White Tile

profiles-title = ICC Profiles & Gamut Inspector
instruments-title = Instruments & ArgyllCMS Runtime
settings-title = Preferences

dialog-cancel = Cancel
dialog-install = Install Profile
action-rescan = Rescan
action-close = Close

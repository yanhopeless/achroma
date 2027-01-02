# Changelog

All notable changes to Achroma are documented in this file.

## [v1.4.0] - 2027-01-02

### Color Science & Accuracy
- Replaced heuristic CRI estimator with authentic **CIE 13.3-1995 `Ra` / `R9`** calculation (10 nm CIE 1931 2° CMFs, TCS01–TCS09, CIE D-illuminant / Planckian reference, von Kries adaptation) plus Planckian `Duv`, Bradford chromatic adaptation, `delta_e_76`, and chromaticity-only `delta_c_2000`.
- Fixed ICC v4 profile parsing in `achroma-color`: properly unadapts `rXYZ`/`gXYZ`/`bXYZ` via validated `chad` inversion (and `media_white_point` fallback), parses `lumi`, ICC version, rendering intent, separate `vcgt` vs `rTRC`/`gTRC`/`bTRC`, and samples LUT-only (`A2B0`/`B2A0`) profiles when matrix primaries are absent.
- Fixed `Rec.709` 3D LUT source space to true **BT.1886 (γ2.4)**, added **Adobe RGB** and **Rec.2020 PQ** spaces, added `vcgt` 1D LUT baking into `.cube` outputs, and made `.cube` generation fail explicitly on invalid ICC files.
- Added exact 2D projective homography (`Homography2D`) and perspective-rectified 16-bit TIFF export for `scanin` corner alignment, plus IT8.7 24-step grayscale ramp (`GS01..GS24`) and `.cht` text parser.
- Added multi-standard verification (`ISO 12646`, `sRGB`, `Display P3`, `Rec.709 / BT.1886`, `ISO 12647 / FOGRA`), RMS ΔE, gray balance max ΔC, and chromaticity-only center ΔC in ISO 12646 uniformity evaluation.

### ArgyllCMS, Hardware HAL & Pro Workflows
- Fixed multi-line `spotread -s` spectral output accumulation, ANSI escape stripping, real `dispcal` CCT calculation, `spotread -T` CRI/TLCI/Duv parsing, and strip pass label extraction.
- Added live `ccxxmake` CCMX measurement, `oeminst` OEM correction import, `collink -a <cal>`, HDR `PQ`/`HLG` tone curves, measurement mode (`-y`), patch count (`32–512`), `colprof` algorithm (`-as`/`-ag`/`-ax`/`-al`), and optional independent validation chart (`targen` → `dispread` → `profcheck`).
- Implemented real **VCGT Guard** background watchdog (`dispwin -d<n> -L`) + Linux XDG autostart installer, and **Calibration Bypass** across KWin, GNOME Mutter, Hyprland, X11, Windows, and macOS.
- Completed GNOME Mutter `colormgr` activation (`import-profile` + `device-add-profile` + `device-make-profile-default`), fixed Hyprland monitor geometry preservation, fixed macOS `dispwin -I`, and implemented real Windows (`WmiMonitorID`/`Get-PnpDevice`) and macOS (`system_profiler`/`ioreg`) display & USB probes.
- Wired `DwebPatchBridge` to both the native 10-bit Wayland patch surface and the LAN wireless patch server, replaced per-frame 33 MB Wayland SHM allocations with streaming row writes, and forwarded `ARGYLL_ANDROID_USB_FD` into child PTY environments.
- Wired real `printtarg` 16-bit TIFF chart export and perspective-rectified scanner `scanin` input; unified history storage on `history.toml` with automatic legacy `history.json` migration.

### Five-Platform Native UI Parity & UX
- **Linux (GTK4/Libadwaita)**: Live 125ms Tuning HUD with directional CCT guidance and OSD `1`/`2`/`3`/`6` buttons, fixed Terminal drawer auto-collapse, keyboard shortcuts (`Ctrl+1..6`, `Esc`), first-run onboarding card, full pro display/printer/scanner/profile controls, profile search filter, and Wayland patch color picker.
- **macOS (SwiftUI)**: Resolved `Cmd+H` shortcut conflict (`Shift+Cmd+H`), live Tuning HUD with OSD buttons and auto-open, synced Settings/Target input drafts on preset/reset changes, onboarding banner, full pro controls, and localized menu/toolbar strings.
- **Windows (WinUI 3)**: Converted static Tuning HUD to live-updating dialog with OSD buttons, fixed Spot Continuous trigger during live `spotread`, added keyboard accelerators (`Ctrl+R`, `Ctrl+Shift+H`, `Esc`), in-place profile search filter, onboarding banner, and full pro controls; removed unused `AllowUnsafeBlocks`.
- **Android (Compose Material 3)**: Fixed stale snapshot version capture in polling loop, added `ReentrantReadWriteLock` session guard alongside Rust `Arc` JNI registry, proportional chart scaling, Display TRC chart, Scanner target/clipping/`+5%` controls, Wireless Red patch, optional release keystore signing, and R8/ProGuard shrinking.
- **iOS (SwiftUI)**: Offloaded `poll_wireless_receiver` onto a dedicated background `DispatchQueue` (eliminating main-thread network freezes), added `PrivacyInfo.xcprivacy`, Display TRC & quality controls, Printer/Scanner/Wireless parity, and v1.4.0 metadata.

### Security, Packaging & CI/CD
- Pinned all 5 official ArgyllCMS 3.5.0 SHA-256 checksums in both runtime `installer.rs` (fail-closed) and `.github/workflows/release.yml`; added atomic staging, `usb/` subdir preservation, and traversal/reserved-name guards.
- Eliminated Android JNI cross-thread UAF via global `Arc<Mutex<AchromaController>>` registry, wrapped all C-ABI entrypoints in `catch_unwind` with NaN sanitization, bounded HTTP header reads and worker threads in `achroma-net`, enforced LAN pairing tokens, neutralized CSV formula injection, and added zip-bomb/TIFF OOM caps.
- Scoped udev rules (`55-Argyll.rules`) to USB devices and product-scoped Klein/JETI FTDI adapters while adding ColorHug, Konica Minolta, Techkon, and Sequel instruments; added AppStream metainfo, enhanced macOS `Info.plist`, least-privilege CI permissions, and race-free `SHA256SUMS.txt` merging.

## [v1.3.2] - 2026-12-30
- Required verified outputs before automatic ICC deployment; targeted selected display index on Windows/X11.
- Added per-patch P95 and worst-patch reporting, strict uniformity completion checks, and missing `libXss.so.1` detection on Linux.

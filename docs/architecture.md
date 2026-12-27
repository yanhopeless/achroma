# Achroma Architecture (v1.1.0)

## Single Pure-Rust Core + Five True OS-Native UI Shells

Achroma separates color science, ArgyllCMS orchestration, and hardware I/O from native OS UI shells so every platform delivers authentic system controls, materials, and ergonomics without duplicating color math:

1. **Shared Pure-Rust Core (`crates/achroma-*`)**:
   - `achroma-color`: CIEDE2000, Sutherland–Hodgman gamut coverage, 3×3 CCMX least-squares solver, CGATS parser, `moxcms` ICC v2/v4 inspection (including v4 parametric curves, `vcgt`, `MHC2`), pure-Rust `.cube` 3D LUT generator, ISO 12646 9-pt/25-pt uniformity evaluator, CRI `Ra/R9` estimator, 16-bit TIFF audit/mip pyramid, and quad-aware outlier detection.
   - `achroma-argyll`: ArgyllCMS 3.5+ sidecar/managed/`PATH` discovery, archive installer, typed CLI builders (`dispcal`, `dispread`, `targen`, `printtarg`, `chartread`, `scanin`, `colprof`, `profcheck`, `spotread`, `collink`), `portable-pty` runner (with clean iOS sandbox stub), streaming PTY parser, and Wayland `-dweb` HTTP patch bridge.
   - `achroma-session`: `config.toml` persistence (`theme_mode`, `skip_osd_tuning`, `auto_deploy_on_pass`), structured per-session job folders, `.colproj` ZIP bundles, untagged 16-bit chart TIFF export, EDID calibration history ledger, CSV & offline HTML reports.
   - `achroma-charts`: Toolkit-agnostic adaptive Light/Dark `DrawList` vector emitters (`FillRect`, `FillPolygon`, `StrokePolyline`, `FillCircle`, `DrawText`) for CIE 1931 xy / 1976 u'v', dual-ICC gamut overlay, 1D TRC/VCGT, 48-band rainbow SPD spectrum, Display Uniformity 9/25-pt heatmap, ΔE2000 heatmap, drift trend, printer strip workbench, scanner `.cht` overlay, and native Canvas QR.
   - `achroma-hal`: Pure-Rust Wayland `wp_color_manager_v1` probe & double-buffered 10-bit `XRGB2101010` / 8-bit SHM identity patch surface, KWin/Mutter/Hyprland/X11/macOS/Windows ICC deployment, EDID & USB probes, and Android/iOS mobile platform descriptors.
   - `achroma-net`: Pure-Rust LAN wireless patch HTTP server and mobile patch receiver client.
   - `achroma-core`: Unidirectional state machine, 4-mode appearance state (`System`, `Light`, `Dark`, `NeutralGray`), 5-stage auto calibration wizard, and Mozilla Fluent (`.ftl`) zh-CN / en-US copy.
   - `achroma-ffi`: Unified `AchromaController` exposed directly in-process to Rust (Linux), via C-ABI (`libachroma_ffi.a` / `achroma_ffi.dll`) to Swift/C# (macOS/iOS/Windows), and via Android JNI (`libachroma_ffi.so`) to Kotlin.

2. **Five True OS-Native Shells (`apps/`)**:
   - **Linux (`apps/linux-adwaita`)**: Pure Rust `gtk4-rs` + `libadwaita-rs` (`AdwNavigationSplitView`, `AdwComboRow`, `AdwSpinRow`, `AdwPreferencesDialog`, `GestureDrag`, native Wayland, x86_64 & ARM64).
   - **macOS (`apps/macos-swiftui`)**: SwiftUI + AppKit (`NavigationSplitView`, `.inspector`, `Settings`, `MenuBarExtra`, Universal arm64 + x86_64).
   - **Windows (`apps/windows-winui3`)**: C# WinUI 3 / Windows App SDK (`NavigationView`, `MicaBackdrop`, `BreadcrumbBar`, `InfoBar`, unpackaged portable `.zip`, x86_64 & ARM64).
   - **Android (`apps/android-compose`)**: Kotlin + Jetpack Compose Material 3 (Monet Dynamic Color, adaptive Phone/Tablet nav, SAF I/O, `UsbManager` OTG FD bridge, Fullscreen Wireless Patch Receiver, arm64-v8a).
   - **iOS (`apps/ios-swiftui`)**: SwiftUI 17+ Universal iPhone (`TabView`) + iPad (`NavigationSplitView`) app linking `libachroma_ffi.a`, OLED-safe Fullscreen Wireless Patch Receiver (`isIdleTimerDisabled`), Files `.fileImporter`/`.fileExporter`, arm64 unsigned `.ipa`.

3. **Explicit Appearance Modes & Localized Neutral Surrounds**:
   - Four explicit modes: **Follow System**, **Light**, **Dark**, and **Neutral Gray (`#1C1C1C`)**.
   - Switching tabs never flips window light/dark theme; strict zero-chroma neutral dark surrounds are isolated to optical work zones (16-bit scanner stage, Spot color swatch comparison frame, Tuning HUD, and active calibration patch window).

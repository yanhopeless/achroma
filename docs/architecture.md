# Achroma Architecture (v1.0.0)

## Single Pure-Rust Core + Four True OS-Native UI Shells

Achroma separates color science, ArgyllCMS orchestration, and hardware I/O from native OS UI shells so every platform delivers authentic system controls, materials, and ergonomics without duplicating color math:

1. **Shared Pure-Rust Core (`crates/achroma-*`)**:
   - `achroma-color`: CIEDE2000, Sutherland–Hodgman gamut coverage, 3×3 CCMX least-squares solver, CGATS parser, `moxcms` ICC v2/v4 inspection (including v4 parametric curve types 0–4, `vcgt`, `MHC2`), 16-bit TIFF audit/mip pyramid, and quad-aware outlier detection.
   - `achroma-argyll`: ArgyllCMS 3.5+ sidecar/managed/`PATH` discovery, archive installer, typed CLI builders (`dispcal`, `dispread`, `targen`, `printtarg`, `chartread`, `scanin`, `colprof`, `profcheck`, `spotread`), `portable-pty` runner, streaming PTY parser, and Wayland `-dweb` HTTP patch bridge.
   - `achroma-session`: `config.toml` persistence, structured per-session job folders, `.colproj` ZIP bundles, untagged 16-bit chart TIFF export, EDID calibration history ledger, CSV & offline HTML reports.
   - `achroma-charts`: Toolkit-agnostic `DrawList` vector emitters (CIE 1931 xy / 1976 u'v', dual-ICC gamut overlay, 1D TRC/VCGT, SPD spectrum, ΔE2000 heatmap, drift trend, printer strip workbench, scanner `.cht` overlay, native Canvas QR).
   - `achroma-hal`: Pure-Rust Wayland `wp_color_manager_v1` probe & double-buffered 10-bit `XRGB2101010` / 8-bit SHM identity patch surface, KWin/Mutter/Hyprland/X11/macOS/Windows ICC deployment, EDID & USB instrument probes.
   - `achroma-net`: Pure-Rust LAN wireless patch HTTP server and Android patch receiver client.
   - `achroma-core`: Unidirectional state machine and Mozilla Fluent (`.ftl`) zh-CN / en-US copy.
   - `achroma-ffi`: Unified `AchromaController` exposed directly in-process to Rust (Linux), via C-ABI (`libachroma_ffi.a` / `achroma_ffi.dll`) to Swift/C# (macOS/Windows), and via Android JNI (`libachroma_ffi.so`) to Kotlin.

2. **Four True OS-Native Shells (`apps/`)**:
   - **Linux (`apps/linux-adwaita`)**: Pure Rust `gtk4-rs` + `libadwaita-rs` (`AdwNavigationSplitView`, `AdwHeaderBar`, `AdwPreferencesDialog`, `GestureDrag`, native Wayland, x86_64 & ARM64).
   - **macOS (`apps/macos-swiftui`)**: SwiftUI + AppKit (`NavigationSplitView`, `.inspector`, `Settings`, `MenuBarExtra`, Universal arm64 + x86_64).
   - **Windows (`apps/windows-winui3`)**: C# WinUI 3 / Windows App SDK (`NavigationView`, `MicaBackdrop`, `BreadcrumbBar`, `InfoBar`, unpackaged portable `.zip`, x86_64 & ARM64).
   - **Android (`apps/android-compose`)**: Kotlin + Jetpack Compose Material 3 (Monet Dynamic Color, adaptive Phone/Tablet nav, SAF I/O, `UsbManager` OTG FD bridge, Fullscreen Wireless Patch Receiver, arm64-v8a).

3. **Zero-Chroma Measurement Discipline**:
   - Browsing inherits each OS's genuine widgets, materials, and dynamic accent colors.
   - Active measurement, hardware tuning HUD, scanner fiducial alignment, and spot metering switch automatically to strict zero-chroma neutral dark gray (`#1C1C1C` / `#262626`), with a persistent manual lock toggle.

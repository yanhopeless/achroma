# Achroma Architecture & Release Roadmap (v0.2.0 – v1.0.0)

## Core Architecture: Pure-Rust Core + Unified FFI + Four True OS-Native UI Shells

To deliver **100% genuine operating-system UI design languages** (real OS widget trees, native motion physics, accessibility, and system materials) without duplicating a single line of color science or hardware logic, Achroma separates its stack into:

1. **Shared Pure-Rust Core (`crates/achroma-*`)**:
   - `achroma-color`, `achroma-argyll`, `achroma-session`, `achroma-charts`, `achroma-hal` (including pure-Rust native Wayland `wp_color_manager_v1` & 10-bit SHM patch surface), `achroma-net`, `achroma-core`.
   - Charts and 16-bit scanner viewports emit framework-independent `DrawList` vector commands and downsampled `RGBA8` pixel buffers; native shells only draw them onto their native Canvas.
2. **Cross-Language Bridge (`crates/achroma-ffi`)**:
   - **Linux**: Direct in-process Rust calls (zero FFI overhead).
   - **macOS & Android**: Mozilla **UniFFI** generated Swift and Kotlin bindings.
   - **Windows**: Stable C-ABI (`achroma_ffi.dll`) consumed via C# P/Invoke.
3. **Four True OS-Native Shells (Monorepo `apps/`)**:
   - **Linux (`apps/linux-adwaita`)**: Pure Rust `gtk4-rs` + `libadwaita-rs` (`AdwNavigationSplitView`, `AdwHeaderBar`, `AdwPreferencesDialog`, `AdwSwitchRow`, native Wayland).
   - **macOS (`apps/macos-swiftui`)**: SwiftUI + AppKit (`NavigationSplitView`, `.inspector`, `Settings` scene, native macOS vibrancy / Liquid Glass).
   - **Windows (`apps/windows-winui3`)**: C# + WinUI 3 / Windows App SDK (`NavigationView`, `MicaBackdrop`, `SettingsCard`, `InfoBar`, self-contained portable `.zip`).
   - **Android (`apps/android-compose`)**: Kotlin + Jetpack Compose Material 3 (Dynamic Color Monet, `NavigationSuiteScaffold`, `ModalBottomSheet`, native `UsbManager` OTG FD bridge).
4. **Achromatic Measurement Discipline**:
   - Browsing inherits 100% OS-native materials and dynamic accent colors; entering measurement, tuning HUD, scanner fiducial alignment, or spot metering switches automatically to strict zero-chroma neutral dark gray (`#1C1C1C`), with a manual lock toggle.

---

## Release Milestones

### `v0.2.0` — Native Wayland Engine & Offline Workflow Closure (Baseline)
- **Native Wayland (`crates/achroma-hal/src/wayland.rs`)**: Pure-Rust `wayland-client` + `wp_color_manager_v1` live capability/output colorimetry probe, native 10-bit `XRGB2101010` / 8-bit SHM calibration patch surface with `wp_color_management_surface_v1` identity passthrough, ArgyllCMS `-dweb` bridge, and compositor-native ICC deployment (KWin `kscreen-doctor`, GNOME Mutter `colormgr`, Hyprland `hyprctl`).
- **Offline workflow closure**: Interactive 16-bit scanner workbench with draggable 4 corners + 2.5× loupe, real `moxcms` ICC inspector & dual-ICC CIE overlay, EDID-keyed calibration history + CSV + self-contained HTML report, live LAN wireless patch server with embedded QR code SVG.

### `v0.3.0` (Phase 1) — Real ArgyllCMS Runner/Downloader, `achroma-ffi`, and True Linux GTK4/Libadwaita App
- Live ArgyllCMS 3.5.x downloader (SHA-256 verified) + offline archive importer + real background `portable-pty` orchestration for `dispcal`, `dispread`, `spotread`, `chartread`, `scanin`, `colprof`, and `profcheck`.
- `crates/achroma-ffi`: Complete UniFFI + C-ABI snapshot, action dispatcher, `DrawList`, and 16-bit RGBA viewport bridge.
- `apps/linux-adwaita`: Genuine pure-Rust GTK4 + Libadwaita native Wayland desktop application + Flatpak manifest.

### `v0.4.0` (Phase 2) — True macOS SwiftUI & Windows WinUI 3 Native Apps
- `apps/macos-swiftui`: Genuine SwiftUI + AppKit `.app` built via UniFFI on `macos-latest`.
- `apps/windows-winui3`: Genuine C# WinUI 3 self-contained portable `.zip` built via `achroma_ffi.dll` on `windows-latest`.

### `v0.5.0` / `v1.0.0` (Phase 3) — True Android Compose Material 3 APK & `nsh` Retirement
- `apps/android-compose`: Genuine Kotlin Jetpack Compose Material 3 APK built on `ubuntu-latest` Android SDK runner with SAF + `UsbManager` OTG FD support.
- Retire transitional `nsh` UI crate (`crates/achroma-ui`) once all 4 true OS-native shells pass automated CI builds and packaging.

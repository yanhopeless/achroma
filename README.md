<p align="center">
  <img src="assets/icons/achroma-128.png" width="84" height="84" alt="Achroma Logo" />
</p>

<h1 align="center">Achroma</h1>

<p align="center">
  <strong>English</strong> | <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/yanhopeless/achroma/releases">
    <img src="https://img.shields.io/github/v/release/yanhopeless/achroma?label=Release" alt="Release" />
  </a>
  <a href="https://github.com/yanhopeless/achroma/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/yanhopeless/achroma/ci.yml?branch=main&label=CI" alt="CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-blue.svg" alt="License: Apache-2.0" />
  </a>
</p>

Cross-platform GUI for **ArgyllCMS 3.0+** combining a single **pure-Rust color science, hardware & Wayland (`wp_color_manager_v1`) core** with **four 100% OS-native UI shells** (Linux GTK4/Libadwaita, macOS SwiftUI, Windows WinUI 3, Android Jetpack Compose Material 3). Covers display, printer, scanner, and spot/spectral calibration.

---

## Platform Shells & Capability Matrix

| Platform | Native UI Toolkit | Display Calibration & Profile Deployment | Printer / Scanner / Spot |
| :--- | :--- | :--- | :--- |
| **Linux (Wayland & X11)** | Pure Rust **GTK 4 + Libadwaita 1.5** (`AdwNavigationSplitView`, `AdwHeaderBar`, `AdwPreferencesDialog`) | Native `wp_color_manager_v1` output probe, 10-bit `XRGB2101010` / 8-bit identity patch window (`wp_color_management_surface_v1`), Argyll `-dweb` bridge, KWin (`kscreen-doctor`), GNOME (`colormgr`), Hyprland (`hyprctl`), X11 (`dispwin`) | Full (`targen`, `printtarg`, `chartread`, `scanin`, `spotread`, 16-bit scanner + 2.5× loupe) |
| **macOS 14+** | **SwiftUI + AppKit** (`NavigationSplitView`, `.inspector`, `Settings`, `MenuBarExtra`) | Full `dispcal` / `dispread` / `colprof` / ColorSync profile install (verification-only when XDR Reference Mode locks pipeline) | Full + native `NSOpenPanel` / `NSSavePanel` + Metal SwiftUI `Canvas` |
| **Windows 10/11** | **C# WinUI 3 / Windows App SDK** (`NavigationView`, `MicaBackdrop`, `BreadcrumbBar`, `InfoBar`) | Full `dispcal` / `dispread` / `colprof` / WCS + Tray VCGT guard (self-contained portable `.zip`) | Full + native Windows pickers + `WriteableBitmap` 16-bit scanner |
| **Android 8–15** | **Kotlin + Jetpack Compose Material 3** (Android 12+ Monet Dynamic Color, adaptive Phone `NavigationBar` / Tablet `NavigationRail`) | Verification, LUT/ICC inspection, external TV/monitor meter, LAN wireless patch server | Full + `UsbManager` OTG FD bridge + SAF document import + touch 2.5× loupe |

## Design Conventions

- **100% OS-native while browsing, zero-chroma neutral gray while measuring**: Browsing inherits each platform's genuine widgets, physics, materials (`Mica`, macOS vibrancy, Libadwaita, Material You Monet). Entering measurement, hardware tuning, scanner fiducial alignment, or spot metering switches automatically to strict neutral dark gray (`#1C1C1C` / `#262626`), with a manual lock toggle.
- **Zero duplicated color math**: All scientific plots (CIE 1931 xy / 1976 u'v', dual-ICC gamut overlay, 1D VCGT/TRC, ΔE2000 heatmap, calibration drift trend, printer strip grid, IT8/ColorChecker `.cht` overlay, SPD) are generated as portable `DrawList` vector commands in `achroma-charts` and rendered directly on each platform's native Canvas.
- **Native Wayland color management**: Pure-Rust `wayland-client` socket client (`achroma-hal`) binds `wp_color_manager_v1` and `wl_shm` directly without XWayland, supporting 10-bit `XRGB2101010` calibration patches and compositor-native ICC deployment.
- **CLI transparency & PTY escape hatch**: Every workflow displays the exact ArgyllCMS command line and exposes a raw PTY console (`Space`, `7`, `Esc`, etc.) plus SHA-256 verified official ArgyllCMS 3.5.x archive download/import.

## Architecture

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000, Sutherland-Hodgman gamut coverage, 3x3 CCMX solver, CGATS, moxcms ICC + vcgt/MHC2, 16-bit TIFF mip pyramid
│   ├── achroma-argyll/      # Argyll 3.0+ discovery, 3.5.x SHA-256 archive installer, CLI builders (incl. Wayland -dweb), portable-pty runner, mock fixtures
│   ├── achroma-session/     # .colproj ZIP archive, untagged 16-bit chart TIFF encoder, EDID history ledger, CSV & offline HTML verification reports
│   ├── achroma-charts/      # Toolkit-agnostic CIE / Dual-ICC / TRC / SPD / Strip / ΔE / Trend / IT8 DrawLists & QR SVG
│   ├── achroma-hal/         # Pure-Rust Wayland wp_color_manager_v1 + 10-bit SHM patch surface, KWin/Mutter/Hyprland ICC deploy, EDID & USB probes
│   ├── achroma-net/         # Pure-Rust LAN wireless patch server (HTTP/JSON + LAN IPv4 discovery + OLED patch scale)
│   ├── achroma-core/        # Unidirectional state machine & Mozilla Fluent (.ftl) bilingual copy
│   └── achroma-ffi/         # Shared AchromaController + C-ABI (libachroma_ffi.a / achroma_ffi.dll) + Android JNI (libachroma_ffi.so)
├── apps/
│   ├── linux-adwaita/       # True native Linux app (pure Rust gtk4-rs + libadwaita-rs + Flatpak manifest)
│   ├── macos-swiftui/       # True native macOS app (SwiftUI + AppKit + static libachroma_ffi.a)
│   ├── windows-winui3/      # True native Windows 11 app (C# WinUI 3 + Mica + achroma_ffi.dll)
│   ├── android-compose/     # True native Android app (Kotlin Compose Material 3 + JNI libachroma_ffi.so + UsbManager OTG)
│   └── ui-preview/          # Headless 16-bit viewport/chart/PTY/LAN benchmark & smoke runner
├── locales/                 # zh-CN & en-US Fluent bundles
├── assets/                  # Master SVG/PNG/adaptive icons, Linux .desktop, macOS Info.plist, udev 55-Argyll.rules
└── docs/                    # Architecture spec, roadmap, and Android AGPL-3.0 Argyll patch guide
```

## Build & Test

### 1. Rust Core & FFI Unit Tests (all OSes)

```sh
cargo test --workspace
cargo run --release -p achroma-ui-preview
```

### 2. Linux Native App (GTK 4 + Libadwaita + Wayland)

```sh
sudo apt-get install -y libgtk-4-dev libadwaita-1-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
cargo run --manifest-path apps/linux-adwaita/Cargo.toml --release
```

### 3. macOS Native App (SwiftUI + AppKit)

```sh
cargo build -p achroma-ffi --release
swift build --package-path apps/macos-swiftui -c release \
  -Xlinker -L"$PWD/target/release" -Xlinker -lachroma_ffi
```

### 4. Windows Native App (C# WinUI 3 Portable)

```powershell
cargo build -p achroma-ffi --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3
Copy-Item target\release\achroma_ffi.dll dist\winui3\achroma_ffi.dll -Force
```

### 5. Android Native App (Kotlin Compose Material 3 APK)

```sh
# Cross-compile libachroma_ffi.so (arm64-v8a) into apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## License & ArgyllCMS Isolation

- **Achroma** (this repository) is licensed under [Apache-2.0](LICENSE).
- Desktop builds invoke external official **ArgyllCMS 3.0+** binaries via PTY without static linking (discovered on `PATH` or installed via SHA-256 verified archive into Achroma's isolated app data directory).
- On Android, cross-compiled ArgyllCMS binaries with the `usbio.c` `UsbManager` FD patch live in a separate **AGPL-3.0** repository (`argyll-android-core`; see [docs/android-argyll-patch.md](docs/android-argyll-patch.md)).

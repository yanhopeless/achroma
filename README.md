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

Open-source cross-platform GUI for **ArgyllCMS 3.5+**. Built around a single **pure-Rust color science, hardware, and native Wayland (`wp_color_manager_v1`) core** paired with **four OS-native UI shells** across **6 architectures**: Linux x86_64 & ARM64 (GTK 4 + Libadwaita), macOS Universal arm64 + x86_64 (SwiftUI + AppKit), Windows x86_64 & ARM64 (C# WinUI 3 + Mica), and Android arm64-v8a (Kotlin Jetpack Compose Material 3).

---

## Release Editions & Supported Architectures

Desktop releases ship in two variants:
- **Standard (`*-bundled`)**: Aggregates unmodified official standalone **ArgyllCMS 3.5.0** executables (`argyll/bin`, `ref/`, `License.txt`) for zero-setup calibration out of the box.
- **Lite (`*-lite`)**: Native app shell only; discovers ArgyllCMS on `PATH`, a custom directory in Preferences, or downloads official 3.5.0 in the background.

| Platform & Arch | Native UI Shell | Closed-Loop Calibration & Deployment |
| :--- | :--- | :--- |
| **Linux x86_64 & ARM64** | Pure Rust **GTK 4 + Libadwaita 1.5** (`AdwNavigationSplitView`, `AdwPreferencesDialog`, `GestureDrag`) | Native `wp_color_manager_v1`, double-buffered 10-bit `XRGB2101010` identity patch window + automatic Argyll `-dweb` bridge, KWin (`kscreen-doctor`), GNOME (`colormgr`), Hyprland (`hyprctl`), X11 (`dispwin`) |
| **macOS 14+ Universal** (`arm64 + x86_64`) | **SwiftUI + AppKit** (`NavigationSplitView`, `.inspector`, `Settings`, `MenuBarExtra`) | Full `dispcal` → `dispread` → `colprof` → `profcheck` + ColorSync install + native `NSOpenPanel`/`NSSavePanel` + Metal `Canvas` |
| **Windows 10/11 x86_64 & ARM64** | **C# WinUI 3 / Windows App SDK** (`NavigationView`, `MicaBackdrop`, `BreadcrumbBar`, `InfoBar`) | Unpackaged portable `.zip`, full display/printer/scanner/spot pipelines, WCS / `dispwin` deploy, Tray VCGT guard |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3** (Monet Dynamic Color, Phone `NavigationBar` / Tablet `NavigationRail`) | Spot/spectral meter, dual-ICC comparator, 16-bit scanner alignment + 2.5× loupe, SAF `.colproj`/HTML/CSV I/O, `UsbManager` OTG FD bridge, and **Fullscreen Wireless Patch Receiver** |

## Closed-Loop Calibration Workflows

- **Display**: Multi-display selector, custom White Point (K), Luminance (cd/m²), TRC (`2.2`, `sRGB`, `L*`, `BT.1886`, `Native`), Quality (`-ql`/`-qm`/`-qh`), OLED 10% ABL guard, CCSS import & 3×3 CCMX matrix wizard (`solve_ccmx_3x3`), dedicated Hardware Tuning HUD, automatic session job folders chaining `dispcal` → `targen`+`dispread` → `colprof` → `profcheck`, and persistent EDID drift history + offline HTML/CSV reports.
- **Printer (`.colproj`)**: Editable job name, RGB/CMYK/Grayscale, `A4`/`Letter`/`A3`, `i1Pro`/`ColorMunki`/`SpyderPrint`, CMYK ink limit, `-f` optical brightener (FWA) compensation, `D50`/`D65` illuminant, untagged 16-bit chart TIFF export, live `targen` → `printtarg` → `chartread -r` → `colprof`, and resumable `.colproj` ZIP bundles preserving intermediate `.ti1`/`.ti2`/`.ti3`/`.icc` files.
- **Scanner & Camera**: 16-bit linear TIFF audit & mip-pyramid renderer (switches to full-res crop above 1.5× zoom), draggable 4-corner fiducials with 2.5× loupe, live quad-aware dust/variance outlier detection, `.txt`/`.cie` reference picker, and live `scanin` → `colprof`.
- **Spot, Spectral & ICC Comparator**: Multi-line `spotread -s` XYZ/Lab/CCT/Lux/SPD spectrum parsing, `moxcms` ICC v2/v4 inspection (including v4 parametric curves types 0–4, `vcgt`, `MHC2`), clickable system ICC list, and dual-ICC CIE 1931 xy / 1976 u'v' gamut comparison.
- **Zero-Chroma Measurement Discipline & Persistence**: Inherits native OS chrome while browsing; automatically switches to strict zero-chroma neutral dark gray (`#1C1C1C` / `#262626`) during measurement, tuning, scanner alignment, and spot metering. All preferences persist to `config.toml`.

## Architecture

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000, gamut coverage, 3x3 CCMX solver, CGATS, moxcms ICC v4 + vcgt/MHC2, 16-bit TIFF & quad outlier detection
│   ├── achroma-argyll/      # Argyll 3.5+ sidecar/PATH discovery, archive installer, CLI builders, portable-pty runner, Wayland -dweb HTTP bridge
│   ├── achroma-session/     # config.toml persistence, session job folders, .colproj ZIP, untagged 16-bit chart TIFF, EDID history, HTML/CSV reports
│   ├── achroma-charts/      # Toolkit-agnostic DrawLists (CIE, Dual-ICC, TRC, SPD, Strip Grid, ΔE Heatmap, Drift Trend, IT8 Overlay, Native Canvas QR)
│   ├── achroma-hal/         # Pure-Rust Wayland wp_color_manager_v1 + double-buffered 10-bit SHM patch, KWin/Mutter/Hyprland/dispwin deploy, EDID & USB
│   ├── achroma-net/         # Pure-Rust LAN wireless patch HTTP server & Android patch receiver client
│   ├── achroma-core/        # Unidirectional state machine & Mozilla Fluent (.ftl) zh-CN / en-US copy
│   └── achroma-ffi/         # Shared AchromaController + C-ABI (libachroma_ffi.a / achroma_ffi.dll) + Android JNI (libachroma_ffi.so)
├── apps/
│   ├── linux-adwaita/       # Native Linux app (GTK 4 + Libadwaita 1.5 + Flatpak manifest)
│   ├── macos-swiftui/       # Native macOS app (SwiftUI + AppKit + Universal arm64/x86_64)
│   ├── windows-winui3/      # Native Windows 10/11 app (C# WinUI 3 + Mica + x64/ARM64)
│   ├── android-compose/     # Native Android app (Kotlin Compose Material 3 + JNI + UsbManager OTG)
│   └── ui-preview/          # Headless 16-bit viewport/chart/PTY/LAN benchmark & smoke runner
├── locales/                 # zh-CN & en-US Fluent bundles
├── assets/                  # SVG/PNG/adaptive icons, .desktop, Info.plist, udev 55-Argyll.rules
└── docs/                    # Architecture spec & Android AGPL-3.0 Argyll patch guide
```

## Build from Source

```sh
# 1. Core workspace tests & benchmark (all OSes)
cargo test --workspace
cargo run --release -p achroma-ui-preview

# 2. Linux (x86_64 or ARM64)
sudo apt-get install -y libgtk-4-dev libadwaita-1-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
cargo build --manifest-path apps/linux-adwaita/Cargo.toml --release

# 3. macOS (Universal arm64 + x86_64)
cargo build -p achroma-ffi --target aarch64-apple-darwin --release
cargo build -p achroma-ffi --target x86_64-apple-darwin --release
swift build --package-path apps/macos-swiftui -c release --arch arm64 \
  -Xlinker -L"$PWD/target/aarch64-apple-darwin/release" -Xlinker -lachroma_ffi

# 4. Windows (x64 or ARM64)
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 5. Android (arm64-v8a APK)
# Cross-compile libachroma_ffi.so into apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## License & ArgyllCMS Isolation

- **Achroma** (this repository) is licensed under [Apache-2.0](LICENSE).
- Standard desktop bundles aggregate unmodified official standalone **ArgyllCMS 3.5.0** executables invoked strictly via external PTY processes (no static linking). ArgyllCMS is licensed under **AGPL-3.0**; every Standard release ships official `License.txt` and source archive attribution (`ARGYLL_NOTICE.txt`).
- On Android, cross-compiled ArgyllCMS binaries with the `usbio.c` `UsbManager` FD patch live in a separate **AGPL-3.0** repository (see [docs/android-argyll-patch.md](docs/android-argyll-patch.md)).

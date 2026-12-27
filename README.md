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

Open-source cross-platform GUI for **ArgyllCMS 3.5+**. Built around a single **pure-Rust color science, hardware, and native Wayland (`wp_color_manager_v1`) core** paired with **five OS-native UI shells** across **7 architectures**: Linux x86_64 & ARM64 (GTK 4 + Libadwaita), macOS Universal arm64 + x86_64 (SwiftUI + AppKit), Windows x86_64 & ARM64 (C# WinUI 3 + Mica), Android arm64-v8a (Kotlin Jetpack Compose Material 3), and iOS 17+ arm64 (SwiftUI universal iPhone/iPad).

---

## Release Editions & Supported Architectures

Desktop releases ship in two variants:
- **Standard (`*-bundled`)**: Aggregates unmodified official standalone **ArgyllCMS 3.5.0** executables (`argyll/bin`, `ref/`, `License.txt`) for zero-setup calibration out of the box.
- **Lite (`*-lite`)**: Native app shell only; discovers ArgyllCMS on `PATH`, a custom directory in Preferences, or downloads official 3.5.0 in the background.

| Platform & Arch | Native UI Shell | Closed-Loop Calibration & Deployment |
| :--- | :--- | :--- |
| **Linux x86_64 & ARM64** | Pure Rust **GTK 4 + Libadwaita 1.5** (`AdwNavigationSplitView`, `AdwComboRow`, `AdwSpinRow`, `AdwPreferencesDialog`) | Native `wp_color_manager_v1`, double-buffered 10-bit `XRGB2101010` identity patch window + automatic Argyll `-dweb` bridge, KWin (`kscreen-doctor`), GNOME (`colormgr`), Hyprland (`hyprctl`), X11 (`dispwin`) |
| **macOS 14+ Universal** (`arm64 + x86_64`) | **SwiftUI + AppKit** (`NavigationSplitView`, `.inspector`, `Settings`, `MenuBarExtra`) | 1-click Auto Wizard (`dispcal` → `dispread` → `colprof` → `profcheck`), ColorSync install, Uniformity 9/25-pt, `.cube` 3D LUT export, Metal `Canvas` |
| **Windows 10/11 x86_64 & ARM64** | **C# WinUI 3 / Windows App SDK** (`NavigationView`, `MicaBackdrop`, `BreadcrumbBar`, `InfoBar`) | Unpackaged portable `.zip`, full display/printer/scanner/spot pipelines, WCS / `dispwin` deploy, Tray VCGT guard |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3** (Monet Dynamic Color, Phone `NavigationBar` / Tablet `NavigationRail`) | Spot/spectral meter + CRI, Uniformity 9/25-pt, Dual-ICC & `.cube` 3D LUT export, 16-bit scanner Corner/Pan + 2.5× loupe, SAF `.colproj`/HTML/CSV I/O, `UsbManager` OTG FD bridge, **Fullscreen Wireless Patch Receiver** |
| **iOS 17+ `arm64`** | **SwiftUI Universal** (iPhone `TabView` / iPad `NavigationSplitView`) | Unsigned `.ipa` (AltStore / SideStore / Sideloadly / TrollStore), OLED-safe **Fullscreen Wireless Patch Receiver**, LAN Patch Server + QR, Spot/CRI/SPD, Uniformity 9/25-pt, Dual-ICC & `.cube` 3D LUT via iOS Files, Scanner & Printer workbenches |

## Core Capabilities

- **4 Explicit Appearance Modes & Adaptive Charts**: Choose **Follow System** (default), **Light**, **Dark**, or **Neutral Gray (`#1C1C1C`)**. Switching to Scanner or Spot never forces the whole window dark; neutral reference surrounds stay strictly localized inside the 16-bit target stage, split color swatch frame, Hardware Tuning HUD, and calibration patch surface. All charts adapt cleanly to Light and Dark palettes with axis ticks, legends, translucent CIE locus, and a 48-band visible-spectrum rainbow SPD plot (`380–730 nm`).
- **Display Calibration, 1-Click Wizard & Uniformity**: Multi-display selector, 5-stage **1-Click Auto Closed-Loop Wizard** (`dispcal` → `targen/dispread` → `colprof` → `profcheck` → optional auto-deploy) with "Skip OSD Tuning" for laptops, arbitrary Kelvin (`3000–10000 K`), explicit CIE `x, y` (`-w x,y`), luminance (`40–1000 cd/m²`), custom Gamma (`1.0–3.6`), OLED 10% ABL guard, CCSS import & 3×3 CCMX solver, interactive **9-pt (3×3) / 25-pt (5×5) Display Uniformity Test** (ISO 12646), EDID drift history, and offline HTML/CSV reports.
- **Profiles & 3D LUT (`.cube`) Generator**: `moxcms` ICC v2/v4 inspection (including v4 parametric curves, `vcgt`, `MHC2`), dual-ICC CIE 1931 xy / 1976 u'v' gamut overlay, and `17³ / 33³ / 65³` `.cube` 3D LUT generation (`Rec.709`, `sRGB`, `Display P3`, `Rec.2020`) via Argyll `collink` with pure-Rust `moxcms` fallback for DaVinci Resolve, OBS, and mpv.
- **Printer (`.colproj`)**: Editable project name, RGB/CMYK/Grayscale, `A4`/`Letter`/`A3`, `i1Pro`/`ColorMunki`/`SpyderPrint`, ink limit, `-f` FWA compensation, `D50`/`D65`, untagged 16-bit chart TIFF export, live `targen` → `printtarg` → `chartread -r` → `colprof`, click-any-row-to-rescan strip workbench, and resumable `.colproj` ZIP bundles.
- **Scanner & Camera**: 16-bit linear TIFF audit & mip-pyramid renderer, `[Drag Corners | Pan Canvas]` mode toggle, draggable 4-corner fiducials with 2.5× loupe, live quad-aware dust/variance outlier detection, `.txt`/`.cie` reference picker, and live `scanin` → `colprof`.
- **Spot & Spectral Meter**: Multi-line `spotread -s` XYZ/Lab/xy/u'v'/CCT/Lux/SPD spectrum parsing, split `Measured | Reference` color swatch inside a neutral surround, estimated CRI `Ra / R9`, continuous polling, and ISO 12646 ambient Lux -> monitor luminance recommendation with 1-click Apply.

## Architecture

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000, gamut coverage, 3x3 CCMX, CGATS, moxcms ICC v4 + 3D LUT (.cube), Uniformity, 16-bit TIFF & outlier detection
│   ├── achroma-argyll/      # Argyll 3.5+ sidecar/PATH discovery, installer, CLI builders (incl. collink), portable-pty (with iOS stub), Wayland -dweb bridge
│   ├── achroma-session/     # config.toml persistence, session job folders, .colproj ZIP, untagged 16-bit TIFF, EDID history, HTML/CSV reports
│   ├── achroma-charts/      # Adaptive Light/Dark DrawLists (CIE, Dual-ICC, TRC, Rainbow SPD, Uniformity 9/25-pt, Strip Grid, ΔE Heatmap, Drift Trend, QR)
│   ├── achroma-hal/         # Pure-Rust Wayland wp_color_manager_v1 + 10-bit SHM patch, KWin/Mutter/Hyprland/dispwin deploy, EDID & USB, iOS/Android HAL
│   ├── achroma-net/         # Pure-Rust LAN wireless patch HTTP server & mobile patch receiver client
│   ├── achroma-core/        # Unidirectional state machine, 4-mode theme & Mozilla Fluent (.ftl) zh-CN / en-US copy
│   └── achroma-ffi/         # Shared AchromaController + C-ABI (libachroma_ffi.a / achroma_ffi.dll) + Android JNI (libachroma_ffi.so)
├── apps/
│   ├── linux-adwaita/       # Native Linux app (GTK 4 + Libadwaita 1.5 + Flatpak manifest)
│   ├── macos-swiftui/       # Native macOS app (SwiftUI + AppKit + Universal arm64/x86_64)
│   ├── windows-winui3/      # Native Windows 10/11 app (C# WinUI 3 + Mica + x64/ARM64)
│   ├── android-compose/     # Native Android app (Kotlin Compose Material 3 + JNI + UsbManager OTG)
│   ├── ios-swiftui/         # Native iOS 17+ app (SwiftUI Universal iPhone/iPad + XcodeGen)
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

# 4. iOS 17+ (arm64 unsigned .app / .ipa on macOS with Xcode + XcodeGen)
cargo build -p achroma-ffi --target aarch64-apple-ios --release
xcodegen generate --spec apps/ios-swiftui/project.yml --project apps/ios-swiftui
xcodebuild -project apps/ios-swiftui/AchromaIOS.xcodeproj -scheme AchromaIOS \
  -configuration Release -sdk iphoneos -arch arm64 CODE_SIGNING_ALLOWED=NO build

# 5. Windows (x64 or ARM64)
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 6. Android (arm64-v8a APK)
# Cross-compile libachroma_ffi.so into apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## License & ArgyllCMS Isolation

- **Achroma** (this repository) is licensed under [Apache-2.0](LICENSE).
- Standard desktop bundles aggregate unmodified official standalone **ArgyllCMS 3.5.0** executables invoked strictly via external PTY processes (no static linking). ArgyllCMS is licensed under **AGPL-3.0**; every Standard release ships official `License.txt` and source archive attribution (`ARGYLL_NOTICE.txt`).
- On Android, cross-compiled ArgyllCMS binaries with the `usbio.c` `UsbManager` FD patch live in a separate **AGPL-3.0** repository (see [docs/android-argyll-patch.md](docs/android-argyll-patch.md)).

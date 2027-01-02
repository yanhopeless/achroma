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

Open-source cross-platform GUI for **ArgyllCMS 3.5+**. Built on a shared pure-Rust color science and hardware core with native interfaces for Linux, macOS, Windows, Android, and iOS across 7 target architectures.

---

## Editions & Platforms

Desktop releases ship in two variants:
- **Standard (`*-bundled`)** includes standalone **ArgyllCMS 3.5.0** binaries. Linux ARM64 uses Ubuntu's native ArgyllCMS package.
- **Lite (`*-lite`)**: Interface and core only; uses ArgyllCMS from `PATH`, a custom folder in Preferences, or the built-in downloader.

On Linux x86_64, if ArgyllCMS reports a missing `libXss.so.1`, install the system library and rescan. On Ubuntu or Debian, run `sudo apt install libxss1`.

| Platform & Arch | Native Interface | Highlights |
| :--- | :--- | :--- |
| **Linux x86_64 & ARM64** | Rust **GTK 4 + Libadwaita 1.5** | Native Wayland `wp_color_manager_v1`, 10-bit SHM patch window & `-dweb` bridge, KWin / GNOME / Hyprland / X11 ICC deploy |
| **macOS 14+ Universal** (`arm64 + x86_64`) | **SwiftUI + AppKit** | Auto display calibration & uniformity test, ColorSync install, `.cube` 3D LUT export, Metal vector charts |
| **Windows 10/11 x86_64 & ARM64** | **C# WinUI 3 + Mica** | Portable unpackaged `.zip`, full display / printer / scanner / spot workflows, WCS / `dispwin` deploy, VCGT guard |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3** | Spot & spectral meter, uniformity grid, ICC compare & `.cube` export, 16-bit scanner stage, `UsbManager` OTG, fullscreen wireless receiver |
| **iOS 17+ `arm64`** | **SwiftUI (iPhone & iPad)** | Unsigned `.ipa` (AltStore / SideStore / Sideloadly / TrollStore), OLED fullscreen patch receiver, LAN patch server, spot & ICC inspector |

## Overview

- **Appearance & Charts**: Follow System, Light, Dark, and strict zero-chroma ISO 12646 Neutral Gray modes. Reference neutral surrounds stay scoped to the 16-bit scanner stage and spot swatch comparator without changing the window theme. Includes adaptive CIE 1931 xy / 1976 u'v', 1D TRC / VCGT, 72-band visible-spectrum SPD, and ΔE2000 charts.
- **Display Calibration**: Five-stage calibration (`dispcal` → `dispread` → `colprof` → `profcheck` → apply), custom white point (`3000–10000 K` or CIE `x, y`), luminance (`40–1000 cd/m²`), Gamma / L* / BT.1886 / PQ / HLG, measurement mode (`-y`), patch count (`32–512`), profile algorithm (`-as`/`-ag`/`-ax`/`-al`), OLED 10% ABL guard, CCSS / live `ccxxmake` CCMX / `oeminst` correction, optional independent validation chart, calibration bypass, background VCGT guard, 9-pt / 25-pt ISO 12646 chromaticity+luminance uniformity testing, and offline HTML / CSV / JSON reports.
- **ICC & 3D LUT**: Inspects ICC v2/v4 profiles (including `chad` inversion, `lumi`, LUT-profile sampling, `vcgt`, `MHC2`, and tag table), overlays two profiles on CIE plots, and exports `17³ / 33³ / 65³` `.cube` 3D LUTs (Rec.709 BT.1886, sRGB, Display P3, Adobe RGB, Rec.2020, Rec.2020 PQ) with VCGT baking for DaVinci Resolve, OBS, mpv, and madVR.
- **Printer (`.colproj`)**: RGB / CMYK / Grayscale chart layouts with CMYK total ink limit & illuminant control, FWA compensation, real `printtarg` untagged 16-bit chart TIFF export, click-any-row strip re-scanning, and resumable `.colproj` archives.
- **Scanner & Camera**: 16-bit linear TIFF pre-flight audit with highlight clipping alerts, corner-drag / pan toggle, projective homography alignment + perspective-rectified 16-bit TIFF export for `scanin`, 2.5× loupe, variance/dust outlier flagging, and `scanin` → `colprof`.
- **Spot & Spectral**: Parses multi-line `spotread -s` / `-T` XYZ / Lab / xy / u'v' / CCT / Duv / Lux / SPD, displays split measured/reference swatches, computes authentic CIE 13.3-1995 CRI `Ra / R9`, and suggests display luminance from ambient Lux.

## Structure

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000, gamut, CCMX, CGATS, ICC v4, 3D LUT (.cube), uniformity, 16-bit TIFF
│   ├── achroma-argyll/      # Argyll 3.5+ discovery & installer, CLI builders, PTY runner, Wayland -dweb bridge
│   ├── achroma-session/     # config.toml, job folders, .colproj, untagged TIFF, EDID history, HTML/CSV reports
│   ├── achroma-charts/      # Vector DrawLists (CIE, TRC, 72-band SPD, uniformity, strips, ΔE heatmap, QR)
│   ├── achroma-hal/         # Wayland wp_color_manager_v1 + 10-bit SHM, ICC deploy, EDID / USB, mobile HAL
│   ├── achroma-net/         # LAN wireless patch HTTP server & receiver client
│   ├── achroma-core/        # State machine, 4 theme modes, Fluent (.ftl) zh-CN / en-US copy
│   └── achroma-ffi/         # Shared controller + C-ABI + Android JNI
├── apps/
│   ├── linux-adwaita/       # Linux (GTK 4 + Libadwaita 1.5 + PangoCairo)
│   ├── macos-swiftui/       # macOS Universal (SwiftUI + AppKit)
│   ├── windows-winui3/      # Windows x64 / ARM64 (C# WinUI 3)
│   ├── android-compose/     # Android arm64-v8a (Compose Material 3)
│   ├── ios-swiftui/         # iOS 17+ arm64 (SwiftUI + XcodeGen)
│   └── ui-preview/          # Headless core & rendering benchmark
├── locales/                 # zh-CN & en-US Fluent bundles
├── assets/                  # Icons, .desktop, Info.plist, udev rules
└── docs/                    # Architecture spec & Android Argyll patch guide
```

## Build from Source

```sh
# 1. Core tests & benchmark
cargo test --workspace
cargo run --release -p achroma-ui-preview

# 2. Linux (x86_64 / ARM64)
sudo apt-get install -y libgtk-4-dev libadwaita-1-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
cargo build --manifest-path apps/linux-adwaita/Cargo.toml --release

# 3. macOS (Universal arm64 + x86_64)
cargo build -p achroma-ffi --target aarch64-apple-darwin --release
cargo build -p achroma-ffi --target x86_64-apple-darwin --release
swift build --package-path apps/macos-swiftui -c release --arch arm64 \
  -Xlinker -L"$PWD/target/aarch64-apple-darwin/release" -Xlinker -lachroma_ffi

# 4. iOS 17+ (arm64; requires macOS + Xcode + XcodeGen)
cargo build -p achroma-ffi --target aarch64-apple-ios --release
xcodegen generate --spec apps/ios-swiftui/project.yml --project apps/ios-swiftui
xcodebuild -project apps/ios-swiftui/AchromaIOS.xcodeproj -scheme AchromaIOS \
  -configuration Release -sdk iphoneos -arch arm64 CODE_SIGNING_ALLOWED=NO build

# 5. Windows (x64 / ARM64)
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 6. Android (arm64-v8a; requires Android NDK r27+ & JDK 17)
NDK_DIR="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME/ndk/"* | sort -V | tail -n 1)}"
TOOLCHAIN="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/aarch64-linux-android26-clang"
export CC_aarch64_linux_android="$TOOLCHAIN/aarch64-linux-android26-clang"
export AR_aarch64_linux_android="$TOOLCHAIN/llvm-ar"
cargo build -p achroma-ffi --target aarch64-linux-android --release
mkdir -p apps/android-compose/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libachroma_ffi.so apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## Security & Releases

- All built-in and CI ArgyllCMS 3.5.0 archive downloads verify pinned SHA-256 digests and guard against path traversal and zip bombs.
- Wireless LAN patch servers require a per-session pairing token embedded in the QR URL for non-loopback clients.
- See [SECURITY.md](SECURITY.md) and [CHANGELOG.md](CHANGELOG.md) for details.

## License

- **Achroma** is licensed under [Apache-2.0](LICENSE).
- Standard desktop bundles ship unmodified standalone **ArgyllCMS 3.5.0** executables invoked strictly as external PTY processes. ArgyllCMS is licensed under **AGPL-3.0**; official `License.txt` and `ARGYLL_NOTICE.txt` are included in every Standard archive.
- Android cross-compiled ArgyllCMS binaries (with the `usbio.c` FD patch) live in a separate AGPL-3.0 repository; see [docs/android-argyll-patch.md](docs/android-argyll-patch.md).

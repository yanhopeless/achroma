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

Cross-platform GUI for **ArgyllCMS 3.0+** with a pure-Rust color science, hardware, and native Wayland (`wp_color_manager_v1`) engine. Covers display, printer, scanner, and spot/spectral calibration across Windows, macOS, Linux (Wayland & X11), and Android.

---

## Scope & Platform Matrix

| Module | Windows 10/11 | macOS 13+ | Linux (Wayland) | Linux (X11) | Android 10+ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Display calibration & verification (`dispcal`, `dispread`, `colprof`, `profcheck`) | Full | Full (verification-only when XDR Reference Mode locks pipeline) | Native `wp_color_manager_v1` probe, 10-bit `XRGB2101010` / 8-bit identity-passthrough Wayland patch surface (`wp_color_management_surface_v1`), Argyll `-dweb` bridge | Full (`dispcal` + `dispwin`) | Verification, LUT/ICC export, external TV/monitor meter, wireless patch client |
| Profile installation & VCGT persistence | WCS + optional Tray VCGT guard | ColorSync native VCGT | Native compositor deployment: KWin (`kscreen-doctor`), GNOME Mutter (`colormgr`), Hyprland (`hyprctl`) | `colord` + `dispwin` | SAF `.icc` / `.cube` export |
| Printer profiling (`targen`, `printtarg`, `chartread`, `colprof`) | Full | Full | Full | Full | Full (USB OTG spectrophotometer + `.colproj` transfer) |
| Scanner & camera profiling (`scanin`, `colprof`) | Full | Full | Full | Full | Full (16-bit TIFF decode + draggable 4-corner fiducials + 2.5× loupe) |
| Spot & spectral meter (`spotread`) | Full | Full | Full | Full | Full (USB OTG host) |

## Design Conventions

- **System-native while browsing, achromatic while measuring**: Browsing follows OS theme and native backdrop materials; entering display tuning HUD, active measurement, scanner alignment, or spot metering switches automatically to strict zero-chroma neutral gray (`#1C1C1C` / `#262626` / `#383838`), with a manual lock toggle.
- **Tabular numerals**: All live sensor readouts (`cd/m²`, `K`, `XYZ`, `Lab`, `ΔE2000`, strip index) use fixed-width digits (`tabular-nums`) to prevent horizontal jitter at 5–20 Hz refresh rates.
- **Native Wayland color management**: Connects directly over the pure-Rust Wayland socket (no XWayland fallback) to probe `wp_color_manager_v1` output colorimetry, launch a 10-bit `XRGB2101010` identity-passthrough test patch surface, and deploy ICC profiles via compositor-native tools.
- **CLI transparency & PTY escape hatch**: Every workflow displays the exact ArgyllCMS command line and exposes a raw PTY terminal drawer (`Space`, `7`, `Esc`, etc.) when an instrument emits an unexpected prompt.

## Architecture

```text
achroma/
├── crates/
│   ├── achroma-color/     # CIEDE2000, Sutherland-Hodgman gamut coverage, 3x3 CCMX solver, CGATS, moxcms ICC + vcgt/MHC2, 16-bit TIFF decode & mip pyramid
│   ├── achroma-argyll/    # Argyll 3.0+ discovery, 3.5.x SHA-256 manifest, CLI builders (incl. Wayland -dweb), portable-pty runner, 4-instrument mock PTY
│   ├── achroma-session/   # .colproj ZIP archive, untagged 16-bit chart TIFF encoder, EDID history ledger, CSV & self-contained HTML reports
│   ├── achroma-charts/    # Framework-independent CIE (incl. dual-ICC overlay) / TRC / SPD / Strip / ΔE / Trend / IT8 DrawLists & QR SVG
│   ├── achroma-hal/       # Pure-Rust Wayland wp_color_manager_v1 + 10-bit SHM patch surface, compositor ICC deploy, EDID & sysfs USB probes
│   ├── achroma-net/       # Pure-Rust LAN wireless patch server (HTTP/JSON + LAN IPv4 discovery + OLED patch sizing)
│   ├── achroma-core/      # Unidirectional state machine & Mozilla Fluent (.ftl) bilingual copy
│   └── achroma-ui/        # Current v0.2.0 4-platform NSH UI layer (transitioning to true OS-native shells in v0.3.0+)
├── apps/
│   ├── ui-preview/        # Headless 16-bit viewport/chart/PTY/LAN benchmark & smoke runner
│   └── android/           # Thin Android host (UsbManager FD + SAF + ForegroundService)
├── locales/               # zh-CN & en-US Fluent bundles
├── assets/
│   ├── icons/             # Master SVG, tray template, supersampled PNGs, Android adaptive XML
│   ├── packaging/         # Linux .desktop (StartupWMClass=dev.achroma.app) & macOS Info.plist
│   └── rules/             # Reference Linux udev rules (55-Argyll.rules)
└── docs/
    ├── design-spec.md           # Cross-platform UI/UX & architecture specification
    ├── roadmap-v0.2-v0.4.md     # True OS-native shell migration roadmap (Libadwaita / SwiftUI / WinUI 3 / Compose M3)
    └── android-argyll-patch.md  # Isolated AGPL-3.0 Android ArgyllCMS usbio.c FD guide
```

## Build & Test

### 1. Core unit tests (no system GUI headers required)

```sh
cargo test --workspace
```

### 2. Headless viewport, chart, PTY, and LAN patch smoke runner

```sh
cargo run --release -p achroma-ui-preview
```

### 3. Native desktop build

On Ubuntu/Debian, install GTK4 development headers first:

```sh
sudo apt-get install -y libgtk-4-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
```

Then run on Linux (native Wayland / X11), macOS, or Windows:

```sh
cargo run --bin achroma --features desktop-host
```

## License & ArgyllCMS Isolation

- **Achroma** (this repository) is licensed under [Apache-2.0](LICENSE).
- On desktop platforms, Achroma invokes external official **ArgyllCMS 3.0+** binaries via PTY without static linking. On first launch it checks `PATH` or installs official ArgyllCMS 3.5.x (SHA-256 verified) into the application data directory without modifying legacy distro packages.
- On Android, cross-compiled ArgyllCMS binaries with the `usbio.c` `UsbManager` file-descriptor patch live in a separate **AGPL-3.0** repository (`argyll-android-core`; see [docs/android-argyll-patch.md](docs/android-argyll-patch.md)).

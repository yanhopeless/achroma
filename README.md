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
    <img src="https://github.com/yanhopeless/achroma/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-blue.svg" alt="License: Apache-2.0" />
  </a>
</p>

Cross-platform GUI for **ArgyllCMS 3.0+**, written in pure Rust on [longbridge/nsh](https://github.com/longbridge/nsh) (`--template rust`, no QuickJS runtime). Covers display, printer, and scanner calibration across Windows, macOS, Linux, and Android.

---

## Scope & Platform Matrix

| Module | Windows 10/11 | macOS 13+ | Linux (X11) | Linux (Wayland) | Android 10+ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Display calibration & verification (`dispcal`, `dispread`, `colprof`, `profcheck`) | Full | Full (verification-only when XDR Reference Mode locks pipeline) | Full | Verification & compositor ICC registration (`wp_color_management_v1` / `colord`); direct VCGT requires X11 | Verification, LUT/ICC export, external TV/monitor meter, wireless patch client |
| Profile installation & VCGT persistence | WCS + optional single-binary Tray VCGT guard | ColorSync native VCGT | `colord` + `dispwin` | `colord` / compositor | SAF `.icc` / `.cube` export |
| Printer profiling (`targen`, `printtarg`, `chartread`, `colprof`) | Full | Full | Full | Full | Full (USB OTG spectrophotometer + `.colproj` transfer) |
| Scanner & camera profiling (`scanin`, `colprof`) | Full | Full | Full | Full | Full (16-bit TIFF/DNG import + touch loupe) |
| Spot & spectral meter (`spotread`) | Full | Full | Full | Full | Full (USB OTG host) |

## Design Conventions

- **Achromatic measurement mode**: Neutral gray chrome (`#1C1C1C` / `#262626` / `#383838`, zero chroma) is enforced during display tuning, patch reading, and chart inspection to prevent ambient color cast.
- **Tabular numerals**: All live sensor readouts (`cd/m²`, `K`, `XYZ`, `Lab`, `ΔE2000`, strip index) use fixed-width digits (`tabular-nums`) to prevent horizontal jitter at 5–20 Hz refresh rates.
- **Platform-native shells, single view layer**: Window chrome, navigation structure, settings placement, and dialog button order follow each OS convention (Windows Fluent 2, macOS HIG, Linux Libadwaita, Android Material 3), while calibration forms, charts, and workflows share one responsive Rust codebase.
- **CLI transparency & PTY escape hatch**: Every workflow displays the exact ArgyllCMS command line and exposes a raw PTY terminal drawer (`Space`, `7`, `Esc`, etc.) when an instrument emits an unexpected prompt.

## Architecture

```text
achroma/
├── crates/
│   ├── achroma-color/     # CIEDE2000, Sutherland-Hodgman gamut coverage, 3x3 CCMX solver, CGATS, moxcms ICC + vcgt/MHC2, 16-bit TIFF audit
│   ├── achroma-argyll/    # Argyll 3.0+ discovery, 3.5.x SHA-256 manifest, CLI builders, portable-pty runner, 4-instrument mock PTY
│   ├── achroma-session/   # .colproj transparent ZIP/directory archive & untagged 16-bit chart TIFF encoder
│   ├── achroma-charts/    # Framework-independent CIE / TRC / SPD / Strip / ΔE / IT8 DrawLists & 16-bit viewport/loupe
│   ├── achroma-hal/       # EDID display probe, sysfs USB permissions, WCS/ColorSync/Wayland/colord, ICC directory scanner
│   ├── achroma-net/       # Pure-Rust LAN wireless patch server (HTTP/JSON + OLED patch sizing)
│   ├── achroma-core/      # Unidirectional state machine & Mozilla Fluent (.ftl) bilingual copy
│   └── achroma-ui/        # 4 platform shells, native ApplicationMenu, Tray VCGT guard & shared responsive views
├── apps/
│   ├── ui-preview/        # Headless viewport/chart/PTY/LAN benchmark & smoke runner
│   └── android/           # Thin Android host (NshView + UsbManager FD + SAF + ForegroundService)
├── locales/               # zh-CN & en-US Fluent bundles
├── assets/rules/          # Reference Linux udev rules (55-Argyll.rules)
└── docs/
    ├── design-spec.md           # Full cross-platform UI/UX & architecture specification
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

### 3. Headless NSH UI interaction tests

Requires the [nsh](https://nsh.dev) CLI (`0.10.1`):

```sh
nsh test
```

### 4. Native desktop build

On Ubuntu/Debian, install GTK4 development headers first:

```sh
sudo apt-get install -y libgtk-4-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
```

Then run on Linux, macOS, or Windows:

```sh
cargo run --bin achroma --features desktop-host
# or via NSH CLI:
nsh run
```

## License & ArgyllCMS Isolation

- **Achroma** (this repository) is licensed under [Apache-2.0](LICENSE).
- On desktop platforms, Achroma invokes external official **ArgyllCMS 3.0+** binaries via PTY without static linking. On first launch it checks `PATH` or installs official ArgyllCMS 3.5.x (SHA-256 verified) into the application data directory without modifying legacy distro packages.
- On Android, cross-compiled ArgyllCMS binaries with the `usbio.c` `UsbManager` file-descriptor patch live in a separate **AGPL-3.0** repository (`argyll-android-core`; see [docs/android-argyll-patch.md](docs/android-argyll-patch.md)).

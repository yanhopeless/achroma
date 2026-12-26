# Achroma

Open-source cross-platform GUI for **ArgyllCMS 3.0+**, built in pure Rust on [longbridge/nsh](https://github.com/longbridge/nsh) (`--template rust`, no QuickJS VM).

Scope:
- **Display**: SDR/wide-gamut/OLED/MiniLED/projector calibration & verification (`dispcal`, `dispread`, `colprof`, `profcheck`, `dispwin`), hardware white-point tuning HUD, ICC/VCGT inspection.
- **Printer**: Resumable `.colproj` target generation, unmanaged print bridge, and strip/patch scanning (`targen`, `printtarg`, `chartread`, `colprof`).
- **Scanner & Camera**: 16-bit linear TIFF pre-flight checks, 4-corner IT8/ColorChecker alignment, and ΔE2000 verification (`scanin`, `colprof`, `profcheck`).
- **Spot & Spectral Meter**: Live XYZ / xyY / Lab / CCT / SPD readings (`spotread`) on desktop and Android USB OTG.

## License & ArgyllCMS Boundary

- This repository (`Achroma` core and UI) is licensed under **Apache-2.0**.
- Desktop builds invoke external official **ArgyllCMS 3.0+** binaries (not statically linked). On first launch, Achroma detects `PATH` or guides downloading official ArgyllCMS 3.5.x with SHA-256 verification into the app data directory without modifying legacy system packages.
- Android's patched ArgyllCMS `usbio.c` (`UsbManager` FD bridge) is maintained in a separate **AGPL-3.0** repository (`argyll-android-core`).

## Workspace Layout

```text
achroma/
├── crates/
│   ├── achroma-color/     # Pure-Rust CIEDE2000, CGATS, moxcms ICC + vcgt/MHC2, 16-bit TIFF audit
│   ├── achroma-argyll/    # Argyll 3.0+ discovery, typed CLI builder, portable-pty, 4-instrument mock PTY
│   ├── achroma-session/   # .colproj transparent ZIP / directory archive persistence
│   ├── achroma-charts/    # Framework-independent CIE / TRC / SPD DrawList & 16-bit viewport cropper
│   ├── achroma-hal/       # Windows WCS, macOS ColorSync, Linux X11/Wayland/colord, Android HAL probes
│   ├── achroma-core/      # Unidirectional state machine & Mozilla Fluent (.ftl) zh-CN / en-US copy
│   └── achroma-ui/        # 4 platform-native NSH shells & tokens + 1 shared responsive view layer
├── apps/
│   ├── ui-preview/        # M0 viewport/chart/PTY benchmark & smoke runner
│   └── android/           # Thin Android NshView host notes (UsbManager / SAF / Foreground Service)
├── locales/               # zh-CN & en-US Fluent bundles
├── assets/rules/          # Reference Linux udev rules (55-Argyll.rules)
└── docs/design-spec.md    # Full cross-platform UI/UX & architecture specification
```

## Build & Test

Run all pure-Rust unit tests (no system GTK4 headers required):

```sh
cargo test --workspace
```

Run the M0 16-bit viewport & 4-instrument Mock PTY benchmark:

```sh
cargo run -p achroma-ui-preview
```

Run headless NSH UI tests (`App.test.tsx` + `cargo test`):

```sh
nsh test
```

Run the native desktop app (on Linux install `libgtk-4-dev` first):

```sh
cargo run --bin achroma --features desktop-host
# or via NSH CLI:
nsh run
```

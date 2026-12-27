<p align="center">
  <img src="assets/icons/achroma-128.png" width="84" height="84" alt="Achroma Logo" />
</p>

<h1 align="center">Achroma</h1>

<p align="center">
  <a href="README.md">English</a> | <strong>简体中文</strong>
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

开源 **ArgyllCMS 3.0+** 跨平台色彩校准套件：底层采用单一**纯 Rust 色彩科学、仪器驱动与原生 Wayland (`wp_color_manager_v1`) 核心**，上层面向 **Linux（GTK 4 + Libadwaita）、macOS（SwiftUI + AppKit）、Windows（C# WinUI 3 + Mica）与 Android（Kotlin Compose Material 3）** 提供 4 套 **100% 操作系统真原生界面外壳**，覆盖显示器、打印机、扫描仪校准与实时点测/光谱测量。

---

## 四端真原生外壳与能力矩阵

| 平台 | 系统真原生 UI 框架 | 显示器校准与配置部署 | 打印机 / 扫描仪 / 点测 |
| :--- | :--- | :--- | :--- |
| **Linux (Wayland & X11)** | 纯 Rust **GTK 4 + Libadwaita 1.5**（`AdwNavigationSplitView`、`AdwHeaderBar`、`AdwPreferencesDialog`） | 原生 `wp_color_manager_v1` 协议探测、10-bit `XRGB2101010` / 8-bit 直通测试色块表面（`wp_color_management_surface_v1`）、Argyll `-dweb` 桥接、KWin（`kscreen-doctor`）/ GNOME（`colormgr`）/ Hyprland（`hyprctl`）/ X11（`dispwin`） | 完整支持（`targen`、`printtarg`、`chartread`、`scanin`、`spotread`、16-bit 扫描仪视口 + 2.5× 放大镜） |
| **macOS 14+** | **SwiftUI + AppKit**（`NavigationSplitView`、`.inspector`、`Settings`、`MenuBarExtra`） | 完整 `dispcal` / `dispread` / `colprof` / ColorSync 原生加载（XDR 参考模式锁管线时自动切换为验证） | 完整支持 + 原生 `NSOpenPanel`/`NSSavePanel` + Metal SwiftUI `Canvas` |
| **Windows 10/11** | **C# WinUI 3 / Windows App SDK**（`NavigationView`、`MicaBackdrop`、`BreadcrumbBar`、`InfoBar`） | 完整 `dispcal` / `dispread` / `colprof` / WCS + 托盘 VCGT 守护（免安装便携 `.zip`，零 MSIX 证书报错） | 完整支持 + 原生文件选择器 + `WriteableBitmap` 16-bit 扫描视口 |
| **Android 8–15** | **Kotlin + Jetpack Compose Material 3**（Android 12+ Monet 动态取色、手机底栏 / 平板侧轨自适应） | 本机验证、双 ICC 色域分析、外接电视/监视器便携仪表、局域网无线色块端 | 完整支持 + `UsbManager` OTG FD 桥接 + SAF 文档导入 + 触控 2.5× 放大镜 |

## 界面与工程约定

- **浏览态 100% 系统原生，测量态严格中性暗灰**：常规浏览完整继承各操作系统原生控件、动效与材质（Win11 Mica、macOS 侧栏毛玻璃、Libadwaita、Android Monet 动态色）；进入硬件预调、主动测量、扫描仪色卡对位或点测模式时自动切换严格无色偏中性灰（`#1C1C1C` / `#262626`），并支持随时手动锁定。
- **零重复色彩计算**：CIE 1931 xy / 1976 u'v'、双 ICC 色域叠加、1D VCGT/TRC、ΔE2000 热力图、校准漂移趋势、打印机条带工作台、IT8/ColorChecker `.cht` 叠加与光谱曲线统一由 `achroma-charts` 输出框架无关的 `DrawList` 矢量指令，各平台外壳仅做薄原生 Canvas 绘制。
- **原生 Wayland 色彩管线**：纯 Rust 直连 Wayland 套接字（零 XWayland 依赖），读取合成器各输出 `wp_color_management_output_v1` 色域与亮度，通过 `wp_color_management_surface_v1` 直通色块窗口输出 10-bit 校准信号，并原生部署 ICC。
- **命令行透明与 PTY 兜底**：所有校准页实时展示对应 ArgyllCMS 命令行，内置原始 PTY 终端抽屉（直接发送 `Space`、`7`、`Esc` 等按键）以及带 SHA-256 校验的 ArgyllCMS 3.5.x 官方压缩包在线下载/离线导入。

## 工程结构

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000、多边形色域覆盖、3x3 CCMX 求解、CGATS、moxcms ICC + vcgt/MHC2、16-bit TIFF Mip 金字塔
│   ├── achroma-argyll/      # Argyll 3.0+ 探测、3.5.x SHA-256 下载/离线安装器、全命令构建器（含 Wayland -dweb）、portable-pty 驱动
│   ├── achroma-session/     # .colproj ZIP 归档、无 ICC 16-bit 色表 TIFF、EDID 校准历史账本、CSV 与离线 HTML 验证报告
│   ├── achroma-charts/      # 框架无关 CIE / 双 ICC / TRC / SPD / 条带 / ΔE / 趋势 / IT8 DrawList 与 QR SVG
│   ├── achroma-hal/         # 纯 Rust Wayland wp_color_manager_v1 + 10-bit SHM 色块表面、KWin/Mutter/Hyprland ICC 部署、EDID 与 USB 探针
│   ├── achroma-net/         # 纯 Rust 局域网无线色块 HTTP/JSON 服务（LAN IPv4 自动发现 + OLED 窗口比例）
│   ├── achroma-core/        # 单向状态机与 Mozilla Fluent (.ftl) 中英双语引擎
│   └── achroma-ffi/         # 统一 AchromaController + C-ABI（libachroma_ffi.a / achroma_ffi.dll）+ Android JNI（libachroma_ffi.so）
├── apps/
│   ├── linux-adwaita/       # Linux 真原生应用（纯 Rust gtk4-rs + libadwaita-rs + Flatpak 清单）
│   ├── macos-swiftui/       # macOS 真原生应用（SwiftUI + AppKit + 静态链接 libachroma_ffi.a）
│   ├── windows-winui3/      # Windows 11 真原生应用（C# WinUI 3 + Mica + achroma_ffi.dll）
│   ├── android-compose/     # Android 真原生应用（Kotlin Compose Material 3 + JNI libachroma_ffi.so + UsbManager OTG）
│   └── ui-preview/          # 无头 16-bit 视口/图表/PTY/无线色块性能压测入口
├── locales/                 # zh-CN 与 en-US Fluent 文案包
├── assets/                  # 主 Logo SVG/PNG/Android 自适应图标、Linux .desktop、macOS Info.plist、udev 55-Argyll.rules
└── docs/                    # 设计规格书、架构路线图与 Android AGPL-3.0 隔离构建指南
```

## 构建与测试

### 1. 运行纯 Rust 核心与 FFI 单元测试（全平台通用）

```sh
cargo test --workspace
cargo run --release -p achroma-ui-preview
```

### 2. 构建并运行 Linux 真原生端（GTK 4 + Libadwaita + Wayland）

```sh
sudo apt-get install -y libgtk-4-dev libadwaita-1-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
cargo run --manifest-path apps/linux-adwaita/Cargo.toml --release
```

### 3. 构建 macOS 真原生端（SwiftUI + AppKit）

```sh
cargo build -p achroma-ffi --release
swift build --package-path apps/macos-swiftui -c release \
  -Xlinker -L"$PWD/target/release" -Xlinker -lachroma_ffi
```

### 4. 构建 Windows 真原生端（C# WinUI 3 便携包）

```powershell
cargo build -p achroma-ffi --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3
Copy-Item target\release\achroma_ffi.dll dist\winui3\achroma_ffi.dll -Force
```

### 5. 构建 Android 真原生端（Kotlin Compose Material 3 APK）

```sh
# 将交叉编译的 arm64-v8a libachroma_ffi.so 放入 apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## 开源协议与 ArgyllCMS 隔离说明

- 本仓库（**Achroma** 核心、FFI 与四端原生外壳）采用 [Apache-2.0](LICENSE) 协议。
- 桌面端通过 PTY 进程通信调用外部官方 **ArgyllCMS 3.0+** 二进制，不静态链接其源码（支持自动探测 `PATH` 或经 SHA-256 校验安装官方 3.5.x 至应用独立数据目录）。
- Android 端包含 `usbio.c` 文件描述符补丁的交叉编译二进制独立维护于 **AGPL-3.0** 仓库（`argyll-android-core`，详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)）。

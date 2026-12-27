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

开源 **ArgyllCMS 3.5+** 跨平台闭环色彩校准工具。底层采用单一**纯 Rust 色彩科学、仪器驱动与原生 Wayland (`wp_color_manager_v1`) 核心**，上层面向 **7 种平台架构** 提供五套真原生操作系统界面外壳：Linux x86_64 与 ARM64（GTK 4 + Libadwaita）、macOS Universal arm64 + x86_64（SwiftUI + AppKit）、Windows x86_64 与 ARM64（C# WinUI 3 + Mica）、Android arm64-v8a（Kotlin Jetpack Compose Material 3）以及 **iOS 17+ arm64**（SwiftUI iPhone/iPad 通用原生端）。

---

## 发布版本与支持架构

桌面端同时提供两个版本：
- **标准版（`*-bundled`，推荐）**：随应用附带独立官方 **ArgyllCMS 3.5.0** 可执行文件包（`argyll/bin`、`ref/`、`License.txt`），解压即用。
- **精简版（`*-lite`）**：仅含原生界面与核心，自动探测系统 `PATH`、偏好设置中的自定义路径，或通过应用内后台下载器获取官方 3.5.0。

| 平台与架构 | 系统真原生外壳 | 闭环校准与配置部署 |
| :--- | :--- | :--- |
| **Linux x86_64 / ARM64** | 纯 Rust **GTK 4 + Libadwaita 1.5**（`AdwNavigationSplitView`、`AdwComboRow`、`AdwSpinRow`、`AdwPreferencesDialog`） | 原生 `wp_color_manager_v1`、双缓冲 10-bit `XRGB2101010` 直通色块窗口 + Argyll `-dweb` 自动桥接、KWin（`kscreen-doctor`）/ GNOME（`colormgr`）/ Hyprland（`hyprctl`）/ X11（`dispwin`） |
| **macOS 14+ Universal**（`arm64 + x86_64`） | **SwiftUI + AppKit**（`NavigationSplitView`、`.inspector`、`Settings`、`MenuBarExtra`） | 一键自动校准向导（`dispcal` → `dispread` → `colprof` → `profcheck`）、ColorSync 安装、屏幕均匀性 9/25 点检测、`.cube` 3D LUT 导出、Metal `Canvas` |
| **Windows 10/11 x86_64 / ARM64** | **C# WinUI 3 / Windows App SDK**（`NavigationView`、`MicaBackdrop`、`BreadcrumbBar`、`InfoBar`） | 免安装便携 `.zip`，完整显示器/打印机/扫描仪/点测闭环，WCS / `dispwin` 部署与托盘 VCGT 守护 |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3**（Monet 动态取色、手机底栏 / 平板侧轨自适应） | 点测与光谱仪 + CRI、屏幕均匀性 9/25 点、双 ICC 与 `.cube` 3D LUT 导出、16-bit 扫描仪拖拽/平移与 2.5× 放大镜、SAF `.colproj`/HTML/CSV 读写、`UsbManager` OTG FD 桥接与**全屏无线色块接收模式** |
| **iOS 17+ `arm64`** | **SwiftUI 通用原生端**（iPhone 底栏 / iPad 分栏自适应） | 未签名 `.ipa`（支持 AltStore / SideStore / Sideloadly / TrollStore 侧载），OLED 安全**全屏无线色块接收器**、局域网色块服务端 + 二维码、点测/CRI/光谱、均匀性 9/25 点、双 ICC 与 `.cube` 3D LUT 原生文件导出 |

## 核心功能

- **四态显式外观模式与明暗自适应图表**：支持**跟随系统**（默认）、**浅色**、**深色**与**中性暗灰（`#1C1C1C`）**四种显式模式；切换至扫描仪或点测选项卡不再强制把整个窗口切暗，零色偏暗灰仅局部包裹 16-bit 靶标舞台、色块对比框、硬件调节 HUD 与测量色块窗。全部图表支持浅/深色自适应配色、坐标轴刻度、图例、半透明马蹄形光谱轨迹与 48 段可见光谱彩虹 SPD 曲线（`380–730 nm`）。
- **显示器一键闭环向导、精确数值目标与均匀性测试**：支持五步**一键自动校准向导**（`dispcal` → `targen/dispread` → `colprof` → `profcheck` → 可选自动部署）及笔记本“跳过硬件 OSD 预调”选项；支持任意色温（`3000–10000 K`）、自定义 CIE `x, y`（`-w x,y`）、任意亮度（`40–1000 cd/m²`）、自定义 Gamma（`1.0–3.6`）、OLED 10% ABL 防漂移、CCSS 与 3×3 CCMX 矩阵求解；新增交互式 **9 点（3×3）/ 25 点（5×5）屏幕亮度与色度均匀性测试**（ISO 12646 判定）。
- **配置文件对比与 3D LUT（`.cube`）生成器**：基于 `moxcms` 完整解析 ICC v2/v4（含 v4 参数化曲线、`vcgt`、`MHC2`），支持双 ICC 色域叠加对比；支持导出 `17³ / 33³ / 65³` `.cube` 3D LUT（`Rec.709` / `sRGB` / `Display P3` / `Rec.2020`，优先调用 Argyll `collink` 并内置纯 Rust `moxcms` 离线回退），可直接导入 DaVinci Resolve、OBS 与 mpv。
- **打印机闭环（`.colproj`）**：支持可编辑工程名、RGB/CMYK/灰度、纸张尺寸、仪器类型、墨量限制、`-f` 荧光增白剂（FWA）补偿、`D50`/`D65`、导出无 ICC 16-bit 色表 TIFF、实跑完整 Argyll 管线、条带网格**点击任意行重扫**及可断点续扫的 `.colproj` 归档。
- **扫描仪与相机闭环**：16-bit 线性 TIFF 审计与 Mip 金字塔渲染、新增**「拖拽四角 / 平移画布」模式切换**、2.5× 放大镜、四角实时灰尘/方差离群色块检测、`.txt`/`.cie` 参考文件加载及 `scanin` → `colprof`。
- **点测与光谱仪升级**：实解析 `spotread -s` 多行 XYZ/Lab/xy/u'v'/CCT/Lux/SPD 光谱，中性灰对比框内并排渲染**实测 | 参考色块**，估算显色指数 CRI `Ra / R9`，支持连续轮询测量，并根据环境照度（ISO 12646）给出推荐显示器亮度且支持一键应用。

## 工程结构

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000、色域覆盖、3x3 CCMX、CGATS、moxcms ICC v4 + 3D LUT (.cube)、屏幕均匀性、16-bit TIFF 与离群检测
│   ├── achroma-argyll/      # Argyll 3.5+ 探测、安装器、全命令构建器（含 collink）、portable-pty（含 iOS 沙箱适配）、Wayland -dweb 桥接
│   ├── achroma-session/     # config.toml 持久化、会话作业目录、.colproj ZIP、无 ICC 16-bit TIFF、EDID 历史与 HTML/CSV 报告
│   ├── achroma-charts/      # 明暗自适应 DrawList（CIE、双 ICC、TRC、彩虹 SPD、均匀性 9/25 点、条带网格、ΔE 热力图、漂移趋势、二维码）
│   ├── achroma-hal/         # 纯 Rust Wayland wp_color_manager_v1 + 10-bit SHM 色块、KWin/Mutter/Hyprland/dispwin 部署、EDID/USB 与移动 HAL
│   ├── achroma-net/         # 纯 Rust 局域网无线色块 HTTP 服务端与移动端色块接收客户端
│   ├── achroma-core/        # 单向状态机、四态外观模式与 Mozilla Fluent (.ftl) 中英双语引擎
│   └── achroma-ffi/         # 统一 AchromaController + C-ABI（libachroma_ffi.a / achroma_ffi.dll）+ Android JNI（libachroma_ffi.so）
├── apps/
│   ├── linux-adwaita/       # Linux 原生端（GTK 4 + Libadwaita 1.5 + Flatpak 清单）
│   ├── macos-swiftui/       # macOS 原生端（SwiftUI + AppKit + Universal arm64/x86_64）
│   ├── windows-winui3/      # Windows 10/11 原生端（C# WinUI 3 + Mica + x64/ARM64）
│   ├── android-compose/     # Android 原生端（Kotlin Compose Material 3 + JNI + UsbManager OTG）
│   ├── ios-swiftui/         # iOS 17+ 原生端（SwiftUI iPhone/iPad 通用 + XcodeGen）
│   └── ui-preview/          # 无头 16-bit 视口/图表/PTY/无线色块性能压测入口
├── locales/                 # zh-CN 与 en-US Fluent 文案包
├── assets/                  # SVG/PNG/自适应图标、.desktop、Info.plist、udev 55-Argyll.rules
└── docs/                    # 设计规格书与 Android AGPL-3.0 隔离构建指南
```

## 从源码构建

```sh
# 1. 运行纯 Rust 核心测试与性能基准（全平台）
cargo test --workspace
cargo run --release -p achroma-ui-preview

# 2. Linux（x86_64 或 ARM64）
sudo apt-get install -y libgtk-4-dev libadwaita-1-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
cargo build --manifest-path apps/linux-adwaita/Cargo.toml --release

# 3. macOS（Universal arm64 + x86_64）
cargo build -p achroma-ffi --target aarch64-apple-darwin --release
cargo build -p achroma-ffi --target x86_64-apple-darwin --release
swift build --package-path apps/macos-swiftui -c release --arch arm64 \
  -Xlinker -L"$PWD/target/aarch64-apple-darwin/release" -Xlinker -lachroma_ffi

# 4. iOS 17+（arm64 未签名 .app / .ipa，需 macOS + Xcode + XcodeGen）
cargo build -p achroma-ffi --target aarch64-apple-ios --release
xcodegen generate --spec apps/ios-swiftui/project.yml --project apps/ios-swiftui
xcodebuild -project apps/ios-swiftui/AchromaIOS.xcodeproj -scheme AchromaIOS \
  -configuration Release -sdk iphoneos -arch arm64 CODE_SIGNING_ALLOWED=NO build

# 5. Windows（x64 或 ARM64）
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 6. Android（arm64-v8a APK）
# 将交叉编译的 libachroma_ffi.so 放入 apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## 开源协议与 ArgyllCMS 隔离说明

- 本仓库（**Achroma**）采用 [Apache-2.0](LICENSE) 协议。
- 桌面端标准版聚合未经修改的官方独立 **ArgyllCMS 3.5.0** 可执行文件，仅通过外部 PTY 进程调用（不静态链接其源码）。ArgyllCMS 采用 **AGPL-3.0** 协议，每个标准版压缩包内均随附官方 `License.txt` 与源码归属声明（`ARGYLL_NOTICE.txt`）。
- Android 端包含 `usbio.c` 文件描述符补丁的交叉编译二进制独立维护于 **AGPL-3.0** 仓库（详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)）。

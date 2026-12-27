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

开源 **ArgyllCMS 3.5+** 跨平台闭环色彩校准工具。底层采用单一**纯 Rust 色彩科学、仪器驱动与原生 Wayland (`wp_color_manager_v1`) 核心**，上层面向 **6 种平台架构** 提供四套真原生操作系统界面外壳：Linux x86_64 与 ARM64（GTK 4 + Libadwaita）、macOS Universal arm64 + x86_64（SwiftUI + AppKit）、Windows x86_64 与 ARM64（C# WinUI 3 + Mica）以及 Android arm64-v8a（Kotlin Jetpack Compose Material 3）。

---

## 发布版本与支持架构

桌面端同时提供两个版本：
- **标准版（`*-bundled`，推荐）**：随应用附带独立官方 **ArgyllCMS 3.5.0** 可执行文件包（`argyll/bin`、`ref/`、`License.txt`），解压即用。
- **精简版（`*-lite`）**：仅含原生界面与核心，自动探测系统 `PATH`、偏好设置中的自定义路径，或通过应用内后台下载器获取官方 3.5.0。

| 平台与架构 | 系统真原生外壳 | 闭环校准与配置部署 |
| :--- | :--- | :--- |
| **Linux x86_64 / ARM64** | 纯 Rust **GTK 4 + Libadwaita 1.5**（`AdwNavigationSplitView`、`AdwPreferencesDialog`、`GestureDrag`） | 原生 `wp_color_manager_v1`、双缓冲 10-bit `XRGB2101010` 直通色块窗口 + Argyll `-dweb` 自动桥接、KWin（`kscreen-doctor`）/ GNOME（`colormgr`）/ Hyprland（`hyprctl`）/ X11（`dispwin`） |
| **macOS 14+ Universal**（`arm64 + x86_64`） | **SwiftUI + AppKit**（`NavigationSplitView`、`.inspector`、`Settings`、`MenuBarExtra`） | 完整 `dispcal` → `dispread` → `colprof` → `profcheck` + ColorSync 安装 + 原生文件面板 + Metal `Canvas` |
| **Windows 10/11 x86_64 / ARM64** | **C# WinUI 3 / Windows App SDK**（`NavigationView`、`MicaBackdrop`、`BreadcrumbBar`、`InfoBar`） | 免安装便携 `.zip`，完整显示器/打印机/扫描仪/点测闭环，WCS / `dispwin` 部署与托盘 VCGT 守护 |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3**（Monet 动态取色、手机底栏 / 平板侧轨自适应） | 点测与光谱仪、双 ICC 对比、16-bit 扫描仪对位与 2.5× 放大镜、SAF `.colproj`/HTML/CSV 读写、`UsbManager` OTG FD 桥接与**全屏无线色块接收模式** |

## 闭环校准能力

- **显示器闭环**：多显示器选择，自定义白点（K）、亮度（cd/m²）、色调曲线（`2.2`、`sRGB`、`L*`、`BT.1886`、`Native`）、校准质量（`-ql`/`-qm`/`-qh`）、OLED 10% ABL 防漂移保护、CCSS 导入与 3×3 CCMX 矩阵向导（`solve_ccmx_3x3`）、独立硬件 OSD 调节 HUD；自动创建会话作业目录串联 `dispcal` → `targen`+`dispread` → `colprof` → `profcheck`，记录 EDID 校准历史并导出离线 HTML/CSV 报告。
- **打印机闭环（`.colproj`）**：可编辑工程名、RGB/CMYK/灰度、纸张尺寸（`A4`/`Letter`/`A3`）、仪器类型（`i1Pro`/`ColorMunki`/`SpyderPrint`）、CMYK 总墨量限制、`-f` 荧光增白剂（FWA）补偿、`D50`/`D65` 光源，支持导出无 ICC 16-bit 色表 TIFF、实跑 `targen` → `printtarg` → `chartread -r` → `colprof`，并将 `.ti1`/`.ti2`/`.ti3`/`.icc` 中间文件打包进可断点续扫的 `.colproj`。
- **扫描仪与相机闭环**：16-bit 线性 TIFF 审计与 Mip 金字塔渲染（缩放 > 1.5× 自动切全分辨率裁切）、四角连续拖拽配准 + 2.5× 放大镜、基于四角投影的实时灰尘/方差离群色块检测、`.txt`/`.cie` 参考文件选择以及实跑 `scanin` → `colprof`。
- **点测、光谱与双 ICC 对比**：实解析 `spotread -s` 多行 XYZ/Lab/CCT/Lux/SPD 光谱曲线，`moxcms` 完整解析 ICC v2/v4（含 v4 parametric curve 0–4 型、`vcgt`、`MHC2`），支持点击系统 ICC 列表与导入第二份 ICC 进行 CIE 1931 xy / 1976 u'v' 双色域叠加。
- **浏览态真原生、测量态严格中性灰与配置持久化**：浏览界面完全遵循各操作系统原生视觉；进入测量、预调、对位与点测时自动切换零色偏暗灰（`#1C1C1C` / `#262626`）。所有偏好设置自动持久化到 `config.toml`。

## 工程结构

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000、色域覆盖、3x3 CCMX 求解、CGATS、moxcms ICC v4 + vcgt/MHC2、16-bit TIFF 与四角离群检测
│   ├── achroma-argyll/      # Argyll 3.5+ Sidecar/PATH 探测、压缩包安装器、全命令构建器、portable-pty 驱动、Wayland -dweb HTTP 桥接
│   ├── achroma-session/     # config.toml 持久化、会话作业目录、.colproj ZIP、无 ICC 16-bit 色表 TIFF、EDID 历史与离线 HTML/CSV 报告
│   ├── achroma-charts/      # 框架无关 DrawList（CIE、双 ICC、TRC、SPD、条带网格、ΔE 热力图、漂移趋势、IT8 叠加、原生 Canvas QR）
│   ├── achroma-hal/         # 纯 Rust Wayland wp_color_manager_v1 + 双缓冲 10-bit SHM 色块、KWin/Mutter/Hyprland/dispwin 部署、EDID 与 USB
│   ├── achroma-net/         # 纯 Rust 局域网无线色块 HTTP 服务端与 Android 色块接收客户端
│   ├── achroma-core/        # 单向状态机与 Mozilla Fluent (.ftl) 中英双语引擎
│   └── achroma-ffi/         # 统一 AchromaController + C-ABI（libachroma_ffi.a / achroma_ffi.dll）+ Android JNI（libachroma_ffi.so）
├── apps/
│   ├── linux-adwaita/       # Linux 原生端（GTK 4 + Libadwaita 1.5 + Flatpak 清单）
│   ├── macos-swiftui/       # macOS 原生端（SwiftUI + AppKit + Universal arm64/x86_64）
│   ├── windows-winui3/      # Windows 10/11 原生端（C# WinUI 3 + Mica + x64/ARM64）
│   ├── android-compose/     # Android 原生端（Kotlin Compose Material 3 + JNI + UsbManager OTG）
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

# 4. Windows（x64 或 ARM64）
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 5. Android（arm64-v8a APK）
# 将交叉编译的 libachroma_ffi.so 放入 apps/android-compose/app/src/main/jniLibs/arm64-v8a/
gradle -p apps/android-compose assembleRelease
```

## 开源协议与 ArgyllCMS 隔离说明

- 本仓库（**Achroma**）采用 [Apache-2.0](LICENSE) 协议。
- 桌面端标准版聚合未经修改的官方独立 **ArgyllCMS 3.5.0** 可执行文件，仅通过外部 PTY 进程调用（不静态链接其源码）。ArgyllCMS 采用 **AGPL-3.0** 协议，每个标准版压缩包内均随附官方 `License.txt` 与源码归属声明（`ARGYLL_NOTICE.txt`）。
- Android 端包含 `usbio.c` 文件描述符补丁的交叉编译二进制独立维护于 **AGPL-3.0** 仓库（详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)）。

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

面向 **ArgyllCMS 3.5+** 的开源跨平台色彩校准工具。底层采用单一纯 Rust 色彩计算与硬件驱动核心，上层针对各操作系统提供原生界面，覆盖 Linux、macOS、Windows、Android 与 iOS 共 7 种平台架构。

---

## 发行版本与平台支持

桌面端提供两个版本：
- **标准版（`*-bundled`）**附带独立的 **ArgyllCMS 3.5.0** 可执行文件。Linux ARM64 版使用 Ubuntu 提供的原生 ArgyllCMS 软件包。
- **精简版（`*-lite`）**：仅包含界面与核心，自动识别系统 `PATH`、偏好设置中的自定义路径，或从应用内下载官方 3.5.0。

在 Linux x86_64 上，如果 ArgyllCMS 提示缺少 `libXss.so.1`，请安装该系统库后重新扫描。Ubuntu 或 Debian 用户可运行 `sudo apt install libxss1`。

| 平台与架构 | 原生界面 | 主要能力 |
| :--- | :--- | :--- |
| **Linux x86_64 / ARM64** | Rust **GTK 4 + Libadwaita 1.5** | 原生 Wayland `wp_color_manager_v1`、10-bit SHM 直通色块与 `-dweb` 桥接、KWin / GNOME / Hyprland / X11 配置部署 |
| **macOS 14+ Universal** (`arm64 + x86_64`) | **SwiftUI + AppKit** | 显示器自动校准与均匀度测试、ColorSync 安装、`.cube` 3D LUT 导出、Metal 矢量绘图 |
| **Windows 10/11 x86_64 / ARM64** | **C# WinUI 3 + Mica** | 便携免安装 `.zip`、完整显示器 / 打印机 / 扫描仪 / 点测流程、WCS / `dispwin` 部署与 VCGT 守护 |
| **Android 8–15 `arm64-v8a`** | **Kotlin Jetpack Compose Material 3** | 点测与光谱、均匀度测试、ICC 对比与 `.cube` 导出、16-bit 扫描仪视口、`UsbManager` OTG 与全屏无线色块接收 |
| **iOS 17+ `arm64`** | **SwiftUI（iPhone / iPad 通用）** | 未签名 `.ipa`（支持 AltStore / SideStore / Sideloadly / TrollStore）、OLED 全屏无线色块接收、局域网色块服务、点测与 ICC 检视 |

## 功能概览

- **外观与图表**：提供跟随系统、浅色、深色与 ISO 12646 零色偏中性暗灰四种外观；16-bit 色卡舞台与点测比色视窗保持独立中性围框，切换页签不改变整窗配色。内置浅/深色自适应 CIE 1931 xy / 1976 u'v'、1D TRC / VCGT、72 段彩虹光谱与 ΔE2000 热力图。
- **显示器校准**：支持五步自动校准（`dispcal` → `dispread` → `colprof` → `profcheck` → 应用配置）、自定义色温（`3000–10000 K`）与 CIE `(x, y)`、亮度（`40–1000 cd/m²`）、Gamma / L* / BT.1886 / PQ / HLG、测量模式（`-y`）、色块数（`32–512`）、建档算法（`-as`/`-ag`/`-ax`/`-al`）、OLED 10% 防 ABL、CCSS / 实时 `ccxxmake` CCMX / `oeminst` 校正、可选独立验证色表、校准旁路、后台 VCGT 守护、9 点 / 25 点 ISO 12646 色度与亮度均匀度测试及离线 HTML / CSV / JSON 报告。
- **ICC 与 3D LUT**：解析 ICC v2/v4（含 `chad` 逆变换、`lumi`、LUT 采样、`vcgt`、`MHC2` 与标签表），支持双 ICC 色域叠加对比，并导出 `17³ / 33³ / 65³` `.cube` 3D LUT（Rec.709 BT.1886、sRGB、Display P3、Adobe RGB、Rec.2020、Rec.2020 PQ，含 VCGT 烘焙，适用于 DaVinci Resolve、OBS、mpv、madVR）。
- **打印机（`.colproj`）**：支持 RGB / CMYK / 灰度、CMYK 总墨量与光源设置、纸张拼版、FWA 荧光增白剂补偿、真实 `printtarg` 无 ICC 16-bit 色表 TIFF 导出、条带图点击任意行重扫以及断点续扫工程归档。
- **扫描仪与翻拍**：16-bit 线性 TIFF 审计与高光裁切告警、角点定位与画布平移切换、射影单应性透视校正后供 `scanin` 提取、2.5× 放大镜、方差与灰尘异常色块标记、`scanin` → `colprof` 建档。
- **点测与光谱**：解析多行 `spotread -s` / `-T` 的 XYZ / Lab / xy / u'v' / CCT / Duv / Lux / SPD，并排呈现冷暖对比色块，按 CIE 13.3-1995 标准计算 CRI `Ra / R9`，依据环境照度换算建议屏幕亮度并一键套用。

## 源码结构

```text
achroma/
├── crates/
│   ├── achroma-color/       # CIEDE2000、色域、CCMX、CGATS、ICC v4、3D LUT (.cube)、均匀度与 16-bit TIFF
│   ├── achroma-argyll/      # Argyll 3.5+ 探测与下载、CLI 构建器、PTY 进程管理、Wayland -dweb 桥接
│   ├── achroma-session/     # config.toml、作业目录、.colproj、无 ICC TIFF、EDID 历史与 HTML/CSV 报告
│   ├── achroma-charts/      # 矢量 DrawList（CIE、TRC、72 段 SPD、均匀度、条带网格、ΔE 热力图、二维码）
│   ├── achroma-hal/         # Wayland wp_color_manager_v1 + 10-bit SHM、ICC 部署、EDID / USB 与移动 HAL
│   ├── achroma-net/         # 局域网无线色块 HTTP 服务端与接收端
│   ├── achroma-core/        # 状态机、四档主题与 Fluent (.ftl) 中英双语
│   └── achroma-ffi/         # 统一控制器 + C-ABI + Android JNI
├── apps/
│   ├── linux-adwaita/       # Linux (GTK 4 + Libadwaita 1.5 + PangoCairo)
│   ├── macos-swiftui/       # macOS Universal (SwiftUI + AppKit)
│   ├── windows-winui3/      # Windows x64 / ARM64 (C# WinUI 3)
│   ├── android-compose/     # Android arm64-v8a (Compose Material 3)
│   ├── ios-swiftui/         # iOS 17+ arm64 (SwiftUI + XcodeGen)
│   └── ui-preview/          # 无头核心与渲染基准测试
├── locales/                 # zh-CN 与 en-US 文案
├── assets/                  # 图标、.desktop、Info.plist、udev 规则
└── docs/                    # 架构文档与 Android Argyll 补丁说明
```

## 从源码构建

```sh
# 1. 核心测试与基准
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

# 4. iOS 17+ (arm64，需 macOS + Xcode + XcodeGen)
cargo build -p achroma-ffi --target aarch64-apple-ios --release
xcodegen generate --spec apps/ios-swiftui/project.yml --project apps/ios-swiftui
xcodebuild -project apps/ios-swiftui/AchromaIOS.xcodeproj -scheme AchromaIOS \
  -configuration Release -sdk iphoneos -arch arm64 CODE_SIGNING_ALLOWED=NO build

# 5. Windows (x64 / ARM64)
cargo build -p achroma-ffi --target x86_64-pc-windows-msvc --release
dotnet publish apps/windows-winui3/AchromaWinUI.csproj -c Release -f net8.0-windows10.0.19041.0 -r win-x64 -p:Platform=x64 --self-contained true -p:WindowsPackageType=None -p:WindowsAppSDKSelfContained=true -o dist\winui3

# 6. Android (arm64-v8a，需 Android NDK r27+ 与 JDK 17)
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

## 安全与更新日志

- 应用内与 CI 下载的官方 ArgyllCMS 3.5.0 压缩包均强制校验固定 SHA-256 摘要，并防御路径穿越与 ZIP 炸弹。
- 局域网无线色块服务对非本机客户端启用随机会话配对令牌（自动内嵌于二维码 URL）。
- 详见 [SECURITY.md](SECURITY.md) 与 [CHANGELOG.md](CHANGELOG.md)。

## 开源协议

- **Achroma** 采用 [Apache-2.0](LICENSE) 协议。
- 桌面标准版附带独立未经修改的官方 **ArgyllCMS 3.5.0** 可执行文件，仅通过外部 PTY 进程调用。ArgyllCMS 采用 **AGPL-3.0** 协议，压缩包内随附官方 `License.txt` 与源码归属声明（`ARGYLL_NOTICE.txt`）。
- Android 端 ArgyllCMS 交叉编译产物（含 `usbio.c` FD 补丁）独立维护于 AGPL-3.0 仓库，详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)。

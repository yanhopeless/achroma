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

面向 Windows、macOS、Linux（原生 Wayland / X11）与 Android 的开源 **ArgyllCMS 3.0+** 图形客户端。底层色彩科学、仪器驱动与原生 Wayland `wp_color_manager_v1` 协议栈全部以纯 Rust 实现，覆盖显示器、打印机、扫描仪校准与实时点测/光谱测量。

---

## 功能与平台能力矩阵

| 功能模块 | Windows 10/11 | macOS 13+ | Linux (Wayland) | Linux (X11) | Android 10+ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 显示器校准与验证（`dispcal`、`dispread`、`colprof`、`profcheck`） | 完整支持 | 完整支持（XDR 参考模式锁管线时仅验证） | 原生 `wp_color_manager_v1` 协议探测、10-bit `XRGB2101010` / 8-bit 直通测试色块表面（`wp_color_management_surface_v1`）、Argyll `-dweb` 桥接 | 完整支持（`dispcal` + `dispwin`） | 本机验证、LUT/ICC 导出、外接电视/监视器手持仪表、无线色块端 |
| 配置安装与 VCGT 保持 | WCS + 可选托盘 VCGT 守护 | ColorSync 原生加载 | 合成器原生部署：KWin（`kscreen-doctor`）、GNOME Mutter（`colormgr`）、Hyprland（`hyprctl`） | `colord` + `dispwin` | SAF 导出 `.icc` / `.cube` |
| 打印机特性化（`targen`、`printtarg`、`chartread`、`colprof`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（USB OTG 直连分光光度计 + `.colproj` 互导） |
| 扫描仪与翻拍特性化（`scanin`、`colprof`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（16-bit TIFF 解码 + 四角标拖拽 + 2.5× 放大镜） |
| 点测与光谱仪（`spotread`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（USB OTG 便携主机） |

## 界面与工程约定

- **浏览态原生，测量态中性灰**：常规浏览跟随系统外观与原生材质；进入硬件预调 HUD、主动测量、扫描仪色卡对位或点测模式时自动切换严格无色偏中性暗灰（`#1C1C1C` / `#262626` / `#383838`），并支持随时手动锁定。
- **等宽数字读数**：亮度（`cd/m²`）、色温（`K`）、`XYZ`、`Lab`、`ΔE2000` 与条带进度统一启用 `tabular-nums`，避免 5–20 Hz 实时刷新时数字跳动。
- **原生 Wayland 色彩管线**：纯 Rust 直连 Wayland 协议套接字（零 XWayland 依赖），读取合成器各输出 `wp_color_management_output_v1` 实测色域与亮度，通过 `wp_color_management_surface_v1` 直通色块窗口输出 10-bit 校准信号，并对接 KWin / Mutter / Hyprland 写入 ICC。
- **命令行透明与 PTY 直通兜底**：所有校准页实时展示对应 ArgyllCMS 命令行，并内置原始终端抽屉（直接发送 `Space`、`7`、`Esc` 等按键）应对仪器非预期提示。

## 工程结构

```text
achroma/
├── crates/
│   ├── achroma-color/     # CIEDE2000、多边形色域覆盖、3x3 CCMX 求解、CGATS、moxcms ICC + vcgt/MHC2、16-bit TIFF 解码与 Mip 金字塔
│   ├── achroma-argyll/    # Argyll 3.0+ 探测、3.5.x SHA-256 清单、全命令构建器（含 Wayland -dweb）、portable-pty 驱动、Mock 夹具
│   ├── achroma-session/   # .colproj ZIP 归档、无 ICC 16-bit 色表 TIFF、EDID 校准历史账本、CSV 与离线 HTML 验证报告
│   ├── achroma-charts/    # 框架无关 CIE（含双 ICC 叠加）/ TRC / SPD / 条带 / ΔE / 历史趋势 / IT8 DrawList 与 QR SVG
│   ├── achroma-hal/       # 纯 Rust Wayland wp_color_manager_v1 + 10-bit SHM 色块表面、合成器 ICC 部署、EDID 与 USB 权限探针
│   ├── achroma-net/       # 纯 Rust 局域网无线色块 HTTP/JSON 服务（LAN IPv4 自动发现 + OLED 窗口比例）
│   ├── achroma-core/      # 单向状态机与 Mozilla Fluent (.ftl) 中英双语引擎
│   └── achroma-ui/        # v0.2.0 四端 NSH 界面层（v0.3.0+ 起逐步切换为四端系统真原生外壳）
├── apps/
│   ├── ui-preview/        # 无头 16-bit 视口/图表/PTY/无线色块性能压测入口
│   └── android/           # 极薄 Android 宿主（UsbManager FD + SAF + 前台服务）
├── locales/               # zh-CN 与 en-US Fluent 文案包
├── assets/
│   ├── icons/             # 主 Logo SVG、托盘单色模板、多尺寸 PNG 与 Android 自适应图标 XML
│   ├── packaging/         # Linux .desktop（StartupWMClass=dev.achroma.app）与 macOS Info.plist
│   └── rules/             # Linux 参考 udev 规则（55-Argyll.rules）
└── docs/
    ├── design-spec.md           # 完整跨平台 UI/UX 与技术规格书
    ├── roadmap-v0.2-v0.4.md     # 四端真原生系统外壳演进路线图（Libadwaita / SwiftUI / WinUI 3 / Compose M3）
    └── android-argyll-patch.md  # 独立 AGPL-3.0 Android ArgyllCMS usbio.c FD 隔离构建说明
```

## 构建与测试

### 1. 运行纯 Rust 核心单元测试（无需系统 GUI 开发包）

```sh
cargo test --workspace
```

### 2. 运行 16-bit 视口、图表、四类仪器 PTY 与无线色块压测

```sh
cargo run --release -p achroma-ui-preview
```

### 3. 构建并运行原生桌面程序

Ubuntu / Debian 需先安装 GTK4 开发头：

```sh
sudo apt-get install -y libgtk-4-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
```

在 Linux（原生 Wayland / X11）、macOS 或 Windows 上运行：

```sh
cargo run --bin achroma --features desktop-host
```

## 开源协议与 ArgyllCMS 隔离说明

- 本仓库（**Achroma** 核心与 UI）采用 [Apache-2.0](LICENSE) 协议。
- 桌面端通过 PTY 进程通信调用外部官方 **ArgyllCMS 3.0+** 二进制，不静态链接其源码。首次启动自动检测 `PATH`，或经 SHA-256 校验安装独立官方 3.5.x 至应用数据目录，不修改系统旧版软件包。
- Android 端包含 `usbio.c` 文件描述符补丁的交叉编译二进制独立维护于 **AGPL-3.0** 仓库（`argyll-android-core`，详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)）。

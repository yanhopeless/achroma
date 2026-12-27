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
    <img src="https://github.com/yanhopeless/achroma/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-blue.svg" alt="License: Apache-2.0" />
  </a>
</p>

面向 Windows、macOS、Linux 与 Android 的开源 **ArgyllCMS 3.0+** 图形客户端，基于 [longbridge/nsh](https://github.com/longbridge/nsh)（`--template rust`，无 QuickJS 运行时）以纯 Rust 实现，覆盖显示器、打印机、扫描仪校准与实时点测/光谱测量。

---

## 功能与平台能力矩阵

| 功能模块 | Windows 10/11 | macOS 13+ | Linux (X11) | Linux (Wayland) | Android 10+ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 显示器校准与验证（`dispcal`、`dispread`、`colprof`、`profcheck`） | 完整支持 | 完整支持（XDR 参考模式锁管线时仅验证） | 完整支持 | 支持验证与合成器 ICC 注册（`wp_color_management_v1` / `colord`）；底层 VCGT 校准需切换 X11 | 本机验证、LUT/ICC 导出、外接电视/监视器手持仪表、无线色块端 |
| 配置安装与 VCGT 保持 | WCS + 可选单二进制托盘 VCGT 守护 | ColorSync 原生加载 | `colord` + `dispwin` | `colord` / 合成器 | SAF 导出 `.icc` / `.cube` |
| 打印机特性化（`targen`、`printtarg`、`chartread`、`colprof`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（USB OTG 直连分光光度计 + `.colproj` 互导） |
| 扫描仪与翻拍特性化（`scanin`、`colprof`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（16-bit TIFF/DNG 导入 + 触控放大镜） |
| 点测与光谱仪（`spotread`） | 完整支持 | 完整支持 | 完整支持 | 完整支持 | 完整支持（USB OTG 便携主机） |

## 界面与工程约定

- **中性灰工作区**：进入测量、色卡对齐或硬件预调时强制切换无色偏中性灰界面（`#1C1C1C` / `#262626` / `#383838`），避免屏幕杂散光与视觉色适应干扰读数。
- **等宽数字读数**：亮度（`cd/m²`）、色温（`K`）、`XYZ`、`Lab`、`ΔE2000` 与条带进度统一启用 `tabular-nums`，防止 5–20 Hz 刷新时数字左右跳动。
- **四端原生外壳 + 单份共享视图**：窗口标题栏、导航层级、设置入口形态、对话框按钮左右序（Windows 确认在左，macOS/Linux/Android 取消在左）与 Design Tokens 按平台分叉；校准表单、图表与工作台维护一套响应式 Rust 代码。
- **命令行透明与 PTY 直通兜底**：所有校准页实时展示对应 ArgyllCMS 命令行，并内置原始终端抽屉（支持直接发送 `Space`、`7`、`Esc` 等按键）应对仪器非预期提示。

## 工程结构

```text
achroma/
├── crates/
│   ├── achroma-color/     # CIEDE2000、多边形色域覆盖计算、3x3 CCMX 最小二乘求解、CGATS、moxcms ICC + vcgt/MHC2、16-bit TIFF 体检
│   ├── achroma-argyll/    # Argyll 3.0+ 探测、3.5.x SHA-256 清单、全命令构建器、portable-pty 驱动、四类仪器 Mock PTY 夹具
│   ├── achroma-session/   # .colproj 透明 ZIP/目录归档与无 ICC 16-bit 色表 TIFF 导出
│   ├── achroma-charts/    # 与框架解耦的 CIE / TRC / SPD / 条带 / ΔE / IT8 DrawList 与 16-bit 离屏视口/放大镜
│   ├── achroma-hal/       # EDID 显示器识别、sysfs USB 权限探针、WCS/ColorSync/Wayland/colord 与系统 ICC 扫描
│   ├── achroma-net/       # 纯 Rust 局域网无线色块 HTTP/JSON 服务（支持 OLED 窗口比例）
│   ├── achroma-core/      # 单向状态机与 Mozilla Fluent (.ftl) 中英双语引擎
│   └── achroma-ui/        # 四平台原生外壳、ApplicationMenu、Tray VCGT 守护与单份共享视图
├── apps/
│   ├── ui-preview/        # 无头 16-bit 视口/图表/PTY/无线色块压测入口
│   └── android/           # 极薄 Android 宿主（NshView + UsbManager FD + SAF + 前台服务）
├── locales/               # zh-CN 与 en-US Fluent 文案包
├── assets/rules/          # Linux 参考 udev 规则（55-Argyll.rules）
└── docs/
    ├── design-spec.md           # 完整跨平台 UI/UX 与技术规格书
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

### 3. 运行无头 NSH UI 交互测试

需已安装 [nsh](https://nsh.dev) CLI（`0.10.1`）：

```sh
nsh test
```

### 4. 构建并运行原生桌面程序

Ubuntu / Debian 需先安装 GTK4 开发头：

```sh
sudo apt-get install -y libgtk-4-dev libpango1.0-dev libcairo2-dev libgdk-pixbuf-2.0-dev
```

在 Linux、macOS 或 Windows 上运行：

```sh
cargo run --bin achroma --features desktop-host
# 或使用 NSH CLI：
nsh run
```

## 开源协议与 ArgyllCMS 隔离说明

- 本仓库（**Achroma** 核心与 UI）采用 [Apache-2.0](LICENSE) 协议。
- 桌面端通过 PTY 进程通信调用外部官方 **ArgyllCMS 3.0+** 二进制，不静态链接其源码。首次启动自动检测 `PATH`，或经 SHA-256 校验安装独立官方 3.5.x 至应用数据目录，不修改系统旧版软件包。
- Android 端包含 `usbio.c` 文件描述符补丁的交叉编译二进制独立维护于 **AGPL-3.0** 仓库（`argyll-android-core`，详见 [docs/android-argyll-patch.md](docs/android-argyll-patch.md)）。

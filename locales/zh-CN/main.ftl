# Achroma 中文工程化文案（严禁营销腔、拟人鼓励与中英混杂）

app-name = Achroma

# 导航分组与一级入口
group-calibration = 校准
group-tools = 工具
group-connected = 已连接仪器

nav-display = 显示器
nav-printer = 打印机
nav-scanner = 扫描仪
nav-spot = 点测与光谱
nav-profiles = 配置文件
nav-instruments = 仪器与内核
nav-settings = 设置

# 顶栏与外观模式
mode-neutral-gray = 中性灰锁定
mode-auto-native = 跟随系统外观
mode-neutral-auto-active = 中性灰（测量自动启用）
locale-switch = EN / 中文
shell-inspector-toggle = 检查器
shell-menu-title = 主菜单
shell-shortcuts-hint = 快捷键：⌘/, 首选项 · ⌘/H 预调 HUD · ⌘/` 终端抽屉 · ⌥⌘I 检查器
shell-collapse-nav = 折叠侧栏

# 通用状态
status-no-instrument = 未检测到支持的测色仪器。通过 USB 连接仪器后点击「重新扫描」。
status-instrument-ready = {$model} · {$transport} · 就绪
status-argyll-missing = 未检测到 ArgyllCMS 3.0+。可一键下载官方 3.5.x 到应用目录，或手动指定路径。
status-argyll-legacy = 检测到系统 PATH 中的旧版 ArgyllCMS（{$version}）。建议安装独立 3.5.x 到应用目录，不覆盖系统包。
status-argyll-ready = ArgyllCMS {$version}

# 显示器模块
display-title = 显示器校准与验证
display-breadcrumb = 1. 设备与仪器  ›  2. 校准目标  ›  3. 硬件预调  ›  4. 验证与历史
display-section-device = 目标显示器与测色仪器
display-section-target = 校准目标
display-section-cli = ArgyllCMS 命令行预览
display-section-verify = 校准验证报告 (ΔE2000)
display-section-history = 校准历史与稳定性趋势
display-section-terminal = 原始终端直通抽屉 (PTY 兜底)
display-oled-on = OLED 防 ABL：开启 (10%)
display-oled-off = OLED 防 ABL：关闭
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = 印刷软打样 (D50 · 90 cd/m² · L*)
display-preset-native = 原生仅特性化
display-action-hud = 打开硬件预调 HUD
display-action-start = 开始测量
display-action-terminal = 终端抽屉
display-action-record-history = 记录本次快照
display-action-export-html = 导出 HTML 验收报告
display-action-export-csv = 导出历史 CSV
display-preflight-wayland = 当前为 Wayland 会话：支持经合成器色彩管理协议验证与安装 ICC；完整 VCGT 校准需切换 X11 会话。
display-preflight-oled = OLED 面板：建议色块面积不超过 10% 并启用黑色背景，避免触发 ABL 亮度限制。
display-verify-line = ΔE2000 均值 {$mean} · 95% 分位 {$p95} · 最大 {$max}（{$patch}）· {$status}
display-history-summary = 共 {$count} 条校准记录 · 最新 {$cct} K · 均值 ΔE {$mean}
display-history-empty = 当前显示器暂无校准历史。点击「记录本次快照」写入本地账本。
verify-pass = 通过
verify-fail = 未通过

# 原始 PTY 按键
pty-key-space = 按键：Space
pty-key-continue = 按键：7（继续校准）
pty-key-esc = 按键：Esc
pty-replay-i1d = 回放 i1Display 样本

# 预调 HUD
hud-title = 硬件白点与亮度预调
hud-hint-cool = 白点偏冷（当前 {$current} K，目标 {$target} K）：调低显示器蓝色增益。
hud-hint-warm = 白点偏暖（当前 {$current} K，目标 {$target} K）：调高显示器蓝色增益。
hud-hint-ok = 白点与亮度已落入容差范围，可继续自动测量。

# 打印机模块
printer-title = 打印机特性化（.colproj）
printer-breadcrumb = 1. 生成色表  ›  2. 无色彩管理打印  ›  3. 条带扫描  ›  4. 生成配置
printer-resume-note = 打印色表后请静置干燥 12–24 小时。工程自动保存为 .colproj 归档，可随时跨天或转入 Android 端继续扫条带。
printer-section-chart = 色表拼版与无色彩管理打印
printer-section-workbench = 条带扫描工作台 (chartread -r)
printer-sheet-summary = {$name} · 共 {$pages} 页 {$paper} · {$rows} 行 × {$cols} 列 · {$channel}
printer-row-status = 当前行 {$row}（{$done} / {$total}） · 方向：从左向右 → · 命令：{$cli}
printer-action-scan-ok = 模拟扫描下一行（通过）
printer-action-scan-err = 模拟速度过快异常
printer-action-white-tile = 校准白板
printer-action-export-tiff = 导出无 ICC 16-bit 色表 TIFF
printer-action-save-proj = 保存 .colproj 工程
printer-action-open-proj = 打开 .colproj 工程
printer-strip-error = 行 {$row}（{$index} / {$total}）读数异常：滑动速度过快。将仪器放回行首，匀速重扫当前行。

# 扫描仪模块
scanner-title = 扫描仪与翻拍色卡特性化
scanner-breadcrumb = 1. 导入 16-bit 原图  ›  2. 四角定位与采样框  ›  3. 生成与自检
scanner-section-target = 色卡模板与 16-bit 原图体检
scanner-section-canvas = 16-bit 视口与四角定位（拖拽控制柄触发 2.5× 放大镜）
scanner-action-import-tiff = 导入 16-bit TIFF 原图
scanner-action-reset-view = 重置视角与角点
scanner-zoom-in = 放大 +
scanner-zoom-out = 缩小 -
scanner-margin-down = 采样区 -5%
scanner-margin-up = 采样区 +5%
scanner-target-summary = {$label}（{$cht}） · 内缩比例 {$shrink}% · 缩放 {$zoom}% · {$file}（{$w}×{$h}，{$bits}-bit）
scanner-outliers-line = 方差 / 灰尘异常色块：{$list}
scanner-loupe-label = 2.5× 角点放大镜 · {$corner}（{$x}, {$y}）
scanner-input-ok = 16-bit 无压缩线性 TIFF，未检测到高光裁切或非预期 ICC。
scanner-clip-warning = 检测到 {$count} 个高光裁切像素（≥ 65500 / 65535），请降低扫描曝光。

# 点测与光谱
spot-title = 实时点测与光谱仪
spot-section-live = 实时读数与光谱功率分布 (380–730 nm)
spot-no-ref = 未设色差基准
spot-de-ref = 相对基准 ΔE2000：{$de}
spot-mode-ambient = 环境光模式 (-a)
spot-mode-emissive = 显示发光模式 (-yl)
spot-action-measure = 触发单次测量
spot-action-set-ref = 设为色差基准

# ICC 配置文件与双对比
profiles-title = ICC 配置文件与双色域对比
profiles-section-dirs = 系统与本地 ICC 配置文件
profiles-section-inspector = 配置文件详细检视 (moxcms + vcgt/MHC2)
profiles-section-gamut = 双 ICC 色域叠加对比
profiles-action-import = 导入本地 .icc / .icm
profiles-action-compare-p3 = 对照：内置 Display P3
profiles-action-compare-srgb = 对照：内置 sRGB
profiles-action-clear-compare = 清除对照
profiles-empty = 在 {$dir} 中未找到 .icc / .icm 文件（已加载内置 sRGB / P3 基准供检视）
profiles-found = 已发现 {$count} 个系统配置文件，点击下方条目查看 Tag 与 VCGT 曲线
profiles-meta-line = 类型：{$class} · 空间：{$space} · 体积：{$size} B · VCGT：{$vcgt} · MHC2：{$mhc2}

# 仪器与无线色块端
instruments-title = 仪器驱动、内核与无线色块端
instruments-section-runtime = ArgyllCMS 3.0+ 执行内核
instruments-section-usb = USB 硬件与权限探测
instruments-section-wireless = 局域网无线色块端（手机 / 电视 / 外接浏览器）
instruments-usb-empty = 当前未在系统 USB 总线中发现已支持的测色仪 VID/PID。
instruments-manifest-line = 官方 {$version} 归档：{$url}
instruments-manifest-none = 当前目标平台暂无预编译归档清单。
wireless-start = 启动局域网色块服务
wireless-stop = 停止色块服务
wireless-stopped = 未启动。启动后手机或电视浏览器扫码即可作为全屏 OLED 色块端。
wireless-running = 监听地址：{$url} · 窗口比例：{$scale}% · 序号 #{$seq}
wireless-patch-white = 推送白场 (100%)
wireless-patch-gray = 推送 50% 中灰
wireless-patch-red = 推送纯红基色

# 原生 Wayland 色彩管理与测试块
wayland-section-title = 原生 Wayland 色彩管线 (wp_color_manager_v1)
wayland-status-cm = 已连接 {$compositor} · wp_color_manager_v1 v{$ver} · {$depth} · 直通色块就绪
wayland-status-basic = 已连接 {$compositor} · 合成器 / colord ICC 管线（未广播 wp_color_manager_v1）
wayland-status-inactive = 当前非 Wayland 会话（在原生 Wayland 会话下自动启用 wp_color_manager_v1 与 10-bit SHM 色块）
wayland-dweb-title = ArgyllCMS Wayland 原生色块桥接 (-dweb:8088)
wayland-dweb-sub = 绕过 XWayland 与浏览器色彩转换，由 Achroma 原生 Wayland 表面呈现校准色块
wayland-patch-open = 打开原生 Wayland 测试色块
wayland-patch-close = 关闭 Wayland 色块
wayland-patch-fullscreen = 全屏目标输出
wayland-patch-windowed = 窗口模式
profiles-section-deploy = 系统与 Wayland 合成器配置部署
profiles-deploy-action = 部署至当前输出
profiles-deploy-bypass = 校准前直通命令

# 偏好设置与开发者多端外壳预览
settings-title = 偏好设置
settings-tab-general = 通用与外观
settings-tab-runtime = Argyll 内核
settings-tab-preview = 平台壳预览
settings-section-general = 外观、语言与 VCGT 守护
settings-section-shell-preview = 多平台原生外壳预览（默认严格跟随宿主 OS）
settings-shell-auto = 自动（宿主 OS）
settings-shell-win = Windows (Fluent 2)
settings-shell-mac = macOS (Apple HIG)
settings-shell-linux = Linux (Libadwaita)
settings-shell-android-phone = Android 手机 (M3)
settings-shell-android-tablet = Android 平板 (M3)

# 托盘与操作按钮
tray-vcgt-active = VCGT 守护：保持加载
tray-vcgt-paused = VCGT 守护：已暂停

dialog-cancel = 取消
dialog-install = 安装配置文件
action-rescan = 重新扫描
action-close = 关闭

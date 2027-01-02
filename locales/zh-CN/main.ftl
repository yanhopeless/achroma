# Achroma 中文界面文案（克制、精准、专业工具风格）

app-name = Achroma
app-version = Achroma v1.4.0 · Apache-2.0

# 导航分组与一级入口
group-calibration = 校准
group-tools = 工具
group-devices = 设备
group-connected = 已连接仪器

nav-display = 显示器
nav-printer = 打印机
nav-scanner = 扫描仪
nav-spot = 点测与光谱
nav-profiles = 配置文件
nav-instruments = 仪器与内核
nav-settings = 设置

# 顶栏与外观主题
theme-label = 外观
theme-system = 跟随系统
theme-light = 浅色
theme-dark = 深色
theme-neutral-gray = 中性暗灰
mode-neutral-gray = 中性暗灰
mode-auto-native = 跟随系统
mode-neutral-auto-active = 中性暗灰
locale-switch = EN / 中文
shell-inspector-toggle = 检查器
shell-menu-title = 菜单
shell-shortcuts-hint = 快捷键：Mod+, 首选项 · Mod+H 预调 HUD · Mod+R 重新扫描
shell-collapse-nav = 折叠侧栏
action-dismiss = 关闭
action-reset-defaults = 恢复默认
action-browse = 选择
action-inspect = 检视
action-active = 当前

# 侧栏状态简讯
sidebar-argyll-ready = ArgyllCMS 就绪
sidebar-argyll-missing = ArgyllCMS 不可用

# KPI 摘要标签与向导阶段
kpi-gamut = 色域 (sRGB / P3)
kpi-space = 色彩空间
kpi-patches = 色块数量
kpi-progress = 扫描进度
kpi-file = 当前图像
kpi-resolution = 分辨率与位深
kpi-zoom = 缩放 / 采样区
kpi-outliers = 异常色块
display-target-preset = 预设
printer-color-space = 色彩空间
printer-instrument = 测色仪
printer-patches = 色块数量
printer-illuminant = 观察光源
scanner-target-label = 色卡模板
spot-swatch-stage-title = 比色视窗
instruments-runtime-hint = 独立外部进程运行，不修改系统环境
wizard-stage-idle = 待命
wizard-stage-dispcal = 校准白点与灰阶
wizard-stage-osd-confirm = 等待 OSD 调校确认
wizard-stage-dispread = 采集特性化色块
wizard-stage-colprof = 生成 ICC 配置
wizard-stage-profcheck = 验证 ΔE2000 精度
wizard-stage-deploying = 应用 ICC 配置
wizard-stage-completed = 校准完成
wizard-stage-failed = 执行异常
wizard-step-1 = 白点
wizard-step-2 = OSD
wizard-step-3 = 采样
wizard-step-4 = 建档
wizard-step-5 = 验证
display-section-advanced = 手动分步与终端
spot-section-telemetry = 色度与环境光

# 通用状态
status-no-instrument = 未检测到测色仪
status-instrument-ready = {$model} · {$transport} · 就绪
status-argyll-missing = 未检测到 ArgyllCMS 3.0+，可直接下载 3.5.0 或手动指定目录
status-argyll-missing-library = ArgyllCMS 缺少系统库 {$library}，请安装后重新扫描。
status-argyll-missing-xss = ArgyllCMS 缺少系统库 libXss.so.1。在 Ubuntu 或 Debian 上，请安装 libxss1 后重新扫描。
status-argyll-legacy = 系统 PATH 为旧版 ArgyllCMS（{$version}），建议安装独立 3.5.0
status-argyll-ready = ArgyllCMS {$version}
status-downloading = 正在下载并校验 ArgyllCMS 3.5.0…

# 显示器模块
display-title = 显示器校准
display-subtab-calibrate = 校准与验证
display-subtab-uniformity = 均匀度测试
display-breadcrumb = 设备 · 目标 · 预调 · 建档与验证
display-section-device = 显示器与测色仪
display-section-target = 校准目标
display-section-wizard = 自动校准
display-section-pipeline = 手动分步命令
display-section-cli = 命令行预览
display-section-verify = 验证报告 (ΔE2000)
display-section-history = 历史漂移趋势
display-section-terminal = 终端输出 (PTY)
display-select-monitor = 目标显示器
display-oled-on = OLED 防 ABL：开启
display-oled-off = OLED 防 ABL：关闭
display-oled-sub = 限制色块面积 10% 并采用纯黑背景，避免 OLED 触发自动亮度限制
display-preset-srgb = sRGB · D65 / 120 nit
display-preset-p3 = Display P3 · D65 / 120 nit
display-preset-softproof = 软打样 · D50 / 90 nit
display-preset-native = 原生色域
display-target-wp = 白点色温 (K)
display-target-xy = 自定义白点 CIE (x, y)
display-target-lum = 目标亮度 (cd/m²)
display-target-curve = 色调曲线
display-target-gamma = 自定义 Gamma
display-target-quality = 采样精度
display-quality-low = 快速
display-quality-medium = 标准
display-quality-high = 高精度
display-ccss-import = 光谱校正 (CCSS / CCMX)
display-ccss-clear = 清除
display-ccmx-wizard = 生成 CCMX 示例
display-ccmx-example = CCMX 示例（未应用）
display-ccmx-live = 双仪实测 CCMX (ccxxmake)
display-oeminst = 导入 OEM 校正 (oeminst)
display-mode-flag = 测量模式
display-patch-count = 特性化色块数
display-colprof-algo = 建档算法
display-verify-standard = 验证标准
display-independent-verify = 独立验证色卡（避免自拟合偏差）
display-bypass-now = 校准前直通
display-wizard-start = 开始校准
display-wizard-osd-done = 完成 OSD 调校，继续
display-wizard-cancel = 停止
display-wizard-skip-osd = 跳过 OSD 预调
display-wizard-auto-deploy = 验证通过后自动应用 ICC
display-step-dispcal = 校准白点 (dispcal)
display-step-dispread = 采集色块 (dispread)
display-step-colprof = 生成配置 (colprof)
display-step-profcheck = 精度验证 (profcheck)
display-step-stop = 停止任务
display-action-hud = 硬件预调 HUD
display-action-start = 开始测量
display-action-terminal = 终端输出
display-action-record-history = 记录快照
display-action-export-html = 导出 HTML
display-action-export-csv = 导出 CSV
display-preflight-wayland = 原生 Wayland 会话：支持 wp_color_manager_v1 直通色块与 ICC 部署
display-preflight-oled = OLED 面板建议保持 10% 色块面积并启用黑色背景
display-verify-line = 均值 {$mean} · P95 {$p95} · 最大 {$max}（{$patch}）· {$status}
display-history-summary = 共 {$count} 条记录 · 最新 {$cct} K · 均值 ΔE {$mean}
display-history-empty = 暂无历史记录
verify-pass = 通过
verify-fail = 未通过
verify-pending = 待测
uniformity-sample = 参考样本
uniformity-need-reading = 请先在点测页用仪器获取该区域的发光读数，再记录到网格。

# 显示器均匀度测试 (ISO 12646)
uniformity-title = 屏幕均匀度测试 (ISO 12646)
uniformity-grid-9 = 9 点 (3×3)
uniformity-grid-25 = 25 点 (5×5)
uniformity-measure-cell = 测量选中区域
uniformity-measure-demo = 填充参考样本
uniformity-reset = 重置
uniformity-criterion = 判据：亮度偏差 ≤ 10% 且白点 ΔE2000 ≤ 3.0

# 原始 PTY 按键与样本回放
pty-key-space = Space
pty-key-continue = 继续 (7)
pty-key-esc = Esc
pty-replay-i1d = 回放 i1Display
pty-replay-i1p = 回放 i1Pro
pty-replay-spyder = 回放 Spyder
pty-replay-munki = 回放 ColorMunki

# 预调 HUD
hud-title = 硬件白点与亮度预调
hud-luminance = 亮度
hud-cct = 色温
hud-de = 白点 ΔE
hud-rgb-gain = RGB 增益偏差
hud-hint-cool = 偏冷（{$current} K / 目标 {$target} K）：调低蓝色增益
hud-hint-warm = 偏暖（{$current} K / 目标 {$target} K）：调高蓝色增益
hud-hint-ok = 白点与亮度已达容差，可继续测量
hud-osd-black = 1 黑电平
hud-osd-white-point = 2 白点
hud-osd-white-level = 3 白亮度
hud-osd-check-all = 6 综合检查
hud-waiting-live = 等待实机读数（未收到实时测量）

# 打印机模块
printer-title = 工程名称
printer-breadcrumb = 色表 · 打印 · 扫条带 · 建档
printer-resume-note = 打印后请静置干燥 12–24 小时；点击条带图任意行可单独重扫
printer-section-chart = 色表参数
printer-section-workbench = 条带扫描工作台
printer-section-pipeline = 测量与建档
printer-paper-size = 纸张尺寸
printer-fwa-toggle = 荧光增白剂补偿
printer-ink-limit = 总墨量上限 (CMYK)
printer-step-targen = 生成色块
printer-step-printtarg = 拼版导出
printer-step-chartread = 条带扫描
printer-step-colprof = 生成 ICC
printer-rescan-row-hint = 点击任意行定位并重扫
printer-sheet-summary = {$name} · {$pages} 页 {$paper} · {$rows}×{$cols} · {$channel}
printer-row-status = 第 {$row} 行（{$done}/{$total}）· 左 → 右
printer-action-scan-ok = 模拟通过
printer-action-scan-err = 模拟超速
printer-action-white-tile = 校准白板
printer-action-export-tiff = 导出 16-bit 色表
printer-action-save-proj = 保存工程
printer-action-open-proj = 打开工程
printer-strip-error = 第 {$row} 行（{$index}/{$total}）滑动过快，请放回行首匀速重扫

# 扫描仪模块
scanner-title = 扫描仪特性化
scanner-breadcrumb = 原图 · 四角定位 · 建档
scanner-section-target = 色卡与原图
scanner-section-canvas = 16-bit 视口与四角定位
scanner-mode-corners = 角点定位
scanner-mode-pan = 平移画布
scanner-action-import-tiff = 导入 TIFF
scanner-action-import-ref = 导入参考文件
scanner-action-reset-view = 重置
scanner-step-scanin = 提取采样
scanner-step-colprof = 生成 ICC
scanner-zoom-in = +
scanner-zoom-out = −
scanner-margin-down = 采样 −5%
scanner-margin-up = 采样 +5%
scanner-target-summary = {$label} ({$cht}) · 采样 {$shrink}% · 缩放 {$zoom}% · {$file} ({$w}×{$h}, {$bits}-bit)
scanner-outliers-line = 异常色块：{$list}
scanner-loupe-label = 2.5× 角点放大镜
scanner-input-ok = 16-bit 线性 · 无裁切 · 无内嵌 ICC
scanner-clip-warning = 检测到 {$count} 个高光裁切像素（≥ 65500），请降低曝光

# 点测与光谱
spot-title = 点测与光谱
spot-section-live = 光谱分布 (380–730 nm)
spot-swatch-measured = 实测色
spot-swatch-reference = 基准色
spot-luminance = 亮度
spot-cct = 色温
spot-de = 色差 ΔE2000
spot-cri = 显色指数
spot-ambient-advice = 建议屏幕亮度
spot-apply-recommended = 套用亮度
spot-continuous = 连续测量
spot-no-ref = 未设基准
spot-de-ref = 相对基准 ΔE2000：{$de}
spot-mode-ambient = 环境光
spot-mode-emissive = 屏幕
spot-action-measure = 单次测量
spot-action-set-ref = 设为基准
spot-action-run-live = 实机测量

# ICC 配置文件、双对比与 3D LUT (.cube)
profiles-title = 配置文件与 3D LUT
profiles-subtab-inspector = ICC 检视与对比
profiles-subtab-lut3d = 3D LUT 导出 (.cube)
profiles-section-dirs = 系统配置文件
profiles-section-inspector = 配置文件检视
profiles-section-gamut = 色域对比
profiles-section-deploy = 应用配置
profiles-section-lut3d = 3D LUT 导出 (.cube)
profiles-lut-source = 源色彩空间
profiles-lut-grid = 网格精度
profiles-lut-intent = 渲染意图
profiles-lut-export = 导出 .cube
profiles-lut-note = 适用于 DaVinci Resolve、OBS、mpv 与 madVR
profiles-action-import = 导入 ICC
profiles-action-import-compare = 导入对照
profiles-action-compare-p3 = Display P3
profiles-action-compare-srgb = sRGB
profiles-action-clear-compare = 无对照
profiles-deploy-action = 应用至当前显示器
profiles-deploy-apply-cmd = 应用命令
profiles-deploy-bypass = 校准前直通
profiles-empty = {$dir} 中暂无 ICC 文件（已加载内置基准）
profiles-found = 共 {$count} 份配置文件
profiles-meta-line = {$class} · {$space} · {$size} B · VCGT {$vcgt} · MHC2 {$mhc2}

# 仪器、内核与无线色块端
instruments-title = 仪器与内核
instruments-section-runtime = ArgyllCMS 内核
instruments-section-usb = USB 仪器
instruments-section-wireless = 无线色块端
instruments-section-receiver = 全屏色块接收
instruments-action-download = 下载 3.5.0
instruments-action-import-archive = 导入离线包
instruments-usb-empty = 未检测到已连接的 USB 测色仪
instruments-manifest-line = 官方 {$version}：{$url}
instruments-manifest-none = 当前架构无预编译包，请使用系统包或本地目录
wireless-start = 启动服务
wireless-stop = 停止服务
wireless-stopped = 手机或电视浏览器扫码即可作为全屏测试色块屏
wireless-running = {$url} · 窗口 {$scale}% · #{$seq}
wireless-patch-white = 白场
wireless-patch-gray = 50% 灰
wireless-patch-red = 纯红
wireless-receiver-enter = 进入全屏色块模式
wireless-receiver-exit = 退出全屏
wireless-receiver-hint = 输入桌面端局域网地址以接收全屏色块

# 原生 Wayland 色彩管理与测试块
wayland-section-title = Wayland 色彩管线
wayland-status-cm = {$compositor} · wp_color_manager_v1 v{$ver} · {$depth}
wayland-status-basic = {$compositor} · 合成器 / colord ICC
wayland-status-inactive = X11 会话（Wayland 下自动启用直通色块）
wayland-dweb-title = Wayland 原生色块桥接 (-dweb)
wayland-dweb-sub = 测量时自动启用 10-bit 原生 Wayland 色块窗
wayland-patch-open = 打开测试色块
wayland-patch-close = 关闭色块
wayland-patch-fullscreen = 全屏模式
wayland-patch-windowed = 窗口模式

# 偏好设置与持久化
settings-title = 偏好设置
settings-tab-general = 通用与外观
settings-tab-targets = 默认目标
settings-tab-runtime = 内核与路径
settings-tab-about = 关于
settings-section-general = 外观与语言
settings-neutral-lock-sub = 仅在手动选择「中性暗灰」时整窗启用零色偏暗灰
settings-vcgt-guard = VCGT 守护（防休眠或全屏应用重置 LUT）
settings-argyll-path = ArgyllCMS bin 目录
settings-jobs-path = 校准工作目录
settings-dweb-port = Wayland 桥接端口
settings-about-body = Achroma v1.4.0（Apache-2.0），基于纯 Rust 核心与各平台原生界面。桌面标准版附带独立 ArgyllCMS 3.5.0 外部工具（AGPL-3.0，授权见随附 License.txt）。

# 托盘与操作按钮
tray-vcgt-active = VCGT 守护：运行中
tray-vcgt-paused = VCGT 守护：已暂停

dialog-cancel = 取消
dialog-install = 安装配置
action-rescan = 重新扫描
action-close = 关闭

# v1.4.0 新增：界面控件、本地化提示与首次引导
menu-preferences = 偏好设置
menu-hud = 硬件预调 HUD
menu-rescan = 重新扫描环境
menu-quit = 退出 Achroma
onboarding-title = 未检测到 ArgyllCMS 3.0+
onboarding-body = 下载经 SHA-256 校验的官方 ArgyllCMS 3.5.0，或在设置中指定本地 bin 目录即可开始实机校准。
profiles-search-placeholder = 搜索配置文件…
profiles-builtin-p3 = 内置 Display P3
profiles-builtin-srgb = 内置 sRGB
profiles-vcgt-autostart = 安装开机 VCGT 加载项
profiles-tags-label = 标签
profiles-icc-version = 版本
intent-perceptual = 感知
intent-relative = 相对色度
intent-absolute = 绝对色度
color-space-gray = 灰度
curve-native = 原生
curve-pq = PQ (ST.2084 HDR)
curve-hlg = HLG (HDR)
badge-sample-data = 示例数据
badge-live-data = 实机读数
scanner-clip-banner = 检测到高光裁切（{$pct}%），建议降低扫描曝光
display-export-verify-csv = 导出色块 CSV
display-export-verify-json = 导出验证 JSON

# 运行时提示与通知（全双语）
prompt-white-tile = 请将分光光度计放于白色校准瓷砖上，然后按 Space。
prompt-interactive-menu = 交互菜单就绪：请通过显示器 OSD 调校 RGB/亮度，完成后点击继续 (7)。
prompt-place-sensor = 请将测色仪紧贴屏幕测试色块区，然后按 Space。
prompt-ready-strip = 准备扫描第 {$row} 行条带（从左向右匀速滑动）。
notice-job-busy = 请先等待或停止当前正在运行的 ArgyllCMS 任务。
notice-job-stopped = 已停止当前 ArgyllCMS 任务。
notice-job-started = 已启动 ArgyllCMS 实时任务：{$tool}
notice-job-failed = {$tool} 执行失败，请查看 PTY 终端日志。
notice-verify-passed = 精度验证通过（均值 ΔE {$mean}，最大 ΔE {$max}）。
notice-verify-failed = 精度验证未通过（均值 ΔE {$mean}，最大 ΔE {$max}），未自动应用配置。
notice-verify-missing = profcheck 未返回有效的 CIEDE2000 摘要。
notice-profile-built = 已生成并载入 ICC 配置：{$path}
notice-argyll-missing = 未找到 ArgyllCMS 3.0+，请下载/导入 3.5.0 或使用样本回放预览 {$tool}。
notice-argyll-legacy = 系统 ArgyllCMS {$version} 低于 3.0.0，请在仪器页或设置中安装 3.5.0。
notice-argyll-installed = 已安装 {$count} 个 ArgyllCMS 文件至 {$dir}
notice-argyll-downloading = 正在后台下载并校验 ArgyllCMS {$version}…
notice-argyll-already-running = ArgyllCMS 下载或安装任务正在进行中…
notice-config-reset = 已将偏好设置恢复为出厂默认值。
notice-defaults-saved = 已将当前校准目标保存为启动默认值。
notice-argyll-dir-saved = 已保存 ArgyllCMS 目录并重新扫描。
notice-jobs-dir-saved = 已保存校准工作目录。
notice-snapshot-saved = 已记录第 #{$index} 条校准历史快照。
notice-verify-first = 请先完成精度验证后再保存快照或导出报告。
notice-scanner-need-tiff = 请先导入 16-bit 色卡 TIFF 原图后再执行 scanin。
notice-scanner-need-ref = 请先选择色卡参考文件（.txt / .cie）后再执行 scanin。
notice-lut-exported = 已导出 {$size}³ 3D LUT (.cube)：{$path}
notice-lut-failed = 3D LUT 导出失败：{$err}
notice-tiff-exported = 已导出无 ICC 16-bit 色表 TIFF：{$path}
notice-tiff-need-argyll = 需先运行 printtarg（或安装 ArgyllCMS）以导出真实可扫描的打印色表。
notice-colproj-saved = 已保存 .colproj 工程归档（{$count} 个文件）：{$path}
notice-colproj-failed = .colproj 操作失败：{$err}
notice-html-saved = 已导出离线 HTML 验证报告：{$path}
notice-csv-saved = 已导出 CSV 数据：{$path}
notice-json-saved = 已导出 JSON 验证报告：{$path}
notice-ambient-applied = 已套用环境光建议亮度：{$nits} cd/m²

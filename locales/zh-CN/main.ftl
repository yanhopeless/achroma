# Achroma 中文工程化文案（严禁营销腔、拟人鼓励与中英混杂）

app-name = Achroma
app-version = Achroma v1.2.0 · Apache-2.0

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

# 顶栏与 4 档外观主题（绝不切页签突变）
theme-label = 外观主题
theme-system = 跟随系统
theme-light = 浅色
theme-dark = 深色
theme-neutral-gray = 中性暗灰
mode-neutral-gray = 中性暗灰
mode-auto-native = 跟随系统
mode-neutral-auto-active = 中性暗灰
locale-switch = EN / 中文
shell-inspector-toggle = 检查器
shell-menu-title = 主菜单
shell-shortcuts-hint = 快捷键：Mod+, 首选项 · Mod+H 预调 HUD · Mod+` 终端抽屉 · Alt+Mod+I 检查器
shell-collapse-nav = 折叠侧栏
action-dismiss = 关闭提示
action-reset-defaults = 恢复默认设置
action-browse = 选择路径
action-inspect = 检视
action-active = 当前

# KPI 摘要标签与向导阶段
kpi-gamut = 色域覆盖
kpi-space = 色彩空间
kpi-patches = 色块总数
kpi-progress = 扫描进度
kpi-file = 当前图像
kpi-resolution = 分辨率与位深
kpi-zoom = 缩放 / 内缩
kpi-outliers = 异常色块
display-target-preset = 校准预设
printer-color-space = 色彩空间
printer-instrument = 测色仪器
printer-patches = 色块数量
printer-illuminant = 观察光源
scanner-target-label = 色卡模板
spot-swatch-stage-title = 中性灰比色视窗
instruments-runtime-hint = 在外部独立 PTY 进程中调用 ArgyllCMS 命令行工具（AGPL-3.0 隔离运行）
wizard-stage-idle = 待命
wizard-stage-dispcal = 正在校准白点与灰阶 (dispcal)
wizard-stage-osd-confirm = 等待 OSD 硬件调校确认
wizard-stage-dispread = 正在采集特性化色块 (dispread)
wizard-stage-colprof = 正在构建 ICC 配置文件 (colprof)
wizard-stage-profcheck = 正在验证 ΔE2000 精度 (profcheck)
wizard-stage-deploying = 正在部署 ICC 至系统
wizard-stage-completed = 闭环校准已完成
wizard-stage-failed = 执行异常
wizard-step-1 = 1. 白点
wizard-step-2 = 2. OSD
wizard-step-3 = 3. 采样
wizard-step-4 = 4. 建档
wizard-step-5 = 5. 验证
display-section-advanced = 高级手动管线与 PTY 终端
spot-section-telemetry = 色度坐标与环境光参考

# 通用状态
status-no-instrument = 未检测到支持的测色仪器。通过 USB 连接仪器后点击「重新扫描」。
status-instrument-ready = {$model} · {$transport} · 就绪
status-argyll-missing = 未检测到 ArgyllCMS 3.0+。可一键下载官方 3.5.0 到应用目录，或手动指定路径。
status-argyll-legacy = 检测到系统 PATH 中的旧版 ArgyllCMS（{$version}）。建议安装独立 3.5.0 到应用目录，不覆盖系统包。
status-argyll-ready = ArgyllCMS {$version}
status-downloading = 正在后台下载并校验 ArgyllCMS 3.5.0…

# 显示器模块
display-title = 显示器校准与验证
display-subtab-calibrate = 校准与验证
display-subtab-uniformity = 均匀度测试
display-breadcrumb = 1. 设备与仪器  ›  2. 校准目标  ›  3. 硬件预调  ›  4. 特性化与验证
display-section-device = 目标显示器与测色仪器
display-section-target = 校准目标与精确数值参数
display-section-wizard = 一键全自动闭环校准
display-section-pipeline = 手动分步命令 (dispcal → dispread → colprof → profcheck)
display-section-cli = ArgyllCMS 命令行预览
display-section-verify = 校准验证报告 (ΔE2000)
display-section-history = 校准历史与稳定性趋势
display-section-terminal = 原始终端直通抽屉 (PTY 兜底)
display-select-monitor = 目标显示器
display-oled-on = OLED 防 ABL：开启 (10%)
display-oled-off = OLED 防 ABL：关闭
display-oled-sub = 10% 窗口面积与纯黑背景，避免 OLED 触发自动亮度限制 (ABL)
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = 印刷软打样 (D50 · 90 cd/m² · L*)
display-preset-native = 原生仅特性化
display-target-wp = 白点色温 (K)
display-target-xy = 自定义白点 CIE (x, y)
display-target-lum = 目标亮度 (cd/m²)
display-target-curve = 色调响应曲线
display-target-gamma = 自定义 Gamma
display-target-quality = 校准精度
display-quality-low = 快速 (-ql)
display-quality-medium = 标准 (-qm)
display-quality-high = 高精度 (-qh)
display-ccss-import = 导入 CCSS / CCMX 校正
display-ccss-clear = 清除光谱校正
display-ccmx-wizard = 生成 3×3 CCMX 矩阵
display-wizard-start = 启动一键闭环校准
display-wizard-osd-done = 完成 OSD 调校，继续自动测量
display-wizard-cancel = 取消自动向导
display-wizard-skip-osd = 跳过 OSD 调校（笔记本 / 无 OSD 面板）
display-wizard-auto-deploy = 验证通过后自动部署 ICC 并记录历史
display-step-dispcal = 1. 校准 (dispcal)
display-step-dispread = 2. 采样 (dispread)
display-step-colprof = 3. 建档 (colprof)
display-step-profcheck = 4. 验证 (profcheck)
display-step-stop = 停止当前任务
display-action-hud = 硬件预调 HUD
display-action-start = 开始测量
display-action-terminal = 终端抽屉
display-action-record-history = 记录本次快照
display-action-export-html = 导出 HTML 验收报告
display-action-export-csv = 导出历史 CSV
display-preflight-wayland = 当前为原生 Wayland 会话：支持 wp_color_manager_v1 直通色块与合成器 ICC 部署。
display-preflight-oled = OLED 面板：建议色块面积不超过 10% 并启用黑色背景，避免触发 ABL 亮度限制。
display-verify-line = ΔE2000 均值 {$mean} · 95% 分位 {$p95} · 最大 {$max}（{$patch}）· {$status}
display-history-summary = 共 {$count} 条校准记录 · 最新 {$cct} K · 均值 ΔE {$mean}
display-history-empty = 当前显示器暂无校准历史。点击「记录本次快照」写入本地账本。
verify-pass = 通过
verify-fail = 未通过

# 显示器均匀度测试 (ISO 12646)
uniformity-title = 显示器亮度与白点均匀度 (ISO 12646)
uniformity-grid-9 = 9 点 (3×3)
uniformity-grid-25 = 25 点 (5×5)
uniformity-measure-cell = 测量选中区域
uniformity-measure-demo = 填充全屏实测样本
uniformity-reset = 重置网格
uniformity-criterion = ISO 12646 判据：相对中心亮度偏差 ≤ 10% 且白点 ΔE2000 ≤ 3.0

# 原始 PTY 按键与样本回放
pty-key-space = 按键：Space
pty-key-continue = 按键：7（继续校准）
pty-key-esc = 按键：Esc
pty-replay-i1d = 回放 i1Display
pty-replay-i1p = 回放 i1Pro
pty-replay-spyder = 回放 Spyder
pty-replay-munki = 回放 ColorMunki

# 预调 HUD
hud-title = 硬件白点与亮度预调
hud-luminance = 实测亮度
hud-cct = 实测色温
hud-de = 白点色差 ΔE
hud-rgb-gain = RGB 通道偏差（调节显示器 OSD 增益）
hud-hint-cool = 白点偏冷（当前 {$current} K，目标 {$target} K）：调低显示器蓝色增益。
hud-hint-warm = 白点偏暖（当前 {$current} K，目标 {$target} K）：调高显示器蓝色增益。
hud-hint-ok = 白点与亮度已落入容差范围，可继续自动测量。

# 打印机模块
printer-title = 打印机特性化（.colproj）
printer-breadcrumb = 1. 生成色表  ›  2. 无色彩管理打印  ›  3. 条带扫描  ›  4. 生成配置
printer-resume-note = 打印色表后请静置干燥 12–24 小时。点击任意行可重新定位并重扫该行条带。
printer-section-chart = 色表拼版与无色彩管理打印
printer-section-workbench = 条带扫描工作台 (chartread -r)
printer-section-pipeline = 打印机闭环命令 (targen → printtarg → chartread → colprof)
printer-paper-size = 纸张尺寸
printer-fwa-toggle = 荧光增白剂补偿 (-f FWA)
printer-ink-limit = 总墨量上限 (CMYK)
printer-step-targen = 1. 生成色块 (targen)
printer-step-printtarg = 2. 拼版导出 (printtarg)
printer-step-chartread = 3. 扫条带 (chartread)
printer-step-colprof = 4. 生成 ICC (colprof)
printer-rescan-row-hint = 点击条带图任意行可直接重扫该行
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
scanner-breadcrumb = 1. 导入 16-bit 原图  ›  2. 四角定位与采样框  ›  3. scanin 与建档
scanner-section-target = 色卡模板与 16-bit 原图体检
scanner-section-canvas = 16-bit 视口与四角定位（中性围框）
scanner-mode-corners = 拖拽角点模式
scanner-mode-pan = 平移画布模式
scanner-action-import-tiff = 导入 16-bit TIFF 原图
scanner-action-import-ref = 选择色卡参考文件 (.txt/.cie)
scanner-action-reset-view = 重置视角与角点
scanner-step-scanin = 1. 提取采样 (scanin)
scanner-step-colprof = 2. 生成配置 (colprof)
scanner-zoom-in = 放大 +
scanner-zoom-out = 缩小 -
scanner-margin-down = 采样区 -5%
scanner-margin-up = 采样区 +5%
scanner-target-summary = {$label}（{$cht}） · 内缩比例 {$shrink}% · 缩放 {$zoom}% · {$file}（{$w}×{$h}，{$bits}-bit）
scanner-outliers-line = 方差 / 灰尘异常色块：{$list}
scanner-loupe-label = 2.5× 角点放大镜
scanner-input-ok = 16-bit 无压缩线性 TIFF，未检测到高光裁切或非预期 ICC。
scanner-clip-warning = 检测到 {$count} 个高光裁切像素（≥ 65500 / 65535），请降低扫描曝光。

# 点测与光谱
spot-title = 实时点测与光谱仪
spot-section-live = 实时读数与光谱功率分布 (380–730 nm)
spot-swatch-measured = 实测色
spot-swatch-reference = 基准色
spot-luminance = 亮度
spot-cct = 相关色温
spot-de = 色差 ΔE2000
spot-cri = 显色指数 (估算)
spot-ambient-advice = 环境光建议目标亮度
spot-apply-recommended = 套用至显示器目标亮度
spot-continuous = 连续测量模式
spot-no-ref = 未设色差基准
spot-de-ref = 相对基准 ΔE2000：{$de}
spot-mode-ambient = 环境光模式 (-a)
spot-mode-emissive = 显示发光模式 (-yl)
spot-action-measure = 触发单次测量
spot-action-set-ref = 设为色差基准
spot-action-run-live = 启动实机 spotread

# ICC 配置文件、双对比与 3D LUT (.cube)
profiles-title = ICC 配置文件与 3D LUT
profiles-subtab-inspector = ICC 检视与双对比
profiles-subtab-lut3d = 3D LUT (.cube) 导出
profiles-section-dirs = 系统与本地 ICC 配置文件
profiles-section-inspector = 配置文件详细检视 (moxcms + vcgt/MHC2)
profiles-section-gamut = 双 ICC 色域叠加对比
profiles-section-deploy = 系统与 Wayland 合成器配置部署
profiles-section-lut3d = 3D LUT (.cube) 调色与播放查找表生成
profiles-lut-source = 源色彩空间
profiles-lut-grid = 3D 网格精度
profiles-lut-intent = 渲染意图
profiles-lut-export = 导出 .cube 3D LUT
profiles-lut-note = 兼容 DaVinci Resolve / madVR / OBS / ReShade。优先调用 ArgyllCMS collink，未安装时自动以纯 Rust moxcms 计算导出。
profiles-action-import = 导入主 .icc / .icm
profiles-action-import-compare = 导入第 2 份对照 ICC
profiles-action-compare-p3 = 对照：内置 Display P3
profiles-action-compare-srgb = 对照：内置 sRGB
profiles-action-clear-compare = 清除对照
profiles-deploy-action = 部署至当前输出
profiles-deploy-apply-cmd = 部署命令
profiles-deploy-bypass = 校准前直通命令
profiles-empty = 在 {$dir} 中未找到 .icc / .icm 文件（已加载内置 sRGB / P3 基准供检视）
profiles-found = 已发现 {$count} 个系统配置文件，点击下方条目查看 Tag 与 VCGT 曲线
profiles-meta-line = 类型：{$class} · 空间：{$space} · 体积：{$size} B · VCGT：{$vcgt} · MHC2：{$mhc2}

# 仪器、内核与无线色块端
instruments-title = 仪器驱动、内核与无线色块端
instruments-section-runtime = ArgyllCMS 3.5+ 执行内核
instruments-section-usb = USB 硬件与权限探测
instruments-section-wireless = 局域网无线色块端（手机 / 电视 / 外接浏览器）
instruments-section-receiver = 无线色块全屏接收模式（作为被测屏幕）
instruments-action-download = 下载官方 ArgyllCMS 3.5.0
instruments-action-import-archive = 导入离线 .tgz / .zip
instruments-usb-empty = 当前未在系统 USB 总线中发现已支持的测色仪 VID/PID。
instruments-manifest-line = 官方 {$version} 归档：{$url}
instruments-manifest-none = 当前目标平台暂无预编译归档清单（可安装系统包或导入本地编译目录）。
wireless-start = 启动局域网色块服务
wireless-stop = 停止色块服务
wireless-stopped = 未启动。启动后手机或电视浏览器扫码即可作为全屏 OLED 色块端。
wireless-running = 监听地址：{$url} · 窗口比例：{$scale}% · 序号 #{$seq}
wireless-patch-white = 推送白场 (100%)
wireless-patch-gray = 推送 50% 中灰
wireless-patch-red = 推送纯红基色
wireless-receiver-enter = 进入全屏色块接收模式
wireless-receiver-exit = 退出全屏色块模式
wireless-receiver-hint = 输入桌面端监听地址（如 http://192.x.x.x:端口），点击进入全屏无色偏 OLED 接收模式。

# 原生 Wayland 色彩管理与测试块
wayland-section-title = 原生 Wayland 色彩管线 (wp_color_manager_v1)
wayland-status-cm = 已连接 {$compositor} · wp_color_manager_v1 v{$ver} · {$depth} · 直通色块就绪
wayland-status-basic = 已连接 {$compositor} · 合成器 / colord ICC 管线（未广播 wp_color_manager_v1）
wayland-status-inactive = 当前非 Wayland 会话（在原生 Wayland 会话下自动启用 wp_color_manager_v1 与 10-bit SHM 色块）
wayland-dweb-title = ArgyllCMS Wayland 原生色块桥接 (-dweb)
wayland-dweb-sub = 启动 dispcal/dispread 时自动拉起 10-bit 原生 Wayland 直通色块，绕过 XWayland 与浏览器转换
wayland-patch-open = 打开原生 Wayland 测试色块
wayland-patch-close = 关闭 Wayland 色块
wayland-patch-fullscreen = 全屏目标输出
wayland-patch-windowed = 窗口模式

# 偏好设置与持久化
settings-title = 偏好设置
settings-tab-general = 通用与外观
settings-tab-targets = 默认校准参数
settings-tab-runtime = Argyll 与路径
settings-tab-about = 关于 Achroma
settings-section-general = 外观主题、语言与持久化配置 (config.toml)
settings-neutral-lock-sub = 仅在手动选为「中性暗灰」时整窗启用零色偏暗灰，切换页签不再突变
settings-vcgt-guard = 托盘 VCGT 守护（防游戏/唤醒重置 Gamma LUT）
settings-argyll-path = 自定义 ArgyllCMS bin 目录
settings-jobs-path = 校准会话工作目录 (jobs)
settings-dweb-port = Wayland -dweb 桥接端口
settings-about-body = Achroma v1.2.0（Apache-2.0）采用纯 Rust 色彩科学核心 + 五端真原生系统外壳（Linux、macOS、Windows、Android、iOS）。桌面 Standard 发行包内聚合官方 ArgyllCMS 3.5.0 独立外部进程（AGPL-3.0 协议，源码与授权见内置 License.txt）。

# 托盘与操作按钮
tray-vcgt-active = VCGT 守护：保持加载
tray-vcgt-paused = VCGT 守护：已暂停

dialog-cancel = 取消
dialog-install = 安装配置文件
action-rescan = 重新扫描
action-close = 关闭

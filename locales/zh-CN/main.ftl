# Achroma 中文工程化文案（严禁营销腔与拟人鼓励）

app-name = Achroma

nav-display = 显示器
nav-printer = 打印机
nav-scanner = 扫描仪
nav-spot = 点测与光谱
nav-profiles = 配置文件
nav-instruments = 仪器与内核
nav-settings = 设置

mode-neutral-gray = 中性灰模式
mode-system-theme = 系统外观
locale-switch = EN / 中文

status-no-instrument = 未检测到支持的测色仪器。通过 USB 连接仪器后点击「重新扫描」。
status-instrument-ready = {$model} · {$transport} · 就绪
status-argyll-missing = 未检测到 ArgyllCMS 3.0+。可一键下载官方 3.5.x 到应用目录，或手动指定路径。
status-argyll-legacy = 检测到系统 PATH 中的旧版 ArgyllCMS（{$version}）。建议安装独立 3.5.x 到应用目录，不覆盖系统包。
status-argyll-ready = ArgyllCMS {$version}

display-title = 显示器校准与验证
display-section-device = 目标显示器与测色仪器
display-section-target = 校准目标
display-section-cli = ArgyllCMS 命令行预览
display-preset-srgb = sRGB (D65 · 120 cd/m² · 2.2)
display-preset-p3 = Display P3 (D65 · 120 cd/m²)
display-preset-softproof = 印刷软打样 (D50 · 90 cd/m² · L*)
display-preset-native = 原生仅特性化
display-action-hud = 打开硬件预调 HUD
display-action-start = 开始测量
display-action-verify = 仅验证
display-preflight-wayland = 当前为 Wayland 会话：支持经合成器色彩管理协议验证与安装 ICC；完整 VCGT 校准需切换 X11 会话。
display-preflight-oled = OLED 面板：建议色块面积不超过 10% 并启用黑色背景，避免触发 ABL 亮度限制。

hud-title = 硬件白点与亮度预调
hud-hint-cool = 白点偏冷（当前 {$current} K，目标 {$target} K）：调低显示器蓝色增益。
hud-hint-warm = 白点偏暖（当前 {$current} K，目标 {$target} K）：调高显示器蓝色增益。
hud-hint-ok = 白点与亮度已落入容差范围，可继续自动测量。

printer-title = 打印机特性化（.colproj）
printer-resume-note = 打印色表后请静置干燥 12–24 小时。工程自动保存为 .colproj 归档，可随时跨天或转入 Android 端继续扫条带。
printer-strip-error = 行 {$row}（{$index} / {$total}）读数异常：滑动速度过快。将仪器放回行首，匀速重扫当前行。

scanner-title = 扫描仪与翻拍色卡特性化
scanner-clip-warning = 输入图像存在高光裁切（{$count} 个白块像素值 ≥ 65500 / 65535）。请降低扫描曝光后重新导入。
scanner-input-ok = 16-bit 无压缩线性 TIFF，未检测到高光裁切或非预期 ICC。

spot-title = 实时点测与光谱仪
spot-action-measure = 触发单次测量
spot-action-white-tile = 校准白板

profiles-title = ICC 配置文件与色域对比
instruments-title = 仪器驱动与 ArgyllCMS 内核
settings-title = 偏好设置

dialog-cancel = 取消
dialog-install = 安装配置文件
action-rescan = 重新扫描
action-close = 关闭

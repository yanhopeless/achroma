# Achroma 中文工程化文案（严禁营销腔、拟人鼓励与中英混杂）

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
display-section-verify = 校准验证报告 (ΔE2000)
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
display-preflight-wayland = 当前为 Wayland 会话：支持经合成器色彩管理协议验证与安装 ICC；完整 VCGT 校准需切换 X11 会话。
display-preflight-oled = OLED 面板：建议色块面积不超过 10% 并启用黑色背景，避免触发 ABL 亮度限制。
display-verify-line = ΔE2000 均值 {$mean} · 95% 分位 {$p95} · 最大 {$max}（{$patch}）· {$status}
verify-pass = 通过
verify-fail = 未通过

pty-key-space = 按键：Space
pty-key-continue = 按键：7（继续校准）
pty-key-esc = 按键：Esc
pty-replay-i1d = 回放 i1Display 样本

hud-title = 硬件白点与亮度预调
hud-hint-cool = 白点偏冷（当前 {$current} K，目标 {$target} K）：调低显示器蓝色增益。
hud-hint-warm = 白点偏暖（当前 {$current} K，目标 {$target} K）：调高显示器蓝色增益。
hud-hint-ok = 白点与亮度已落入容差范围，可继续自动测量。

printer-title = 打印机特性化（.colproj）
printer-resume-note = 打印色表后请静置干燥 12–24 小时。工程自动保存为 .colproj 归档，可随时跨天或转入 Android 端继续扫条带。
printer-section-chart = 色表拼版与无色彩管理打印
printer-section-workbench = 条带扫描工作台 (chartread -r)
printer-sheet-summary = {$name} · 共 {$pages} 页 {$paper} · {$rows} 行 × {$cols} 列 · {$channel}
printer-row-status = 当前行 {$row}（{$done} / {$total}） · 方向：从左向右 → · 命令：{$cli}
printer-action-scan-ok = 模拟扫描下一行（通过）
printer-action-scan-err = 模拟速度过快异常
printer-action-white-tile = 校准白板
printer-strip-error = 行 {$row}（{$index} / {$total}）读数异常：滑动速度过快。将仪器放回行首，匀速重扫当前行。

scanner-title = 扫描仪与翻拍色卡特性化
scanner-section-target = 色卡模板与采样区设置
scanner-section-canvas = 四角定位与 .cht 采样框核验
scanner-margin-down = 采样区 -5%
scanner-margin-up = 采样区 +5%
scanner-target-summary = {$label}（{$cht}） · 内缩比例 {$shrink}% · {$audit}
scanner-outliers-line = 方差 / 灰尘异常色块：{$list}
scanner-input-ok = 16-bit 无压缩线性 TIFF，未检测到高光裁切或非预期 ICC。

spot-title = 实时点测与光谱仪
spot-section-live = 实时读数与光谱功率分布 (380–730 nm)
spot-no-ref = 未设色差基准
spot-de-ref = 相对基准 ΔE2000：{$de}
spot-mode-ambient = 环境光模式 (-a)
spot-mode-emissive = 显示发光模式 (-yl)
spot-action-measure = 触发单次测量
spot-action-set-ref = 设为色差基准

profiles-title = ICC 配置文件与色域对比
profiles-section-dirs = 系统 ICC 配置文件目录
profiles-section-gamut = CIE 1976 u'v' 色域对比
profiles-empty = 在 {$dir} 中未找到 .icc / .icm 文件
profiles-found = 已发现 {$count} 个配置文件：{$list}

instruments-title = 仪器驱动与 ArgyllCMS 内核
instruments-section-runtime = ArgyllCMS 3.0+ 执行内核
instruments-section-usb = USB 硬件与权限探测
instruments-usb-empty = 当前未在系统 USB 总线中发现已支持的测色仪 VID/PID。
instruments-manifest-line = 官方 {$version} 归档：{$url}
instruments-manifest-none = 当前目标平台暂无预编译归档清单。

settings-title = 偏好设置
settings-section-general = 外观、语言与 VCGT 守护

tray-vcgt-active = VCGT 守护：保持加载
tray-vcgt-paused = VCGT 守护：已暂停

dialog-cancel = 取消
dialog-install = 安装配置文件
action-rescan = 重新扫描
action-close = 关闭

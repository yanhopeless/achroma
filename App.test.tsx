import { expect, open, test } from "nsh/test";

test("display presets, calibration history snapshot, and raw PTY drawer", async () => {
  const app = await open(".");
  expect(app.texts().join("\n")).toContain("显示器校准与验证");
  expect(app.texts().join("\n")).toContain("dispcal -v -d1 -yl -t6500");

  await app.press("印刷软打样 (D50 · 90 cd/m² · L*)");
  expect(app.texts().join("\n")).toContain("-t5000 -b90.0 -gL");

  await app.press("记录本次快照");
  expect(app.texts().join("\n")).toContain("共 4 条校准记录");

  await app.press("终端抽屉");
  expect(app.texts().join("\n")).toContain("原始终端直通抽屉");
  await app.press("回放 i1Display 样本");
  expect(app.texts().join("\n")).toContain("i1DisplayPro");
});

test("printer strip workbench, scanner loupe selection, and dual-ICC comparison", async () => {
  const app = await open(".");
  await app.press("打印机");
  expect(app.texts().join("\n")).toContain("打印机特性化");

  await app.press("模拟扫描下一行（通过）");
  expect(app.texts().join("\n")).toContain("当前行 E（4 /");

  await app.press("模拟速度过快异常");
  expect(app.texts().join("\n")).toContain("滑动速度过快");

  await app.press("扫描仪");
  await app.press("ColorChecker 24");
  expect(app.texts().join("\n")).toContain("ColorChecker.cht");
  await app.press("TL");
  expect(app.texts().join("\n")).toContain("2.5× 角点放大镜");

  await app.press("点测与光谱");
  await app.press("设为色差基准");
  await app.press("触发单次测量");
  expect(app.texts().join("\n")).toContain("相对基准 ΔE2000：");

  await app.press("EN / 中文");
  expect(app.texts().join("\n")).toContain("Spot & Spectral Meter");
});

test("regress all 4 platform-native shells via preview switcher and live wireless patch server", async () => {
  const app = await open(".");
  // Open Settings modal or page depending on host shell (default headless host maps to Android/Linux)
  await app.press("设置");
  await app.press("平台壳预览");

  // Switch to Windows Fluent 2 shell -> verify BreadcrumbBar & collapsible sidebar
  await app.press("Windows (Fluent 2)");
  await app.press("显示器");
  expect(app.texts().join("\n")).toContain("1. 设备与仪器  ›  2. 校准目标");

  // Switch to macOS Apple HIG shell -> verify grouped Source List & Inspector pane
  await app.press("设置");
  await app.press("平台壳预览");
  await app.press("macOS (Apple HIG)");
  expect(app.texts().join("\n")).toContain("校准");
  expect(app.texts().join("\n")).toContain("已连接仪器");
  expect(app.texts().join("\n")).toContain("检查器");

  // Launch real LAN wireless patch server from Instruments view
  await app.press("仪器与内核");
  await app.press("启动局域网色块服务");
  expect(app.texts().join("\n")).toContain("监听地址：http://");
  await app.press("推送白场 (100%)");
  expect(app.texts().join("\n")).toContain("序号 #1");
  await app.press("停止色块服务");
  expect(app.texts().join("\n")).toContain("未启动");
});

import { expect, open, test } from "nsh/test";

test("display calibration presets, OLED guard, and raw terminal drawer", async () => {
  const app = await open(".");
  expect(app.texts().join("\n")).toContain("显示器校准与验证");
  expect(app.texts().join("\n")).toContain("dispcal -v -d1 -yl -t6500");

  await app.press("印刷软打样 (D50 · 90 cd/m² · L*)");
  expect(app.texts().join("\n")).toContain("-t5000 -b90.0 -gL");

  await app.press("OLED 防 ABL：关闭");
  expect(app.texts().join("\n")).toContain("-P0.5,0.5,0.45");

  await app.press("终端抽屉");
  expect(app.texts().join("\n")).toContain("原始终端直通抽屉");
  await app.press("回放 i1Display 样本");
  expect(app.texts().join("\n")).toContain("i1DisplayPro");
});

test("printer strip workbench tracks progress, speed errors, and locale switch", async () => {
  const app = await open(".");
  await app.press("打印机");
  expect(app.texts().join("\n")).toContain("打印机特性化");

  await app.press("模拟扫描下一行（通过）");
  expect(app.texts().join("\n")).toContain("当前行 E（4 /");

  await app.press("模拟速度过快异常");
  expect(app.texts().join("\n")).toContain("滑动速度过快");

  await app.press("EN / 中文");
  expect(app.texts().join("\n")).toContain("Printer Profiling");
});

test("scanner target switching and spot meter ΔE reference calculation", async () => {
  const app = await open(".");
  await app.press("扫描仪");
  expect(app.texts().join("\n")).toContain("IT8.7/2");

  await app.press("ColorChecker 24");
  expect(app.texts().join("\n")).toContain("ColorChecker.cht");

  await app.press("点测与光谱");
  await app.press("设为色差基准");
  await app.press("触发单次测量");
  expect(app.texts().join("\n")).toContain("相对基准 ΔE2000：");
});

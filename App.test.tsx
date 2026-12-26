import { expect, open, test } from "nsh/test";

test("switches display presets and updates live ArgyllCMS CLI preview", async () => {
  const app = await open(".");
  expect(app.texts().join("\n")).toContain("显示器校准与验证");
  expect(app.texts().join("\n")).toContain("dispcal -v -d1 -yl -t6500");

  await app.press("印刷软打样 (D50 · 90 cd/m² · L*)");
  expect(app.texts().join("\n")).toContain("-t5000 -b90.0 -gL");
});

test("navigates across modules and toggles zh-CN / en-US locale", async () => {
  const app = await open(".");
  await app.press("打印机");
  expect(app.texts().join("\n")).toContain("打印机特性化");

  await app.press("EN / 中文");
  expect(app.texts().join("\n")).toContain("Printer Profiling");
});

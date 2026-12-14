import { expect, open, test } from "nsh/test";

const options = { width: 720, height: 850, colorScheme: "light" } as const;

test("host colors, radius, and selection reset without replacing a mounted card", async () => {
  const app = await open("./controls.fixture.tsx", options);
  const ink = () => app.spanStyle("text:Online").color;
  const initial = ink();
  expect(app.viewStyle("id:card")?.backgroundColor).toBe(app.viewStyle("id:host")?.backgroundColor);
  expect(app.shows("text:LG corner")).toBe(true);
  await app.press("id:configure");
  await app.waitFor("text:XL corner");
  expect(app.shows("text:Input selection")).toBe(true);
  expect(ink()).not.toBe(initial);
  await app.press("id:reset");
  await app.waitFor("text:LG corner");
  expect(app.shows("text:Accent selection")).toBe(true);
  expect(ink()).toBe(initial);
});

test("a control supplies its reactive foreground, icons can override size and tint independently", async () => {
  const app = await open("./controls.fixture.tsx", options);
  await app.waitFor("text:Inter / JetBrains Mono");
  expect(app.layout("id:small")?.width).toBe(12);
  expect(app.layout("id:tinted")?.width).toBe(12);
  expect(app.layout("id:large")?.width).toBe(18);
  expect(app.layout("id:check")?.width).toBe(16);
  expect(app.accessibility("id:status")?.label).toBe("Activity");
  expect(app.layout("id:status")?.height).toBe(22);
  expect(app.shows("text:text-primary-foreground")).toBe(true);
  await app.press("id:select");
  await app.waitFor("text:text-accent-foreground");
  expect(app.accessibility("id:wide")?.checked).toBe("true");
  await app.press("id:wide");
  await app.waitFor("text:text-primary-foreground");
});

test("progress skips nonfinite and nonpositive segments and updates to an empty rail", async () => {
  const app = await open("./controls.fixture.tsx", options);
  expect(app.layout("id:runs-success")?.width).toBe(150);
  expect(app.layout("id:runs-warning")?.width).toBe(50);
  expect(app.layout("id:runs-danger")).toBeNull();
  expect(app.accessibility("id:meter")?.label).toBe("Capacity");
  await app.press("id:clear");
  await app.waitFor("id:runs-success", { state: "gone" });
  expect(app.layout("id:runs-warning")).toBeNull();
});

test("setUiStrings reactively syncs locale signal changes to native UiStrings, Spinner, and loading Button after mount", async () => {
  const app = await open("./controls.fixture.tsx", { width: 720, height: 960, colorScheme: "light" });
  expect(app.accessibility("id:native-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("Loading");
  await app.press("id:toggle-locale");
  await app.waitFor("text:Switch to en");
  expect(app.accessibility("id:native-spinner")?.label).toBe("加载中");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("加载中");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("加载中");
  await app.press("id:toggle-locale");
  await app.waitFor("text:Switch to zh");
  expect(app.accessibility("id:native-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("Loading");
});

import { expect, open, test } from "nsh/test";
import { iconNames } from "nsh-design/icons";

const desktop = { width: 1200, height: 900, colorScheme: "light" } as const;

test("editing a field invalidates a saved preview and the dialog reflects the current role", async () => {
  const app = await open("./App.tsx", desktop);
  await app.press("id:save");
  await app.waitFor("text:Saved");
  await app.press("id:role");
  await app.press("role:option[Viewer]");
  await app.waitFor("text:Save");
  await app.press("id:invite");
  await app.waitFor("id:confirm");
  expect(app.accessibility("id:invite-dialog")?.name).toBe("Invite a teammate");
  expect(app.shows("text:Northstar · Viewer. This preview sends no invitation.")).toBe(true);
  await app.press("id:confirm");
  await app.waitFor("text:Preview confirmed");
  await app.press("id:reset");
  await app.waitFor("id:role >> text:Editor");
});

test("switch, checkbox, radio and progress expose the same state as the preview", async () => {
  const app = await open("./App.tsx", desktop);
  expect(app.accessibility("id:sync")?.checked).toBe("true");
  await app.press("id:sync");
  await app.press("id:alerts");
  await app.press("id:beta");
  expect(app.accessibility("id:sync")?.checked).toBe("false");
  expect(app.accessibility("id:alerts")?.checked).toBe("true");
  expect(app.accessibility("id:stable")?.checked).toBe("false");
  expect(app.accessibility("id:beta")?.checked).toBe("true");
  await app.press("id:more");
  await app.press("id:more");
  await app.waitFor("text:100%");
  expect(app.accessibility("id:more")?.disabled).toBe(true);
  await app.press("id:less");
  await app.waitFor("text:80%");
});

test("switching themes keeps the open source snippet and the current selection", async () => {
  const app = await open("./App.tsx", desktop);
  const control = "id:code-mouse-pointer-click";
  const color = () => app.viewStyle("id:save")?.backgroundColor;
  const initial = color();
  expect(Boolean(initial)).toBe(true);
  await app.press("id:favorite");
  await app.press(control);
  await app.waitFor("label:Copy TSX");
  await app.press("id:theme");
  await app.press("role:option[Blueprint]");
  await app.waitFor("id:theme >> text:Blueprint");
  await app.wait(240);
  const blue = color();
  expect(blue).not.toBe(initial);
  await app.press("id:scheme");
  await app.wait(240);
  expect(color()).not.toBe(blue);
  expect(app.accessibility("id:scheme")?.label).toBe("Light mode");
  expect(app.accessibility("id:favorite")?.selected).toBe(true);
  expect(app.accessibility(control)?.expanded).toBe(true);
  await app.press(control);
  await app.waitFor("label:Copy TSX", { state: "gone" });
});

test("icon search, sizing, snippet and empty-state reset use the same catalog", async () => {
  const app = await open("./App.tsx", { width: 390, height: 900 });
  await app.press("id:page-Icons");
  const icons = iconNames();
  expect(new Set(icons).size).toBe(icons.length);
  expect(icons).toContain("file-diff");
  await app.type("id:query", "File diff");
  expect(app.shows("id:icon-activity")).toBe(false);
  await app.press("id:icon-file-diff");
  await app.press("id:size-32");
  expect(app.layout("id:chosen")?.width).toBe(32);
  expect(app.shows('text:<Icon name="file-diff" size={32} />')).toBe(true);
  await app.type("id:query", "zzz");
  await app.waitFor("text:No matching icons");
  await app.press("id:clear");
  await app.waitFor("id:icon-activity");
  expect(app.accessibility("id:icon-file-diff")?.selected).toBe(true);
});

test("typography retains CJK fallbacks and separates prose from code", async () => {
  const app = await open("./App.tsx", desktop);
  await app.press("id:page-Typography");
  await app.waitFor("id:heading");
  expect(app.spanStyle("text:The shape of a good idea.")?.fontFamily).toContain("Inter");
  expect(app.spanStyle("text:審閱變更，確認後再開始建置。")?.fontFamily).toContain("PingFang");
  expect(app.spanStyle("id:mono >> text:const scale = 1.25")?.fontFamily).toContain("JetBrains Mono");
});

for (const width of [320, 390, 760, 1260]) {
  test("navigation and controls stay inside the " + width + " pt window", async () => {
    const app = await open("./App.tsx", { width, height: 940 });
    const box = (name: string) => app.layout("id:" + name)!;
    await app.waitFor("id:save");
    for (const id of ["brand", "theme", "scheme", "page-Typography", "favorite", "role"]) {
      const bounds = box(id);
      expect(bounds.width > 0 && bounds.x >= 0 && bounds.x + bounds.width <= width).toBe(true);
    }
    expect(box("brand").x + box("brand").width + 6 <= box("theme").x).toBe(true);
    if (width >= 760) expect(box("name").x > box("favorite").x).toBe(true);
    else expect(box("name").y > box("favorite").y).toBe(true);
  });
}

test("the gallery reads in Chinese for a Chinese reader and in English for others", async () => {
  const han = /\p{Script=Han}/u;
  const zh = await open("./App.tsx", { ...desktop, locale: "zh-Hans" });
  for (const text of ["组件", "图标", "文字", "玻璃", "保存", "编辑者"]) expect(zh.texts()).toContain(text);
  await zh.press("id:invite");
  await zh.waitFor("text:Northstar · 编辑者。预览不会真的发出邀请。");
  const en = await open("./App.tsx", { ...desktop, locale: "ja-JP" });
  for (const page of ["Components", "Icons", "Glass"]) {
    await en.press("id:page-" + page);
    expect([page, en.texts().filter((text) => han.test(text))]).toEqual([page, []]);
  }
});

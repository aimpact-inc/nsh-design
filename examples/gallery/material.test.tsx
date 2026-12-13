import { expect, open, test } from "nsh/test";
import { canRefract, liquidGlassTokens } from "nsh-design/liquid";
import { glassMaterial, glassTokens, mergeTokens } from "nsh-design/themes";

test("material policy keeps native glass, background blur and opaque fallbacks separate", () => {
  const phone = { name: "android", version: "31", idiom: "phone" } as const;
  for (const version of ["24", "30", "unknown"]) {
    expect(glassMaterial({ ...phone, version }, 12)).toBe("solid");
  }
  for (const version of ["31", "32", "33", "36"]) {
    expect(glassMaterial({ ...phone, version }, 12)).toBe("blur");
  }
  for (const name of ["ios", "macos"] as const) {
    expect(glassMaterial({ ...phone, name, version: "26.1" }, 12)).toBe("native");
    expect(glassMaterial({ ...phone, name, version: "18.0" }, 12)).toBe("blur");
    expect(glassMaterial({ ...phone, name, version: "26.1" }, 0)).toBe("solid");
  }
  for (const blur of [0, -1, NaN, Infinity, "invalid"]) expect(glassMaterial(phone, blur)).toBe("solid");
  expect(glassMaterial({ ...phone, name: "web" }, 12)).toBe("blur");
  expect(glassMaterial({ ...phone, name: "linux" }, 12)).toBe("solid");
  expect(glassMaterial({ ...phone, name: "unknown" }, 12)).toBe("solid");
  expect(glassMaterial({ ...phone, idiom: "terminal" }, 12)).toBe("solid");
});

test("the lens requires a supported backdrop reader and keeps native Apple materials", () => {
  const phone = { name: "android", version: "29", idiom: "phone" } as const;
  for (const version of ["26", "28", "unknown"]) expect(canRefract({ ...phone, version }, true)).toBe(false);
  for (const version of ["29", "30", "31", "36"]) expect(canRefract({ ...phone, version }, true)).toBe(true);
  for (const name of ["web", "linux", "windows"]) {
    expect(canRefract({ ...phone, name }, true)).toBe(true);
    expect(canRefract({ ...phone, name }, false)).toBe(false);
  }
  for (const name of ["ios", "macos", "other"]) {
    for (const version of ["18.0", "26.1"]) expect(canRefract({ ...phone, name, version }, true)).toBe(false);
  }
  expect(canRefract(phone, false)).toBe(false);
  expect(canRefract({ ...phone, idiom: "terminal" }, true)).toBe(false);
});

test("a brand can tune the optional lens without enabling it in the original preset", () => {
  const custom = mergeTokens(liquidGlassTokens, {
    theme: { "glass-depth": "7px", "glass-index": 1.33, "glass-rim": "2px", "glass-sheen": 0.2 },
    dark: { "glass-depth": 0 },
  });
  expect(mergeTokens(glassTokens).theme?.["glass-depth"]).toBe(undefined);
  expect(custom.theme?.["glass-depth"]).toBe("7px");
  expect(custom.theme?.["glass-blur"]).toBe(glassTokens.theme["glass-blur"]);
  expect(custom.dark?.["glass-depth"]).toBe(0);
  expect(liquidGlassTokens.theme["glass-depth"]).toBe("13px");
});

test("selection, zero depth and reduced transparency take precedence over a live lens", async () => {
  const app = await open("./lens.fixture.tsx", { width: 390, height: 780, colorScheme: "light" });
  const action = "id:action";
  const initial = app.layout(action);
  const ordinary = app.viewStyle("id:select")?.backgroundColor;
  await app.waitUntil(() => app.shows("text:Refracting") || app.shows("text:Unavailable"));
  const live = app.shows("text:Refracting");
  if (live) {
    expect(app.spanStyle("id:action >> text:Add").color).toBe("#082c35ff");
    expect(Boolean(app.viewStyle(action)?.backgroundColor)).toBe(false);
  }
  await app.press(action);
  await app.press("id:select");
  await app.waitUntil(() => !app.shows("text:Refracting"));
  expect(app.accessibility(action)?.selected).toBe(true);
  await app.press("id:select");
  if (live) await app.waitFor("text:Refracting");
  await app.press("id:flat");
  await app.waitUntil(() => !app.shows("text:Refracting"));
  for (const id of ["solid", "missing"]) {
    await app.press("id:reset");
    if (live) await app.waitFor("text:Refracting");
    await app.press("id:" + id);
    await app.waitUntil(() => !app.shows("text:Refracting"));
    expect(app.viewStyle(action)?.backgroundColor).toBe("#ffffffff");
    expect(app.spanStyle("id:action >> text:Add").color).toBe("#1f1f1fff");
    expect(app.viewStyle("id:select")?.backgroundColor).toBe(ordinary);
    expect(app.layout(action)).toEqual(initial);
    await app.press(action);
  }
  await app.waitFor("text:Presses 3");
});

test("host tokens override glass colors and can remove all backdrop work while keeping the preset", async () => {
  const app = await open("./brand.fixture.tsx", { width: 640, height: 980, colorScheme: "light" });
  expect(app.shows("id:float >> text:solid")).toBe(true);
  await app.press("id:tinted");
  await app.wait(240);
  if (app.shows("id:float >> text:blur")) {
    expect(app.viewStyle("id:float")?.backgroundColor).toBe("#bceeebb0");
    expect(app.spanStyle("id:float >> text:blur").color).toBe("#082c35ff");
  }
  await app.press("id:opaque");
  await app.wait(240);
  expect(app.shows("id:float >> text:solid")).toBe(true);
  expect(app.viewStyle("id:float")?.backgroundColor).toBe("#ffffffff");
  expect(app.spanStyle("id:float >> text:solid").color).toBe("#1f1f1fff");
});

for (const width of [320, 1100]) {
  test("a floating action keeps its role and state while the host changes material and brand at " + width, async () => {
    const app = await open("./App.tsx", { width, height: 900, colorScheme: "light" });
    await app.press("id:page-Glass");
    const button = "id:float";
    const fill = () => app.viewStyle(button)?.backgroundColor;
    const original = fill();
    expect(app.accessibility(button)?.role).toBe("button");
    expect(app.accessibility("id:glass")?.checked).toBe("true");
    if (app.shows("text:Backdrop blur")) expect(original).toBe("#ffffff9e");
    await app.press(button);
    await app.waitFor("text:Scene 2 of 5");
    await app.press("id:glass");
    await app.waitFor("text:Solid surface");
    await app.wait(180);
    expect(fill()).toBe("#ffffffff");
    await app.press("id:theme");
    await app.press("role:option[Grove]");
    await app.waitFor("id:theme >> text:Grove");
    expect(app.accessibility("id:glass")?.checked).toBe("false");
    expect(app.shows("text:Scene 2 of 5")).toBe(true);
    await app.press("id:glass");
    await app.wait(180);
    expect(fill()).toBe(original);
    expect(app.spanStyle("id:float >> text:Change scene").color).toBe("#152e25ff");
    await app.press(button);
    await app.waitFor("text:Scene 3 of 5");
    if (!app.accessibility("id:refraction")?.disabled) {
      const before = app.layout(button);
      await app.press("id:refraction");
      await app.waitFor("text:Lens refraction");
      await app.drag("label:Lens depth", { x: 800, y: 0 });
      await app.waitFor("text:24 pt");
      await app.press("id:glass");
      await app.waitFor("text:Solid surface");
      expect(app.shows("id:depth")).toBe(false);
      await app.press("id:glass");
      await app.waitFor("text:24 pt");
      expect(app.layout(button)).toEqual(before);
      await app.press(button);
      await app.waitFor("text:Scene 4 of 5");
    }
  });
}

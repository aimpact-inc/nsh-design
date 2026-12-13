import { expect, open, test } from "nsh/test";
import { designTheme, mergeTokens } from "nsh-design/themes";
import { grove } from "./brands.ts";

test("token maps compose without mutating the preset, input, or any other app", () => {
  const original = designTheme("studio");
  const shared = Object.freeze({ primary: "#3a5945", radius: "4px", "host-emphasis": "var(--primary)" });
  const merged = designTheme("studio", { theme: shared }, { dark: { primary: "#aaffaa" } });
  expect(merged.cssVars.theme?.primary).toBe(shared.primary);
  expect(merged.cssVars.light?.primary).toBe(undefined);
  expect(merged.cssVars.dark?.primary).toBe("#aaffaa");
  expect(merged.cssVars.theme?.radius).toBe("4px");
  expect(merged.cssVars.light?.background).toBe(original.cssVars.light?.background);
  expect(merged.cssVars.light?.ring).toBe("var(--primary)");
  merged.cssVars.light!.muted = "#aaaabb";
  expect(designTheme("studio")).toEqual(original);
  const plain = mergeTokens({ light: { "app-only": "#efefef" } }, { dark: { "app-only": "#212121" } });
  expect(plain.light).toEqual({ "app-only": "#efefef" });
  expect(plain.dark).toEqual({ "app-only": "#212121" });
  expect(plain.theme).toEqual({});
});

for (const scheme of ["light", "dark"] as const) {
  test("the host switches fonts, surfaces and radius on the same mounted controls in " + scheme, async () => {
    const app = await open("./brand.fixture.tsx", { colorScheme: scheme, width: 600, height: 800 });
    const face = (text: string) => app.spanStyle("text:" + text).fontFamily;
    const primary = () => app.viewStyle("id:official")?.backgroundColor;
    const original = primary();
    await app.type("id:field", "Draft");
    await app.press("id:custom");
    await app.waitFor("text:Curve 8");
    expect(primary()).toBe(grove[scheme].primary + "ff");
    expect(face("Body sample")).toBe(grove.theme["font-sans"]);
    expect(face("Code sample")).toBe(grove.theme["font-mono"]);
    expect(app.spanStyle("text:Body sample").letterSpacing).toBe(0);
    await app.press("id:own");
    await app.waitFor("text:Curve 6");
    expect(face("Body sample")).toBe("Georgia");
    expect(primary()).toBe(scheme === "light" ? "#86401dff" : "#fbc596ff");
    expect(app.shows("text:Focus " + primary())).toBe(true);
    expect(app.spanStyle("text:Remove").color).toBe("#25101eff");
    expect(face("Local style")).toBe("Fixed face");
    await app.press("id:official");
    await app.waitFor("text:Curve 12");
    expect(face("Body sample")).toContain("Inter");
    expect(face("Code sample")).toContain("JetBrains Mono");
    expect(app.shows("text:Focus automatic")).toBe(true);
    expect(app.spanStyle("text:Remove").color).toBe("#ffffffff");
    await app.press("id:restore");
    await app.waitFor("text:Curve 10");
    expect(primary()).toBe(original);
    expect(app.shows("text:Title Draft")).toBe(true);
  });
}

test("registered fallback stacks follow only the active host family", async () => {
  const app = await open("./brand.fixture.tsx", { width: 640, height: 980 });
  const body = () => app.spanStyle("text:Body sample").fontFamily;
  await app.press("id:own");
  expect(body()).toBe("Georgia");
  await app.press("id:stacks");
  expect(body()).toBe('"Georgia", "PingFang SC", serif');
  expect(app.spanStyle("text:Code sample").fontFamily).toBe("monospace");
  await app.press("id:official");
  expect(body()).toContain("Inter");
  await app.press("id:custom");
  expect(body()).toBe("system-ui");
  await app.press("id:own");
  expect(body()).toBe('"Georgia", "PingFang SC", serif');
  expect(app.spanStyle("text:Local style").fontFamily).toBe("Fixed face");
});

test("the gallery can load an app-owned brand and return to a preset without a remount", async () => {
  const app = await open("./App.tsx", { width: 1100, height: 900, colorScheme: "light" });
  await app.press("id:favorite");
  await app.press("id:theme");
  await app.press("role:option[Grove]");
  await app.waitFor("id:theme >> text:Grove");
  await app.wait(240);
  expect(app.viewStyle("id:save")?.backgroundColor).toBe(grove.light.primary + "ff");
  expect(app.accessibility("id:favorite")?.selected).toBe(true);
  await app.press("id:theme");
  await app.press("role:option[Soft]");
  await app.waitFor("id:theme >> text:Soft");
  expect(app.accessibility("id:favorite")?.selected).toBe(true);
});

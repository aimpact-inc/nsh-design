import { expect, open, test } from "nsh/test";
import { glassMaterial } from "nsh-design/themes";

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
  expect(app.spanStyle("id:float >> text:solid").color).toBe("#1b2031ff");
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
  });
}

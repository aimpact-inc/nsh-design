import { expect, open, test } from "nsh/test";

const options = { width: 720, height: 850, colorScheme: "light" } as const;

test("Alert adapters preserve tones, separate-text overrides, live role, and layout overrides", async () => {
  const app = await open("./display.fixture.tsx", options);
  const successColor = () => app.spanStyle("text:Deployed").color;
  const reactiveColor = () => app.spanStyle("text:Reactive alert").color;
  const reactiveDescColor = () => app.spanStyle("text:Reactive description").color;

  expect(app.accessibility("id:alert-default")?.role).toBe(undefined);
  expect(app.accessibility("id:alert-reactive")?.role).toBe(undefined);
  expect(app.layout("id:alert-success")?.width).toBe(300);

  const initialSuccess = successColor();
  const initialDesc = reactiveDescColor();

  await app.press("id:toggle-live");
  await app.wait(40);
  expect(app.accessibility("id:alert-reactive")?.role).toBe("alert");

  await app.press("id:separate");
  await app.wait(40);
  expect(successColor()).not.toBe(initialSuccess);

  await app.press("id:shared");
  await app.wait(40);
  expect(successColor()).toBe(initialSuccess);

  const initialReactive = reactiveColor();
  await app.press("id:to-destructive");
  await app.wait(40);
  expect(reactiveColor()).not.toBe(initialReactive);
  expect(reactiveDescColor()).not.toBe(initialDesc);
});

test("Avatar, Kbd, and Skeleton adapters preserve initials, sizes, reactivity, and reduced motion", async () => {
  const app = await open("./display.fixture.tsx", options);

  expect(app.shows("text:AL")).toBe(true);
  expect(app.layout("id:avatar-md")?.width).toBe(32);
  expect(app.layout("id:avatar-md")?.height).toBe(32);
  expect(app.accessibility("id:avatar-md")?.label).toBe("Ada Lovelace");

  expect(app.shows("text:HU")).toBe(true);
  expect(app.layout("id:avatar-xs")?.width).toBe(20);
  expect(app.layout("id:avatar-xs")?.height).toBe(20);

  expect(app.layout("id:avatar-custom")?.width).toBe(48);
  expect(app.accessibility("id:avatar-custom")?.label).toBe("Captain");

  expect(app.shows("text:⌘K")).toBe(true);
  expect(app.layout("id:kbd-main")?.height).toBe(20);
  await app.press("id:swap-kbd");
  await app.waitFor("text:Ctrl+Shift+K");

  expect(app.layout("id:sk-default")?.height).toBe(16);
  expect(app.layout("id:sk-custom")?.width).toBe(128);
  expect(app.layout("id:sk-custom")?.height).toBe(40);
  expect(Boolean(app.viewStyle("id:sk-default")?.backgroundColor)).toBe(true);

  const reduced = await open("./display.fixture.tsx", { ...options, reducedMotion: true });
  expect(reduced.layout("id:sk-default")?.height).toBe(16);
  expect(reduced.viewStyle("id:sk-default")?.opacity).toBe(1);
});

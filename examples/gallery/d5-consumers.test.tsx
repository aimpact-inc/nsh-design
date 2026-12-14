import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 960, height: 800, colorScheme: "light", platform: "macos" } as const;

test("direct + transitive nsh-dev-ui consumer shares a single font registration and icon cache across all 5 default entrypoints", async () => {
  const app = await open("./d5-consumers.fixture.tsx", DESKTOP);

  // Verify single font registration (reg=1) and deduplicated icon cache (only "check" & "star" => cached=2,
  // even though 5 Icon/IconButton views across direct host + simulated dev-ui surface use them).
  await app.press("id:btn-check-caches");
  await app.waitFor("text:fonts=Inter+JetBrains Mono|same=true|reg=1|cached=2");

  // Verify finance direction colors, ai-narrative* tokens, and typography font stacks resolved cleanly.
  expect(
    app.shows("text:Tokens:brand=soft|up=#097030ff|down=#bc102cff|ai=#f3effaff|rule=#8c7ac2ff|sans=true|mono=true"),
  ).toBe(true);

  // Verify simulated nsh-dev-ui controls (IconButton, Switch, Meter) interact cleanly.
  await app.press("id:dev-ui-icon-btn");
  await app.press("id:dev-ui-switch");
  await app.waitFor("text:DevUI:act=1|sw=false|icons=197");
  expect(app.accessibility("id:dev-ui-meter")?.label).toBe("Quota");
  expect(app.accessibility("id:dev-ui-meter")?.role).toBe("progressbar");
  expect(app.layout("id:dev-ui-meter")?.width).toBe(192);

  // Distinct styled root Input vs unstyled typography Input keep independent geometry and typed values.
  const rootBox = app.layout("id:host-root-input")!;
  const typoBox = app.layout("id:dev-ui-typo-input")!;
  expect(rootBox.height).toBeGreaterThanOrEqual(36);
  expect(typoBox.height).toBeLessThan(rootBox.height);

  await app.type("id:host-root-input", "-edited");
  await app.type("id:dev-ui-typo-input", "-kept");
  await app.press("id:btn-focus-root");
  await app.waitFor("text:Values:root=alpha-edited|typo=prose-note-kept|focus=root|primary=#3b74d4ff");

  // Live theme switch via keyboard (keeps focus!) preserves input content, focus, test IDs,
  // finance direction tokens, and ai-narrative* tokens.
  await app.keyboard.press("mod+shift+b");
  await app.waitFor(
    "text:Tokens:brand=blueprint|up=#097030ff|down=#bc102cff|ai=#f3effaff|rule=#8c7ac2ff|sans=true|mono=true",
  );
  expect(
    app.shows("text:Values:root=alpha-edited|typo=prose-note-kept|focus=root|primary=#1351c5ff"),
  ).toBe(true);

  // Resetting theme via keyboard restores host default primary (#171717ff) while keeping typed values,
  // focus, and single font/icon cache intact.
  await app.keyboard.press("mod+shift+r");
  await app.waitFor("text:Values:root=alpha-edited|typo=prose-note-kept|focus=root|primary=#171717ff");
  await app.press("id:btn-check-caches");
  await app.waitFor("text:fonts=Inter+JetBrains Mono|same=true|reg=1|cached=2");
});

test("opt-in nsh-design/liquid exposes liquidGlassTokens and suppresses live refraction under reducedMotion or glass-blur: 0px", async () => {
  const normal = await open("./d5-liquid.fixture.tsx", DESKTOP);
  await normal.waitFor("id:liquid-floating-btn");
  expect(normal.shows("text:Liquid:can=false|active=false|blurOff=false|hasDepth=true")).toBe(true);
  await normal.press("id:liquid-disable-blur");
  await normal.waitFor("text:Liquid:can=false|active=false|blurOff=true|hasDepth=true");

  const reduced = await open("./d5-liquid.fixture.tsx", { ...DESKTOP, reducedMotion: true });
  await reduced.waitFor("id:liquid-floating-btn");
  expect(reduced.shows("text:Liquid:can=false|active=false|blurOff=false|hasDepth=true")).toBe(true);
});

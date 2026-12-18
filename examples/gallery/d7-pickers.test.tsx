import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 900, height: 900, colorScheme: "light", platform: "macos" } as const;

test("the TSX Calendar picks a day and holds to its min", async () => {
  const app = await open("./d7-pickers.fixture.tsx", DESKTOP);
  await app.waitFor("text:Day 2026-12-09");
  expect(app.accessibility("id:cal >> role:button[2026-12-09]")?.selected).toBe(true);
  expect(app.accessibility("id:cal >> role:button[2026-12-02]")?.disabled).toBe(true);
  await app.press("id:cal >> role:button[2026-12-18]");
  await app.waitFor("text:Day 2026-12-18");
});

test("the TSX DatePicker and TimeField report the date and time", async () => {
  const app = await open("./d7-pickers.fixture.tsx", DESKTOP);
  await app.waitFor("text:Due null");
  await app.press("id:due");
  // The popup's calendar comes after the fixture's own.
  await app.waitFor("role:button[2026-12-24] >> nth=1");
  await app.press("role:button[2026-12-24] >> nth=1");
  await app.waitFor("text:Due 2026-12-24");
  await app.waitFor("text:Dec 24, 2026");
  await app.press("role:button[Clear]");
  await app.waitFor("text:Due null");

  await app.waitFor("text:Time 09:30");
  await app.type("label:Start time", "");
  await app.keyboard.press("up");
  await app.waitFor("text:Time 10:30");
});

test("the TSX Combobox filters and chooses, the Tree selects", async () => {
  const app = await open("./d7-pickers.fixture.tsx", DESKTOP);
  await app.type("id:ticker", "mic");
  await app.waitFor("role:option[Microsoft]");
  await app.waitFor("role:option[Apple]", { state: "gone" });
  await app.press("role:option[Microsoft]");
  await app.waitFor("text:Ticker msft");

  await app.press("role:treeitem[src]");
  await app.waitFor("text:Selected src");
  await app.waitFor("text:lib.rs");
});

test("the TSX Command chooses with keys, the CommandDialog closes on a choice", async () => {
  const app = await open("./d7-pickers.fixture.tsx", DESKTOP);
  await app.type("label:Actions", "toggle");
  await app.waitFor("role:option[New file]", { state: "gone" });
  await app.keyboard.press("enter");
  await app.waitFor("text:Ran theme");

  await app.press("id:open-palette");
  await app.waitFor("id:palette-dialog");
  await app.type("label:Command palette", "open");
  await app.keyboard.press("enter");
  await app.waitFor("text:Ran theme,dialog open");
  await app.waitFor("id:palette-dialog", { state: "gone" });
});

test("the TSX ColorPicker picks a preset swatch", async () => {
  const app = await open("./d7-pickers.fixture.tsx", DESKTOP);
  await app.waitFor("text:Color #3b82f6");
  await app.press("role:button[#22c55e]");
  await app.waitFor("text:Color #22c55e");
});

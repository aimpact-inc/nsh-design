import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 600, height: 800, colorScheme: "light", platform: "macos" } as const;

test("the TSX Slider drags on the step, reports one end, and a range keeps its thumbs apart", async () => {
  const app = await open("./d6-inputs.fixture.tsx", DESKTOP);
  await app.waitFor("text:Volume 40 ends 0");
  expect(app.count("role:adjustable")).toBe(3);

  await app.drag("label:Volume", { x: 40, y: 0 });
  await app.waitFor("text:Volume 60 ends 1");

  await app.drag("label:Low", { x: 150, y: 0 });
  await app.waitFor("text:Range 60-60");
});

test("the TSX NumberInput steps by its buttons and keys, holds to max and submits", async () => {
  const app = await open("./d6-inputs.fixture.tsx", DESKTOP);
  await app.waitFor("text:Qty 5 submitted null");
  expect(app.count("role:spinbutton")).toBe(2);
  expect(app.shows("text:$")).toBe(true);
  expect(app.shows("text:USD")).toBe(true);

  await app.press("id:qty >> id:increment");
  await app.waitFor("text:Qty 6 submitted null");
  await app.press("id:qty >> id:decrement");
  await app.waitFor("text:Qty 5 submitted null");

  await app.type("label:Quantity", "");
  await app.keyboard.press("pageup");
  await app.waitFor("text:Qty 8 submitted null");
  await app.keyboard.press("enter");
  await app.waitFor("text:Qty 8 submitted 8");
});

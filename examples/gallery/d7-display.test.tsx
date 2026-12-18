import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 600, height: 900, colorScheme: "light", platform: "macos" } as const;

test("the TSX Rating and ProgressCircle follow the value", async () => {
  const app = await open("./d7-display.fixture.tsx", DESKTOP);
  await app.waitFor("text:Stars 2");
  expect(app.accessibility("id:rate")?.value).toBe("2 of 5");
  expect(app.shows("text:40%")).toBe(true);

  await app.press("id:rate-star-4");
  await app.waitFor("text:Stars 4");
  await app.waitFor("text:80%");
  expect(app.accessibility("id:ring")?.label).toBe("Upload");
});

test("the TSX Stepper, Tag and Link report presses", async () => {
  const app = await open("./d7-display.fixture.tsx", DESKTOP);
  await app.waitFor("text:Stage 0");
  expect(app.accessibility("id:flow-step-0")?.label).toBe("Account, step 1 of 3, current");
  await app.press("id:flow-step-2");
  await app.waitFor("text:Stage 2");

  await app.press("role:button[Remove Rust]");
  await app.waitFor("text:Tagged false");
  await app.waitFor("text:Rust", { state: "gone" });

  expect(app.accessibility("label:Plan: Pro")).toBeTruthy();

  await app.press("role:link[Read the docs]");
  await app.waitFor("text:Opened /docs");
});

test("the TSX CopyButton copies its value and says so", async () => {
  const app = await open("./d7-display.fixture.tsx", DESKTOP);
  await app.press("role:button[Copy]");
  await app.waitFor("text:Copied sk-demo-123");
  await app.waitFor("role:button[Copied]");
});

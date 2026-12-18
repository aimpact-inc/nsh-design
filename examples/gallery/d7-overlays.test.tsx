import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 600, height: 900, colorScheme: "light", platform: "macos" } as const;

test("the TSX AlertDialog is an alertdialog that cancels on Escape and reports its action", async () => {
  const app = await open("./d7-overlays.fixture.tsx", DESKTOP);
  await app.waitFor("text:Log ");
  await app.press("id:ask");
  await app.waitFor("id:ask-dialog");
  expect(app.accessibility("id:ask-dialog")?.role).toBe("alertdialog");
  expect(app.shows("text:It goes to the trash.")).toBe(true);
  await app.keyboard.press("escape");
  await app.waitFor("id:ask-dialog", { state: "gone" });
  await app.waitFor("text:Log cancel");

  await app.press("id:ask");
  await app.press("id:ask-dialog-action");
  await app.waitFor("id:ask-dialog", { state: "gone" });
  await app.waitFor("text:Log cancel,action");
});

test("the TSX OtpInput reports each change and the completed code", async () => {
  const app = await open("./d7-overlays.fixture.tsx", DESKTOP);
  await app.type("id:otp", "1234");
  await app.waitFor("text:Code 1234 done ");
  await app.type("id:otp", "56");
  await app.waitFor("text:Code 123456 done 123456");
});

test("the TSX Toolbar presses a command and turns a toggle, the Carousel moves with its dots", async () => {
  const app = await open("./d7-overlays.fixture.tsx", DESKTOP);
  expect(app.accessibility("id:bar")?.role).toBe("toolbar");
  await app.press("role:button[Undo]");
  await app.waitFor("text:Log undo");
  await app.press("role:button[Bold]");
  await app.waitFor("text:Bold true");

  expect(app.accessibility("role:group[Slide 2 of 2: Ridge]")).toBeTruthy();
  await app.press("role:button[Slide 2 of 2]");
  await app.waitFor("text:Slide 1");
  await app.press("role:button[Previous slide]");
  await app.waitFor("text:Slide 0");
});

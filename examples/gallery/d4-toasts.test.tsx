import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 960, height: 720, colorScheme: "light", platform: "macos" } as const;

test("imperative TSX toasts share native ID allocation and preserve reactive copy + dismiss labels on locale change", async () => {
  const app = await open("./d4-toasts.fixture.tsx", DESKTOP);

  // Push a native-store toast first, then an automatic TSX toast: they must receive distinct
  // non-overlapping IDs (`toast-1`, `js-toast-1`) and both stay visible without overwriting.
  await app.press("id:push-native-first");
  await app.waitFor("text:Native first");
  await app.press("id:push-reactive-loading");
  await app.waitFor("text:Saving workspace");
  await app.waitFor("text:IDs:toast-1,js-toast-1|Count:2");
  expect(app.shows("text:Native first")).toBe(true);
  expect(app.shows("text:Syncing files")).toBe(true);
  expect(app.accessibility("id:toast-item-js-toast-1-close")?.name).toBe("Dismiss Saving workspace");

  // Switching locale updates the visible persistent loading toast's title, description, and dismiss label live!
  await app.press("id:toggle-locale");
  await app.waitFor("text:正在保存");
  expect(app.shows("text:请稍候片刻")).toBe(true);
  expect(app.shows("text:Native first")).toBe(true);
  expect(app.accessibility("id:toast-item-js-toast-1-close")?.name).toBe("关闭 正在保存");

  // Switch back to English and verify copy reverts cleanly.
  await app.press("id:toggle-locale");
  await app.waitFor("text:Saving workspace");
  expect(app.shows("text:Syncing files")).toBe(true);
  expect(app.accessibility("id:toast-item-js-toast-1-close")?.name).toBe("Dismiss Saving workspace");

  // Dismissing clears all toasts cleanly.
  await app.press("id:dismiss-all");
  await app.waitFor("text:Saving workspace", { state: "gone" });
  await app.waitFor("text:Native first", { state: "gone" });
});

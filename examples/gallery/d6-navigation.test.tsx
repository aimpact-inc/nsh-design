import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 600, height: 800, colorScheme: "light", platform: "macos" } as const;

test("the TSX Accordion opens one item at a time and reports its value", async () => {
  const app = await open("./d6-navigation.fixture.tsx", DESKTOP);
  await app.waitFor("text:Open ship");
  expect(app.shows("text:Ships in two days.")).toBe(true);
  expect(app.accessibility("role:button[Shipping]")?.expanded).toBe(true);

  await app.press("role:button[Returns]");
  await app.waitFor("text:Open returns");
  await app.waitFor("text:Thirty days to return.");
  await app.waitFor("text:Ships in two days.", { state: "gone" });
});

test("the TSX Pagination and Breadcrumb report the page and the link pressed", async () => {
  const app = await open("./d6-navigation.fixture.tsx", DESKTOP);
  await app.waitFor("text:Page 1");
  await app.press("role:button[Next]");
  await app.waitFor("text:Page 2");
  await app.press("role:button[20]");
  await app.waitFor("text:Page 20");

  await app.waitFor("text:At AAPL");
  await app.press("role:link[Markets]");
  await app.waitFor("text:At Markets");
});

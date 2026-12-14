import { expect, open, test } from "nsh/test";

const options = { width: 720, height: 850, colorScheme: "light" } as const;

test("host colors, radius, and selection reset without replacing a mounted card", async () => {
  const app = await open("./controls.fixture.tsx", options);
  const ink = () => app.spanStyle("text:Online").color;
  const initial = ink();
  expect(app.viewStyle("id:card")?.backgroundColor).toBe(app.viewStyle("id:host")?.backgroundColor);
  expect(app.shows("text:LG corner")).toBe(true);
  await app.press("id:configure");
  await app.waitFor("text:XL corner");
  expect(app.shows("text:Input selection")).toBe(true);
  expect(ink()).not.toBe(initial);
  await app.press("id:reset");
  await app.waitFor("text:LG corner");
  expect(app.shows("text:Accent selection")).toBe(true);
  expect(ink()).toBe(initial);
});

test("a control supplies its reactive foreground, icons can override size and tint independently", async () => {
  const app = await open("./controls.fixture.tsx", options);
  await app.waitFor("text:Inter / JetBrains Mono");
  expect(app.layout("id:small")?.width).toBe(12);
  expect(app.layout("id:tinted")?.width).toBe(12);
  expect(app.layout("id:large")?.width).toBe(18);
  expect(app.layout("id:check")?.width).toBe(16);
  expect(app.accessibility("id:status")?.label).toBe("Activity");
  expect(app.layout("id:status")?.height).toBe(22);
  expect(app.shows("text:text-primary-foreground")).toBe(true);
  await app.press("id:select");
  await app.waitFor("text:text-accent-foreground");
  expect(app.accessibility("id:wide")?.checked).toBe("true");
  await app.press("id:wide");
  await app.waitFor("text:text-primary-foreground");
});

test("progress skips nonfinite and nonpositive segments and updates to an empty rail", async () => {
  const app = await open("./controls.fixture.tsx", options);
  expect(app.layout("id:runs-success")?.width).toBe(150);
  expect(app.layout("id:runs-warning")?.width).toBe(50);
  expect(app.layout("id:runs-danger")).toBeNull();
  expect(app.accessibility("id:meter")?.label).toBe("Capacity");
  await app.press("id:clear");
  await app.waitFor("id:runs-success", { state: "gone" });
  expect(app.layout("id:runs-warning")).toBeNull();
});

test("setUiStrings reactively syncs locale signal changes to native UiStrings, Spinner, and loading Button after mount", async () => {
  const app = await open("./controls.fixture.tsx", { width: 720, height: 960, colorScheme: "light" });
  expect(app.accessibility("id:native-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("Loading");
  await app.press("id:toggle-locale");
  await app.waitFor("text:Switch to en");
  expect(app.accessibility("id:native-spinner")?.label).toBe("加载中");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("加载中");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("加载中");
  await app.press("id:toggle-locale");
  await app.waitFor("text:Switch to zh");
  expect(app.accessibility("id:native-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:tsx-spinner")?.label).toBe("Loading");
  expect(app.accessibility("id:loading-button >> role:progressbar")?.label).toBe("Loading");
});

test("RadioGroup with controlled value={undefined} stays controlled and does not mutate internal state", async () => {
  const app = await open("./controls.fixture.tsx", { width: 720, height: 1500, colorScheme: "light" });
  expect(app.accessibility("id:ctrl-undef-a")?.checked).toBe("false");
  await app.press("id:ctrl-undef-a");
  await app.waitFor("text:RadioReq:a");
  expect(app.accessibility("id:ctrl-undef-a")?.checked).toBe("false");
  await app.press("id:commit-radio");
  await app.wait(50);
  expect(app.accessibility("id:ctrl-undef-a")?.checked).toBe("true");
});

test("invalid Field wires accessibilityDescribedBy, enforces readonly/disabled, delivers single change/submit, and keeps value+focus across brand and dark switches", async () => {
  const app = await open("./controls.fixture.tsx", { width: 720, height: 1500, colorScheme: "light" });

  // Invalid Field + FieldError alert + Input accessibility wiring
  const errAx = app.accessibility("id:email-err");
  expect(errAx?.role).toBe("alert");
  expect(errAx?.name).toBe("Enter a valid email");
  const emailAx = app.accessibility("id:email-input");
  expect(emailAx?.label).toBe("Email");

  // Readonly & disabled inputs suppress edits; disabled reports disabled=true while readonly does not
  expect(app.accessibility("id:dis-input")?.disabled).toBe(true);
  expect(app.accessibility("id:ro-input")?.disabled).toBe(false);
  expect(app.shows("text:frozen")).toBe(true);
  expect(app.shows("text:locked")).toBe(true);
  await expect(app.type("id:dis-input", "nope")).rejects.toThrow();
  await app.type("id:ro-input", "nope").catch(() => {});
  expect(app.shows("text:frozen")).toBe(true);

  // Single-delivery onChange & onSubmit
  await app.type("id:email-input", "abc");
  await app.waitFor("text:Form:abc|chg=3|sub=|f=1|b=0|brand=soft");
  await app.submit("id:email-input");
  await app.waitFor("text:Form:abc|chg=3|sub=abc|f=1|b=0|brand=soft");

  // Switch brand (Soft -> Blueprint) and appearance (light -> dark -> light) while focused
  const lightBg = app.viewStyle("id:controls-page")?.backgroundColor;
  await app.keyboard.press("mod+shift+b");
  await app.waitFor("text:Form:abc|chg=3|sub=abc|f=1|b=0|brand=blueprint");
  await app.setColorScheme("dark");
  const darkBg = app.viewStyle("id:controls-page")?.backgroundColor;
  expect(darkBg).not.toBe(lightBg);
  await app.setColorScheme("light");
  await app.keyboard.press("mod+shift+s");
  await app.waitFor("text:Form:abc|chg=3|sub=abc|f=1|b=0|brand=soft");

  // Focus & value survived every switch: pressing 'x' types directly without refocusing
  await app.keyboard.press("x");
  await app.waitFor("text:Form:abcx|chg=4|sub=abc|f=1|b=0|brand=soft");
});

for (const field of ["input", "textarea", "group", "typography"]) {
  test(`${field} follows a value or defaultValue that arrives after mount`, async () => {
    const app = await open("./late-value.fixture.tsx", options);
    const text = (id: string) => app.value(`id:${id}-${field}`);
    await app.type(`id:emptied-${field}`, "typed");
    await app.type(`id:initial-${field}`, "typed");
    expect(text("emptied")).toBe("typed");
    expect(text("released")).toBe("held");

    await app.press("id:arrive");
    expect(text("loaded")).toBe("late");
    expect(text("emptied")).toBe("");
    expect(text("released")).toBe("");
    expect(text("initial")).toBe("late default");

    // An uncontrolled field keeps its own text.
    await app.type(`id:initial-${field}`, "!");
    expect(text("initial")).toBe("late default!");
  });
}

test("typography Text and Input deliver host events their types accept", async () => {
  const app = await open("./late-value.fixture.tsx", options);
  await app.press("id:link");
  await app.type("id:host-events", "a");
  expect(app.shows("text:presses=1|focusEntries=1")).toBe(true);
});

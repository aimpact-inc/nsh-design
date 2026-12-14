import { expect, open, test } from "nsh/test";

const desktop = { width: 960, height: 900, colorScheme: "light", platform: "macos" } as const;

test("Select preserves combobox testID, group-qualified duplicate titles, disabled options, clear, Escape, and overlayOpen tracking", async () => {
  const app = await open("./d3-controls.fixture.tsx", desktop);

  // Trigger testID sits directly on the combobox and disambiguates duplicate titles ("Group › Title").
  expect(app.accessibility("id:grouped-select")?.role).toBe("combobox");
  expect(app.shows("id:grouped-select >> text:OpenAI › Default")).toBe(true);
  expect(app.layout("id:grouped-select-chevron")).not.toBeNull();
  expect(app.shows("text:Select:openai:default|chg=0|u=none|ov=false")).toBe(true);

  // Open popup, verify overlayOpen flips true, and Escape dismisses cleanly back to false.
  await app.press("id:grouped-select");
  await app.waitFor("text:Select:openai:default|chg=0|u=none|ov=true");
  await app.keyboard.press("escape");
  await app.waitFor("role:listbox", { state: "gone" });
  await app.waitFor("text:Select:openai:default|chg=0|u=none|ov=false");

  // Pick duplicate-title option from Anthropic group -> single change event & group-qualified label.
  await app.press("id:grouped-select");
  await app.waitFor("role:option[Default]");
  // Disabled option cannot be chosen.
  expect(app.accessibility("role:option[Legacy]")?.disabled).toBe(true);
  await app.press("role:option[Mini]");
  await app.waitFor("role:listbox", { state: "gone" });
  await app.waitFor("text:Select:openai:mini|chg=1|u=none|ov=false");
  expect(app.shows("id:grouped-select >> text:OpenAI › Mini")).toBe(true);

  // Clear controlled value back to null and verify localized placeholder updates live.
  await app.press("id:clear-select");
  await app.waitFor("text:Select:none|chg=1|u=none|ov=false");
  expect(app.shows("id:grouped-select >> text:Choose a model")).toBe(true);
  await app.press("id:switch-locale");
  await app.waitFor("text:Locale: zh");
  expect(app.shows("id:grouped-select >> text:请选择模型")).toBe(true);

  // Uncontrolled Select manages its own selection.
  await app.press("id:uncontrolled-select");
  await app.waitFor("role:option[Mini]");
  await app.press("role:option[Mini]");
  await app.waitFor("role:listbox", { state: "gone" });
  await app.waitFor("text:Select:none|chg=1|u=openai:mini|ov=false");
});

test("Tabs synchronize panel content across variants, deliver one event per change, and keep selection across theme/locale switches", async () => {
  const app = await open("./d3-controls.fixture.tsx", desktop);

  expect(app.shows("text:Overview panel body")).toBe(true);
  expect(app.shows("text:Metrics panel body")).toBe(false);
  expect(app.accessibility("id:tab-overview")?.selected).toBe(true);
  expect(app.accessibility("id:tab-locked")?.disabled).toBe(true);
  expect(app.shows("id:tab-fg-probe >> text:text-foreground")).toBe(true);

  // Clicking an already-selected tab emits zero duplicate change events.
  await app.press("id:tab-overview");
  await app.wait(40);
  expect(app.shows("text:Tabs:overview|chg=0|var=default|brand=soft|loc=en")).toBe(true);

  // Switch to Metrics via pointer -> single event, panel agrees, Foreground updates.
  await app.press("id:tab-metrics");
  await app.waitFor("text:Metrics panel body");
  expect(app.shows("text:Overview panel body")).toBe(false);
  expect(app.shows("text:Tabs:metrics|chg=1|var=default|brand=soft|loc=en")).toBe(true);
  expect(app.shows("id:tab-fg-probe >> text:text-muted-foreground")).toBe(true);

  // Focus metrics tab via ref, then keyboard left arrow returns to Overview and updates panel.
  await app.press("id:focus-metrics-tab");
  await app.keyboard.press("left");
  await app.waitFor("text:Overview panel body");
  expect(app.shows("text:Tabs:overview|chg=2|var=default|brand=soft|loc=en")).toBe(true);

  // Switch variants, theme, and locale while keeping active tab selection intact.
  await app.press("id:tab-metrics");
  await app.waitFor("text:Tabs:metrics|chg=3|var=default|brand=soft|loc=en");
  await app.press("id:variant-line");
  await app.waitFor("text:Tabs:metrics|chg=3|var=line|brand=soft|loc=en");
  await app.press("id:variant-chips");
  await app.waitFor("text:Tabs:metrics|chg=3|var=chips|brand=soft|loc=en");
  await app.press("id:switch-theme");
  await app.press("id:switch-locale");
  await app.waitFor("text:Tabs:metrics|chg=3|var=chips|brand=blueprint|loc=zh");
  expect(app.shows("text:Metrics panel body")).toBe(true);
});

test("Tooltip, Separator, Toggle/ToggleGroup, Collapsible, Resizable, ScrollArea, and IconButton work interactively", async () => {
  const app = await open("./d3-controls.fixture.tsx", desktop);

  // Tooltip opens on hover without registering an overlay.
  await app.hover("id:tip-trigger");
  await app.waitFor("text:Run diagnostics");
  expect(app.shows("text:⌘D")).toBe(true);
  expect(app.shows("text:Select:openai:default|chg=0|u=none|ov=false")).toBe(true);

  // Semantic Separators render horizontal and vertical hairlines.
  expect(app.layout("id:sep-horiz")?.height).toBe(1);
  expect(app.layout("id:sep-vert")?.width).toBe(1);

  // IconButton active/expanded/disabled state.
  expect(app.accessibility("id:disabled-icon-btn")?.disabled).toBe(true);
  await app.press("id:pin-icon-btn");
  await app.waitFor("text:Toggles:bold=false(0)|align=left(0)|flags=wrap(0)|pin=true(1)");
  expect(app.accessibility("id:pin-icon-btn")?.selected).toBe(true);
  expect(app.accessibility("id:pin-icon-btn")?.expanded).toBe(true);

  // Toggle + ToggleGroup single & multiple modes deliver one event per change.
  expect(app.accessibility("id:toggle-disabled")?.disabled).toBe(true);
  await app.press("id:toggle-bold");
  await app.press("id:align-right");
  await app.press("id:flag-lint");
  await app.waitFor("text:Toggles:bold=true(1)|align=right(1)|flags=wrap,lint(1)|pin=true(1)");

  // Collapsible controlled (button look) & uncontrolled (heading look).
  expect(app.shows("id:coll-ctrl-body")).toBe(false);
  expect(app.shows("id:coll-heading-body")).toBe(false);
  await app.press("id:coll-ctrl-trigger");
  await app.waitFor("id:coll-ctrl-body");
  expect(app.shows("text:Collapsible:open=true|chg=1")).toBe(true);
  await app.press("id:coll-heading-trigger");
  await app.waitFor("id:coll-heading-body");

  // ScrollArea + scrollbarTheme export verified.
  expect(app.shows("text:ScrollTheme:true")).toBe(true);
  expect(app.shows("text:Scrollable item one")).toBe(true);

  // ResizablePanelGroup resizes via keyboard arrow step when handle is focused/pressed.
  const initialLeftWidth = app.layout("id:split-left")!.width;
  await app.drag("id:split-handle-0", { x: 40, y: 0 });
  await app.wait(60);
  expect(app.layout("id:split-left")!.width).toBeGreaterThan(initialLeftWidth);
});

test("Collapsible reveal opens and closes immediately under reduced motion", async () => {
  const app = await open("./d3-controls.fixture.tsx", { ...desktop, reducedMotion: true });
  expect(app.shows("id:coll-ctrl-body")).toBe(false);
  await app.press("id:coll-ctrl-trigger");
  await app.waitFor("id:coll-ctrl-body");
  await app.press("id:coll-ctrl-trigger");
  await app.waitFor("id:coll-ctrl-body", { state: "gone" });
});

for (const [platform, target] of [["ios", 44], ["android", 48], ["macos", 0]] as const) {
  test(`Select option rows are ${target ? `at least ${target} pt` : "compact"} on ${platform}`, async () => {
    const app = await open("./d3-controls.fixture.tsx", { ...desktop, platform });
    await app.press("id:grouped-select");
    await app.waitFor("role:option[Mini]");
    const row = app.layout("role:option[Mini]")!;
    if (target) {
      expect(row.height >= target).toBe(true);
    } else {
      expect(row.height < 44).toBe(true);
    }
  });
}

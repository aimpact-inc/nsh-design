// Adapted for NSH Design from byok-sdk. See NOTICE.
import { describe, expect, open, test } from "nsh/test";

/** What a screen reader finds: the role and name of each element in the tree. */
type Node = { role?: string | null; name?: string | null; label?: string | null; children: readonly Node[] };

/**
 * Every control in the tree without a name. The headless tree lists only views with a role or a label, so it cannot show
 * how UI Automation maps an unnamed pressable view (a Button): the Windows UIA walk does (win2 150% run). This catches a
 * kit control that lost its name, such as a submenu's row.
 */
function unnamedPressables(node: Node | null): string[] {
  if (node === null) return [];
  const own = ["button", "menuitem", "combobox"].includes(node.role ?? "") && !(node.name ?? node.label) ? [node.role!] : [];
  return [...own, ...node.children.flatMap(unnamedPressables)];
}

const OPEN = { width: 1000, height: 700, colorScheme: "light" } as const;

describe("overlay accessibility and focus", () => {
  test("a Dialog is named by its title over the kit's own backdrop, which a press or Escape closes it from", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    await app.press("id:open-dialog");
    await app.waitFor("id:demo-dialog");
    expect(app.accessibility("id:demo-dialog")?.role).toBe("dialog");
    expect(app.accessibility("id:demo-dialog")?.name).toBe("Rename");
    expect(app.layout("id:demo-dialog-backdrop")).not.toBeNull();
    expect(unnamedPressables(app.accessibility())).toEqual([]);

    await app.press("id:demo-dialog-backdrop", { position: { x: 20, y: 20 } });
    await app.waitFor("id:demo-dialog", { state: "gone" });
    await app.press("id:open-dialog");
    await app.waitFor("id:demo-dialog");
    await app.keyboard.press("escape");
    await app.waitFor("id:demo-dialog", { state: "gone" });
  });

  test("a dialog a menu item opens takes the first Escape: the menu holds no keys on its way out", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    await app.press("id:open-menu");
    await app.press("id:demo-rename");
    await app.waitFor("id:demo-dialog");
    await app.keyboard.press("escape");
    await app.waitFor("id:demo-dialog", { state: "gone" });
  });

  test("a Sheet on the same layer is named, and its ✕ takes the focus so Escape closes it", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    await app.press("id:open-sheet");
    await app.waitFor("id:demo-sheet-close");
    expect(app.accessibility("id:demo-sheet")?.name).toBe("Details");
    expect(unnamedPressables(app.accessibility())).toEqual([]);
    await app.keyboard.press("escape");
    await app.waitFor("id:demo-sheet", { state: "gone" });
  });

  test("a Select's testID names its combobox (the AutomationId UI Automation reports)", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    const select = app.accessibility("id:demo-select");
    expect(select?.role).toBe("combobox");
    expect(select?.name).toBe("Fruit");
  });

  test("an uncontrolled Select's trigger shows the option picked last", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    expect(app.shows("id:free-select >> text:Red")).toBe(true);
    await app.press("id:free-select");
    await app.press("role:option[Green]");
    await app.waitFor("id:free-select >> text:Green");
  });

  test("a Select whose value is undefined keeps its own choice", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    await app.press("id:unset-select");
    await app.press("role:option[Large]");
    await app.waitFor("id:unset-select >> text:Large");
  });

  for (const [item, done] of [["demo-delete", "delete row"], ["demo-pin", "pin row"]] as const) {
    test(`${item} runs its onSelect before the menu's onOpenChange(false)`, async () => {
      const app = await open("./overlays.fixture.tsx", OPEN);
      await app.press("id:open-menu");
      await app.press(`id:${item}`);
      await app.waitFor("id:demo-delete", { state: "gone" });
      await app.waitFor(`text:Chosen: ${done}`);
    });
  }

  test("a DropdownMenuSub's row is a menu item named by its label, and opens its items", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    await app.press("id:open-menu");
    await app.waitFor("role:menuitem[File]");
    expect(app.shows("role:menuitem[View]")).toBe(true);
    expect(app.accessibility("id:demo-sub-view")?.role).toBe("menuitem");
    expect(unnamedPressables(app.accessibility())).toEqual([]);
    await app.press("role:menuitem[View]");
    await app.press("role:menuitem[Zoom]");
    await app.waitFor("text:Chosen: zoom");
  });

  test("rapid TSX overlay open/close cancellation never drops overlayOpen() while another overlay is open", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    expect(app.shows("text:OverlayOpen: false")).toBe(true);
    await app.press("id:blip-overlay");
    await app.wait(50);
    expect(app.shows("text:OverlayOpen: false")).toBe(true);

    await app.press("id:open-dialog");
    await app.waitFor("id:demo-dialog");
    expect(app.shows("text:OverlayOpen: true")).toBe(true);
    await app.press("id:blip-in-dialog");
    await app.wait(50);
    expect(app.shows("text:OverlayOpen: true")).toBe(true);

    await app.keyboard.press("escape");
    await app.waitFor("id:demo-dialog", { state: "gone" });
    await app.waitFor("text:OverlayOpen: false");
  });

  test("explicit Text children keep testID, role and custom classes inside Button and DialogBody while raw strings stay styled", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    expect(app.shows("id:demo-btn-status")).toBe(true);
    expect(app.layout("id:demo-btn-status")).not.toBeNull();
    expect(app.spanStyle("id:demo-btn-status >> text:Signed out").fontSize).toBe(12);
    expect(app.spanStyle("id:demo-btn-status >> text:Signed out").color).toBe("#884d08ff");

    expect(app.shows("id:demo-native-raw-btn >> text:Raw button")).toBe(true);
    expect(app.spanStyle("id:demo-native-raw-btn >> text:Raw button").color).toBe(
      app.spanStyle("id:open-dialog >> text:Open dialog").color,
    );
    expect(app.layout("id:demo-btn-backdrop-mark")).not.toBeNull();

    await app.press("id:open-dialog");
    await app.waitFor("id:demo-dialog");
    expect(app.shows("text:Plain dialog body copy.")).toBe(true);
    expect(app.shows("id:demo-dialog-alert")).toBe(true);
    expect(app.layout("id:demo-dialog-alert")).not.toBeNull();
    expect(app.accessibility("id:demo-dialog-alert")?.role).toBe("alert");
    expect(app.spanStyle("id:demo-dialog-alert >> text:Connection failed").color).not.toBe(
      app.spanStyle("text:Plain dialog body copy.").color,
    );
  });

  test("leading slots on RadioGroupItem and DropdownMenuItem render their content cleanly", async () => {
    const app = await open("./overlays.fixture.tsx", OPEN);
    expect(app.layout("id:demo-radio-leading-mark")).not.toBeNull();
    await app.press("id:open-menu");
    await app.waitFor("id:demo-leading-item");
    expect(app.layout("id:demo-menu-leading-mark")).not.toBeNull();
  });
});

const PHONE = { width: 375, height: 812, safeArea: { top: 47, bottom: 34 } } as const;

describe("phones", () => {
  for (const [platform, target] of [["ios", 44], ["android", 48], ["macos", 0]] as const) {
    test(`choice and menu rows are ${target ? `at least ${target} pt` : "compact"} on ${platform}`, async () => {
      const app = await open("./overlays.fixture.tsx", { ...OPEN, platform });
      const height = (id: string) => app.layout(`id:${id}`)!.height;
      const fits = (id: string) => (target ? height(id) >= target : height(id) < 44);
      expect(fits("demo-check")).toBe(true);
      expect(fits("demo-radio")).toBe(true);
      await app.press("id:open-menu");
      await app.waitFor("id:demo-rename");
      expect(fits("demo-rename")).toBe(true);
      expect(fits("demo-sub-view")).toBe(true);
    });
  }

  test("a toast fits a phone's width and stays above the home indicator", async () => {
    const app = await open("./overlays.fixture.tsx", PHONE);
    await app.press("id:open-toast");
    await app.waitFor("text:Saved");
    const toast = app.layout("id:toast-stack")!;
    expect([toast.x, toast.x + toast.width]).toEqual([16, 359]);
    expect(toast.y + toast.height).toBe(812 - 34 - 16);
  });

  test("a toast keeps its 360 pt on a desktop", async () => {
    const app = await open("./overlays.fixture.tsx", { ...OPEN, platform: "macos" });
    await app.press("id:open-toast");
    await app.waitFor("text:Saved");
    expect(app.layout("id:toast-stack")?.width).toBe(360);
  });

  test("a sheet keeps its ✕ and content inside the safe area", async () => {
    const app = await open("./overlays.fixture.tsx", PHONE);
    await app.press("id:open-sheet");
    await app.waitFor("id:demo-sheet-close");
    expect(app.layout("id:demo-sheet-close")?.y).toBe(47 + 12);
    expect(app.layout("text:Details")!.y >= 47).toBe(true);
    await app.press("id:demo-sheet-close");
    await app.waitFor("id:demo-sheet", { state: "gone" });
    await app.press("id:open-bottom-sheet");
    await app.waitFor("id:sheet-body");
    const body = app.layout("id:sheet-body")!;
    expect(body.y + body.height <= 812 - 34).toBe(true);
  });

  test("a dialog keeps a gutter on a phone", async () => {
    const app = await open("./overlays.fixture.tsx", PHONE);
    await app.press("id:open-dialog");
    await app.waitFor("id:demo-dialog-close");
    const close = app.layout("id:demo-dialog-close")!;
    // The panel's edge is 12 pt past the ✕, plus its 1 pt border.
    expect(close.x + close.width + 13).toBe(375 - 16);
  });
});

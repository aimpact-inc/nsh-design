// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { platform } from "nsh";
import { Recipes } from "nsh-design/native";

/**
 * The one popup surface of the kit (shadcn/ui's `bg-popover`, hairline border, `rounded-md`, `shadow-md`), shared by
 * `DropdownMenu`, `ContextMenu`, `Select`, `Popover` and `HoverCard`, coming in from their trigger.
 */
export const popupSurface: string = /* @__PURE__ */ (() => Recipes.popupSurface())();

/** A menu's or a select's row: `rounded-sm`, `px-2 py-1.5`, lit by the pointer and the keyboard in `accent`. */
export const popupItem: string = /* @__PURE__ */ (() =>
  Recipes.popupItem(platform.desktop, platform.os))();

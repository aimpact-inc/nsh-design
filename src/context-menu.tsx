// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { signal, type JSX } from "nsh";
import { ContextMenu as BaseContextMenu } from "nsh/base";
import {
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
} from "./dropdown-menu.tsx";
import { motion } from "./motion.ts";
import { trackOverlay } from "./overlay.ts";
import { popupSurface } from "./popup.ts";
import { cn } from "./utils.tsx";

export interface ContextMenuProps {
  /** The area a right click (Ctrl-click, Shift+F10, the Menu key, a held finger) opens the menu on. */
  trigger: JSX.Element;
  open?: boolean | null;
  disabled?: boolean;
  presentation?: "auto" | "popover" | "sheet";
  class?: string;
  testID?: string;
  onOpenChange?: (open: boolean) => void;
  /** Its items: the same parts as a `DropdownMenu`'s. */
  children?: JSX.Element;
}

/**
 * shadcn/ui's ContextMenu on `nsh/base`'s, opening at the pointer with the kit's Rust popup surface recipe and
 * single-owner `overlayOpen()` bookkeeping. Mounting `nsh/base`'s `ContextMenu` directly keeps `trigger` at a single
 * JS slot hop so right-clicks, Shift+F10, and held-finger touches reach the trigger cleanly. Leaves at once (no exit
 * transition) so a dialog one of its items opens takes the first Escape.
 */
export function ContextMenu(props: ContextMenuProps) {
  const shown = signal(false);
  const controlled = () => props.open !== undefined && props.open !== null;
  trackOverlay(() => (controlled() ? Boolean(props.open) : shown()));
  return (
    <BaseContextMenu
      testID={props.testID}
      open={controlled() ? Boolean(props.open) : undefined}
      disabled={Boolean(props.disabled)}
      presentation={props.presentation ?? "auto"}
      popupClass={cn(popupSurface, "min-w-32 gap-0.5 p-1", props.class)}
      popupStartingClass={motion.popupHidden}
      trigger={props.trigger}
      onOpenChange={(e) => {
        if (!controlled()) shown.set(e.open);
        props.onOpenChange?.(e.open);
      }}
    >
      {props.children}
    </BaseContextMenu>
  );
}

// shadcn/ui names a context menu's parts apart from a dropdown's; in NSH they are the same `nsh/base` menu parts.
export const ContextMenuItem = DropdownMenuItem;
export const ContextMenuCheckboxItem = DropdownMenuCheckboxItem;
export const ContextMenuLabel = DropdownMenuLabel;
export const ContextMenuSeparator = DropdownMenuSeparator;
export const ContextMenuShortcut = DropdownMenuShortcut;
export const ContextMenuSub = DropdownMenuSub;

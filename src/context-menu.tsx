// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import { ContextMenu as NativeContextMenu } from "nsh-design/native";
import {
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
} from "./dropdown-menu.tsx";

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
 * shadcn/ui's ContextMenu on `nsh/base`'s, opening at the pointer with the kit's popup surface. Like `DropdownMenu`, it
 * leaves at once (no exit transition), so a dialog one of its items opens takes the first Escape.
 */
export function ContextMenu(props: ContextMenuProps) {
  return (
    <NativeContextMenu
      testID={props.testID}
      open={props.open}
      disabled={Boolean(props.disabled)}
      presentation={props.presentation ?? "auto"}
      popupClass={props.class}
      trigger={props.trigger}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    >
      {props.children}
    </NativeContextMenu>
  );
}

// shadcn/ui names a context menu's parts apart from a dropdown's; in NSH they are the same `nsh/base` menu parts.
export const ContextMenuItem = DropdownMenuItem;
export const ContextMenuCheckboxItem = DropdownMenuCheckboxItem;
export const ContextMenuLabel = DropdownMenuLabel;
export const ContextMenuSeparator = DropdownMenuSeparator;
export const ContextMenuShortcut = DropdownMenuShortcut;
export const ContextMenuSub = DropdownMenuSub;

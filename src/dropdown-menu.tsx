// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import {
  DropdownMenu as NativeDropdownMenu,
  DropdownMenuCheckboxItem as NativeDropdownMenuCheckboxItem,
  DropdownMenuItem as NativeDropdownMenuItem,
  DropdownMenuLabel as NativeDropdownMenuLabel,
  DropdownMenuSeparator as NativeDropdownMenuSeparator,
  DropdownMenuShortcut as NativeDropdownMenuShortcut,
  DropdownMenuSub as NativeDropdownMenuSub,
} from "nsh-design/native";
import { type IconName } from "./icon.tsx";

export interface DropdownMenuProps {
  /** What opens it: a `Button` (shadcn/ui's `DropdownMenuTrigger asChild`). `nsh/base` anchors the menu to it. */
  trigger: JSX.Element;
  open?: boolean | null;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  align?: "start" | "center" | "end";
  /** The side of the trigger it opens on (default below; the chat composer's + opens above). */
  placement?: "top" | "bottom";
  presentation?: "auto" | "popover" | "sheet";
  class?: string;
  testID?: string;
  /** `DropdownMenuItem`s, labels, groups and separators (shadcn/ui's `DropdownMenuContent`). */
  children?: JSX.Element;
}

/**
 * shadcn/ui's DropdownMenu on `nsh/base`'s `Menu`, which owns placement, focus, typeahead, submenus and dismissal. The
 * trigger is a prop rather than a child part: `nsh/base` anchors the popup to the element it is given. It comes in with
 * the kit's popup motion and leaves at once, as a platform menu does: `nsh/base`'s menu keeps its Escape while an exit
 * transition runs, so a dialog an item opened would lose its first Escape (PR #2827 review).
 */
export function DropdownMenu(props: DropdownMenuProps) {
  return (
    <NativeDropdownMenu
      testID={props.testID}
      open={props.open}
      defaultOpen={Boolean(props.defaultOpen)}
      presentation={props.presentation ?? "auto"}
      align={props.align ?? "start"}
      placement={props.placement ?? "bottom"}
      offset={4}
      popupClass={props.class}
      trigger={props.trigger}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    >
      {props.children}
    </NativeDropdownMenu>
  );
}

export interface DropdownMenuItemProps {
  /** A leading Lucide icon, muted as shadcn/ui's. */
  icon?: IconName;
  /** A leading picture in place of `icon`, such as a connector's mark. */
  leading?: JSX.Element;
  /** A Lucide icon at the end, such as a check for a state the item names. */
  trailingIcon?: IconName;
  /** `destructive`: the item deletes or ends something (shadcn/ui's `variant="destructive"`). */
  variant?: "default" | "destructive";
  disabled?: boolean;
  /** Keeps the menu open after the item runs. */
  closeOnSelect?: boolean;
  /** Its shortcut's label, at the end (`DropdownMenuShortcut`). */
  shortcut?: string;
  /** What a screen reader says, where the text alone is not enough. */
  accessibilityLabel?: string;
  /** A muted second line under the text (the chat composer's + menu). */
  description?: string;
  testID?: string;
  onSelect?: () => void;
  children: string;
}

/** One command of a menu: an optional icon, its text and its shortcut. */
export function DropdownMenuItem(props: DropdownMenuItemProps) {
  if (!("leading" in props)) {
    return (
      <NativeDropdownMenuItem
        testID={props.testID}
        label={props.children}
        description={props.description}
        icon={props.icon}
        trailingIcon={props.trailingIcon}
        variant={props.variant ?? "default"}
        disabled={Boolean(props.disabled)}
        closeOnSelect={props.closeOnSelect ?? true}
        shortcut={props.shortcut}
        accessibilityLabel={props.accessibilityLabel}
        onSelect={props.onSelect}
      />
    );
  }
  return (
    <NativeDropdownMenuItem
      testID={props.testID}
      label={props.children}
      description={props.description}
      icon={props.icon}
      leading={props.leading}
      trailingIcon={props.trailingIcon}
      variant={props.variant ?? "default"}
      disabled={Boolean(props.disabled)}
      closeOnSelect={props.closeOnSelect ?? true}
      shortcut={props.shortcut}
      accessibilityLabel={props.accessibilityLabel}
      onSelect={props.onSelect}
    />
  );
}

export interface DropdownMenuCheckboxItemProps {
  checked: boolean;
  disabled?: boolean;
  closeOnSelect?: boolean;
  shortcut?: string;
  testID?: string;
  /** `radio`: one of a set (shadcn/ui's `DropdownMenuRadioItem`): a dot instead of a check. */
  indicator?: "check" | "radio";
  onSelect?: () => void;
  children: string;
}

/** A menu item with a check (or a radio dot) in its leading slot (shadcn/ui's `pl-8` indicator column). */
export function DropdownMenuCheckboxItem(props: DropdownMenuCheckboxItemProps) {
  return (
    <NativeDropdownMenuCheckboxItem
      testID={props.testID}
      label={props.children}
      checked={props.checked}
      disabled={Boolean(props.disabled)}
      closeOnSelect={props.closeOnSelect ?? true}
      indicator={props.indicator ?? "check"}
      shortcut={props.shortcut}
      onSelect={props.onSelect}
    />
  );
}

/** A section's title in a menu: not an item, never focused. */
export function DropdownMenuLabel(props: { children: string }) {
  return <NativeDropdownMenuLabel>{props.children}</NativeDropdownMenuLabel>;
}

export function DropdownMenuSeparator() {
  return <NativeDropdownMenuSeparator />;
}

/** A shortcut's label at the end of an item (`⌘K`, `Ctrl+K`). */
export function DropdownMenuShortcut(props: { children: string }) {
  return <NativeDropdownMenuShortcut>{props.children}</NativeDropdownMenuShortcut>;
}

export interface DropdownMenuSubProps {
  label: string;
  /** A muted second line under the label. */
  description?: string;
  icon?: IconName;
  disabled?: boolean;
  testID?: string;
  children?: JSX.Element;
}

/** A nested menu (shadcn/ui's `DropdownMenuSub`): a row ending in a chevron, cascading beside it (`nsh/base` `Submenu`). */
export function DropdownMenuSub(props: DropdownMenuSubProps) {
  return (
    <NativeDropdownMenuSub
      triggerTestId={props.testID}
      label={props.label}
      description={props.description}
      icon={props.icon}
      disabled={Boolean(props.disabled)}
    >
      {props.children}
    </NativeDropdownMenuSub>
  );
}

// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { signal, type JSX } from "nsh";
import { Menu as BaseMenu, MenuItem as BaseMenuItem } from "nsh/base";
import {
  DropdownMenuItemContent,
  DropdownMenuItemIndicator,
  DropdownMenuLabel as NativeDropdownMenuLabel,
  DropdownMenuSeparator as NativeDropdownMenuSeparator,
  DropdownMenuShortcut as NativeDropdownMenuShortcut,
  DropdownMenuSub as NativeDropdownMenuSub,
  Recipes,
} from "nsh-design/native";
import { type IconName } from "./icon";
import { motion } from "./motion";
import { trackOverlay } from "./overlay";
import { popupItem, popupSurface } from "./popup";
import { cn } from "./utils";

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
 * shadcn/ui's DropdownMenu on `nsh/base`'s `Menu`, which owns placement, focus, typeahead, submenus and dismissal.
 * Mounting `nsh/base`'s `Menu` directly keeps `trigger` at a single JS slot hop so `nsh-core`'s `slot_target_of`
 * adopts the trigger element's presses and anchor rect, while row contents, submenus, popup recipes, and single-owner
 * `overlayOpen()` bookkeeping run in Rust (`nsh-design/native`). Leaves immediately (no `popupEndingClass`) so a dialog
 * opened by an item receives the very first Escape (PR #2827 review).
 */
export function DropdownMenu(props: DropdownMenuProps) {
  const shown = signal(Boolean(props.defaultOpen));
  const controlled = () => props.open !== undefined && props.open !== null;
  trackOverlay(() => (controlled() ? Boolean(props.open) : shown()));
  return (
    <BaseMenu
      testID={props.testID}
      open={controlled() ? Boolean(props.open) : undefined}
      defaultOpen={Boolean(props.defaultOpen)}
      presentation={props.presentation ?? "auto"}
      align={props.align ?? "start"}
      placement={props.placement ?? "bottom"}
      offset={4}
      popupClass={cn(popupSurface, "min-w-32 gap-0.5 p-1", props.class)}
      popupStartingClass={motion.popupHidden}
      trigger={props.trigger}
      onOpenChange={(e) => {
        if (!controlled()) shown.set(e.open);
        props.onOpenChange?.(e.open);
      }}
    >
      {props.children}
    </BaseMenu>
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

/**
 * One command of a menu: an optional icon, its text and its shortcut. The row is `nsh/base`'s `MenuItem`, as the menu
 * is `nsh/base`'s `Menu`, so `onSelect` runs before the menu's `onOpenChange(false)`.
 */
export function DropdownMenuItem(props: DropdownMenuItemProps) {
  const destructive = () => props.variant === "destructive";
  return (
    <BaseMenuItem
      testID={props.testID}
      disabled={Boolean(props.disabled)}
      destructive={destructive()}
      closeOnSelect={props.closeOnSelect ?? true}
      accessibilityLabel={props.accessibilityLabel ?? (props.description === undefined ? props.children : `${props.children}, ${props.description}`)}
      onSelect={props.onSelect}
      class={cn(popupItem, destructive() && Recipes.menuItemDestructive())}
    >
      {!("leading" in props) ? (
        <DropdownMenuItemContent
          label={props.children}
          description={props.description}
          icon={props.icon}
          trailingIcon={props.trailingIcon}
          shortcut={props.shortcut}
          variant={props.variant ?? "default"}
        />
      ) : (
        <DropdownMenuItemContent
          label={props.children}
          description={props.description}
          icon={props.icon}
          leading={props.leading}
          trailingIcon={props.trailingIcon}
          shortcut={props.shortcut}
          variant={props.variant ?? "default"}
        />
      )}
    </BaseMenuItem>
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
    <BaseMenuItem
      testID={props.testID}
      role={props.indicator === "radio" ? "menuitemradio" : undefined}
      checked={props.checked}
      disabled={Boolean(props.disabled)}
      closeOnSelect={props.closeOnSelect ?? true}
      accessibilityLabel={props.children}
      onSelect={props.onSelect}
      class={popupItem}
      indicatorClass={Recipes.menuIndicator()}
      indicator={<DropdownMenuItemIndicator checked={props.checked} indicator={props.indicator ?? "check"} />}
    >
      <DropdownMenuItemContent label={props.children} shortcut={props.shortcut} />
    </BaseMenuItem>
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

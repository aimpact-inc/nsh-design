import { type JSX } from "nsh";
import {
  Toolbar as NativeToolbar,
  ToolbarButton as NativeToolbarButton,
  ToolbarGroup as NativeToolbarGroup,
  ToolbarSeparator as NativeToolbarSeparator,
  ToolbarToggle as NativeToolbarToggle,
} from "nsh-design/native";
import { type IconName } from "./icon";

export interface ToolbarProps {
  /** Read when the toolbar is made (default `horizontal`). */
  orientation?: "horizontal" | "vertical";
  disabled?: boolean;
  /** What screen readers call the toolbar ("Formatting"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  /** `ToolbarButton`s, `ToolbarToggle`s, `ToolbarGroup`s and `ToolbarSeparator`s. */
  children?: JSX.Element;
}

/** gpui-kit's Toolbar on `nsh/base`'s: a transparent bar of quiet commands, one stop of Tab whose arrow keys move between items. */
export function Toolbar(props: ToolbarProps) {
  return (
    <NativeToolbar
      testID={props.testID}
      class={props.class}
      orientation={props.orientation ?? "horizontal"}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
    >
      {props.children}
    </NativeToolbar>
  );
}

export interface ToolbarGroupProps {
  disabled?: boolean;
  /** What screen readers call the run ("History"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  children?: JSX.Element;
}

/** A run of related items in a `Toolbar`, read as one group. */
export function ToolbarGroup(props: ToolbarGroupProps) {
  return (
    <NativeToolbarGroup
      testID={props.testID}
      class={props.class}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
    >
      {props.children}
    </NativeToolbarGroup>
  );
}

/** A hairline between runs of a `Toolbar`'s items. */
export function ToolbarSeparator(props: { testID?: string; class?: string }) {
  return <NativeToolbarSeparator testID={props.testID} class={props.class} />;
}

export interface ToolbarButtonProps {
  icon?: IconName;
  /** Shown beside the icon, or with `iconOnly` its tooltip and what screen readers say. */
  label: string;
  iconOnly?: boolean;
  disabled?: boolean;
  testID?: string;
  class?: string;
  onPress?: () => void;
}

/** A command in a `Toolbar`: a 32 pt ghost button, its icon and label or the icon alone. */
export function ToolbarButton(props: ToolbarButtonProps) {
  return (
    <NativeToolbarButton
      testID={props.testID}
      class={props.class}
      icon={props.icon}
      label={props.label}
      iconOnly={Boolean(props.iconOnly)}
      disabled={Boolean(props.disabled)}
      onPress={() => props.onPress?.()}
    />
  );
}

export interface ToolbarToggleProps {
  icon?: IconName;
  /** Shown beside the icon, or with `iconOnly` its tooltip and what screen readers say. */
  label: string;
  iconOnly?: boolean;
  /** On or off. Omit it to let the toggle keep its own from `defaultPressed`. */
  pressed?: boolean;
  defaultPressed?: boolean;
  disabled?: boolean;
  testID?: string;
  class?: string;
  onPressedChange?: (pressed: boolean) => void;
}

/** A two-state item in a `Toolbar` (bold, italic): Toggle's `sm` box, `accent` while on. */
export function ToolbarToggle(props: ToolbarToggleProps) {
  return (
    <NativeToolbarToggle
      testID={props.testID}
      class={props.class}
      icon={props.icon}
      label={props.label}
      iconOnly={Boolean(props.iconOnly)}
      pressed={props.pressed}
      defaultPressed={Boolean(props.defaultPressed)}
      disabled={Boolean(props.disabled)}
      onPressedChange={(e) => props.onPressedChange?.(e.pressed)}
    />
  );
}

// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { IconButton as NativeIconButton } from "nsh-design/native";
import type { IconName } from "./icon";

export interface IconButtonProps {
  icon: IconName;
  /** Accessible name and tooltip for the action. */
  label: string;
  onPress: () => void;
  active?: boolean;
  disabled?: boolean;
  expanded?: boolean;
  shortcut?: string;
  /** Glyph size in points. The press target stays 44 pt, or 36 pt when compact. */
  size?: number;
  compact?: boolean;
  /** Draws the glyph in the secondary foreground until the button is active. */
  quiet?: boolean;
  testID?: string;
}

export function IconButton(props: IconButtonProps) {
  return (
    <NativeIconButton
      icon={props.icon}
      label={props.label}
      onPress={props.onPress}
      active={props.active}
      disabled={props.disabled}
      expanded={props.expanded}
      shortcut={props.shortcut}
      size={props.size}
      compact={props.compact}
      quiet={props.quiet}
      testID={props.testID}
    />
  );
}

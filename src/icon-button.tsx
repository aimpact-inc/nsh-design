// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { Button } from "nsh/base";
import { Icon, type IconName } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";
import { cn, focusRing } from "./utils.tsx";
import { motion } from "./motion.ts";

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
  testID?: string;
}

export function IconButton(props: IconButtonProps) {
  return (
    <Tooltip content={props.label} shortcut={props.shortcut}>
      <Button
        testID={props.testID}
        accessibilityLabel={props.label}
        disabled={props.disabled}
        expanded={props.expanded}
        selected={props.active}
        onPress={props.onPress}
        class={cn(
          "items-center justify-center rounded-lg hover:bg-muted disabled:opacity-40 selected:bg-primary/10",
          props.compact ? "size-9" : "size-11",
          motion.color,
          focusRing,
        )}
      >
        <Icon name={props.icon} size={props.size ?? 18} class={props.active ? "text-primary" : "text-foreground"} />
      </Button>
    </Tooltip>
  );
}

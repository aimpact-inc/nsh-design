// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { Text } from "nsh";
import { Switch as BaseSwitch } from "nsh/base";
import { cn, focusRing } from "./utils.tsx";
import { motion } from "./motion.ts";
import { colorClass } from "./tokens.ts";

export interface SwitchProps {
  checked?: boolean;
  /** The roomier 44 × 24 pt rail adds hit slop on touch screens. */
  size?: "default" | "lg";
  disabled?: boolean;
  /** Its label, after the track and part of the control. */
  label?: string;
  accessibilityLabel?: string;
  accessibilityHint?: string;
  testID?: string;
  onChange?: (checked: boolean) => void;
}

/** shadcn/ui's Switch on `nsh/base`'s: a 32 × 18 pt track, `primary` when on, the thumb sliding across. */
export function Switch(props: SwitchProps) {
  const large = () => props.size === "lg";
  return (
    <BaseSwitch
      testID={props.testID}
      hitSlop={large() ? 8 : undefined}
      checked={Boolean(props.checked)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      accessibilityHint={props.accessibilityHint}
      onChange={(e) => props.onChange?.(e.checked)}
      class={cn("flex-row items-center gap-2 rounded-full disabled:opacity-50", focusRing)}
      trackClass={cn(
        large() ? "h-6 w-11 flex-row items-center rounded-full bg-muted-foreground p-1" :
          "h-[18px] w-8 flex-row items-center rounded-full border border-transparent bg-input shadow-xs dark:bg-input/80",
        "checked:bg-primary dark:checked:bg-primary",
        motion.color,
      )}
      thumbClass={cn(
        large() ? cn("size-4 rounded-full checked:translate-x-5", colorClass("bg", "switch-thumb", "bg-white")) :
          "size-4 rounded-full bg-background dark:bg-foreground checked:translate-x-3.5 checked:bg-primary-foreground dark:checked:bg-primary-foreground",
        motion.thumb,
      )}
    >
      <If when={Boolean(props.label)}>
        <Text class="text-sm font-medium leading-snug text-foreground">{props.label}</Text>
      </If>
    </BaseSwitch>
  );
}

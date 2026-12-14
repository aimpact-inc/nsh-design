// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { Switch as NativeSwitch } from "nsh-design/native";

export type SwitchSize = "default" | "lg";

export interface SwitchProps {
  checked?: boolean;
  /** The roomier 44 × 24 pt rail adds hit slop on touch screens. */
  size?: SwitchSize;
  disabled?: boolean;
  /** Its label, after the track and part of the control. */
  label?: string;
  accessibilityLabel?: string;
  accessibilityHint?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onChange?: (checked: boolean) => void;
}

/** shadcn/ui's Switch on `nsh/base`'s: a 32 × 18 pt track, `primary` when on, the thumb sliding across. */
export function Switch(props: SwitchProps) {
  return (
    <NativeSwitch
      testID={props.testID}
      ref={props.ref}
      class={props.class}
      checked={Boolean(props.checked)}
      size={props.size ?? "default"}
      disabled={Boolean(props.disabled)}
      label={props.label}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.checked)}
    />
  );
}

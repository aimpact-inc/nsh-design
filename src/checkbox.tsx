// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { Checkbox as NativeCheckbox } from "nsh-design/native";

export interface CheckboxProps {
  checked?: boolean;
  indeterminate?: boolean;
  disabled?: boolean;
  invalid?: boolean;
  /** Its label, beside the box and part of the control (a press on it toggles). */
  label?: string;
  accessibilityLabel?: string;
  accessibilityHint?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onChange?: (checked: boolean) => void;
}

/** shadcn/ui's Checkbox on `nsh/base`'s: a 16 pt box, `primary` with a check when on. */
export function Checkbox(props: CheckboxProps) {
  return (
    <NativeCheckbox
      testID={props.testID}
      ref={props.ref}
      class={props.class}
      checked={Boolean(props.checked)}
      indeterminate={Boolean(props.indeterminate)}
      disabled={Boolean(props.disabled)}
      invalid={Boolean(props.invalid)}
      label={props.label}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.checked)}
    />
  );
}

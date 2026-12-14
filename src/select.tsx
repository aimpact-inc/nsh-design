// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { type SelectItem } from "nsh/base";
import { Select as NativeSelect } from "nsh-design/native";

export type SelectOption = SelectItem;
export type SelectSize = "default" | "sm";

export interface SelectProps {
  /** The options; adjacent ones with the same `group` show under one label. */
  items: SelectItem[];
  value?: string | null;
  defaultValue?: string | null;
  placeholder?: string;
  /** `sm` is 32 pt tall (shadcn/ui's `SelectTrigger size="sm"`). */
  size?: SelectSize;
  disabled?: boolean;
  invalid?: boolean;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  /** Layout only. */
  class?: string;
  onValueChange?: (value: string | null) => void;
}

/**
 * shadcn/ui's Select on `nsh/base`'s, which owns the popup (as wide as the trigger), typeahead and keys. Its options come
 * as `items`, not `SelectItem` children: `nsh/base` builds the list.
 */
export function Select(props: SelectProps) {
  if ("value" in props) {
    return (
      <NativeSelect
        items={props.items}
        value={props.value ?? null}
        defaultValue={props.defaultValue ?? undefined}
        placeholder={props.placeholder}
        size={props.size ?? "default"}
        disabled={Boolean(props.disabled)}
        invalid={Boolean(props.invalid)}
        accessibilityLabel={props.accessibilityLabel}
        accessibilityDescribedBy={props.accessibilityDescribedBy}
        triggerTestId={props.testID}
        triggerClass={props.class}
        onValueChange={(e) => props.onValueChange?.(e.value)}
      />
    );
  }
  return (
    <NativeSelect
      items={props.items}
      defaultValue={props.defaultValue ?? undefined}
      placeholder={props.placeholder}
      size={props.size ?? "default"}
      disabled={Boolean(props.disabled)}
      invalid={Boolean(props.invalid)}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      triggerTestId={props.testID}
      triggerClass={props.class}
      onValueChange={(e) => props.onValueChange?.(e.value)}
    />
  );
}

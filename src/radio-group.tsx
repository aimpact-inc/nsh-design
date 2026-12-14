// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import {
  RadioGroup as NativeRadioGroup,
  RadioGroupItem as NativeRadioGroupItem,
} from "nsh-design/native";

export interface RadioGroupProps {
  value?: string | null;
  defaultValue?: string | null;
  onValueChange?: (value: string) => void;
  /** What screen readers call the set, said as they enter it. */
  accessibilityLabel: string;
  accessibilityDescribedBy?: ViewRef | null;
  /**
   * How the items run: `horizontal` lays them out in a wrapping row, and the arrow keys follow the axis (Left and Right
   * in a row, Up and Down in a column; screen readers hear it). Without one the items stack and both arrow pairs move.
   */
  axis?: "horizontal" | "vertical";
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  children?: JSX.Element;
}

/**
 * shadcn/ui's RadioGroup on `nsh/base`'s: one Tab stop at the checked item (else the first enabled one), the arrow
 * keys moving between the enabled items.
 */
export function RadioGroup(props: RadioGroupProps) {
  if ("value" in props) {
    return (
      <NativeRadioGroup
        testID={props.testID}
        ref={props.ref}
        value={props.value ?? null}
        defaultValue={props.defaultValue ?? undefined}
        accessibilityLabel={props.accessibilityLabel}
        accessibilityDescribedBy={props.accessibilityDescribedBy}
        axis={props.axis}
        class={props.class}
        onValueChange={(e) => props.onValueChange?.(e.value)}
      >
        {props.children}
      </NativeRadioGroup>
    );
  }
  return (
    <NativeRadioGroup
      testID={props.testID}
      ref={props.ref}
      defaultValue={props.defaultValue ?? undefined}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      axis={props.axis}
      class={props.class}
      onValueChange={(e) => props.onValueChange?.(e.value)}
    >
      {props.children}
    </NativeRadioGroup>
  );
}

export interface RadioGroupItemProps {
  value: string;
  label: string;
  description?: string;
  disabled?: boolean;
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  /** A picture between the ring and the label (a service's mark). */
  leading?: JSX.Element;
  /** Trailing content read with the item (a status badge). */
  children?: JSX.Element;
}

/** One option: a 16 pt ring that fills with `primary` and a `primary-foreground` dot when checked, its label and an optional description, pressable whole. */
export function RadioGroupItem(props: RadioGroupItemProps) {
  if (!("leading" in props)) {
    return (
      <NativeRadioGroupItem
        itemTestId={props.testID}
        ref={props.ref}
        class={props.class}
        value={props.value}
        label={props.label}
        description={props.description}
        disabled={Boolean(props.disabled)}
        accessibilityLabel={props.accessibilityLabel}
      >
        {props.children}
      </NativeRadioGroupItem>
    );
  }
  return (
    <NativeRadioGroupItem
      itemTestId={props.testID}
      ref={props.ref}
      class={props.class}
      value={props.value}
      label={props.label}
      description={props.description}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      leading={props.leading}
    >
      {props.children}
    </NativeRadioGroupItem>
  );
}

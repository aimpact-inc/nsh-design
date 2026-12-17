import { type ViewRef } from "nsh";
import { NumberInput as NativeNumberInput } from "nsh-design/native";

export interface NumberInputProps {
  /** The number, or `null` while the field is empty. Omit it to let the field keep its own. */
  value?: number | null;
  defaultValue?: number | null;
  min?: number;
  max?: number;
  /** What the buttons and arrow keys add or take away (default `1`); Page Up / Page Down move ten. */
  step?: number;
  /** `sm` is 32 pt tall, as `Input`'s. */
  size?: "default" | "sm";
  /** Both buttons stacked on the right (chevrons) instead of minus before the number and plus after it. */
  controlsRight?: boolean;
  invalid?: boolean;
  disabled?: boolean;
  readonly?: boolean;
  placeholder?: string;
  /** A unit or currency before the number, such as `$`. */
  prefix?: string;
  /** A unit after the number, such as `kg` or `USD`. */
  suffix?: string;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  onChange?: (value: number | null) => void;
  /** Return / Enter, with the value held to `min` and `max`. */
  onSubmit?: (value: number | null) => void;
  onFocus?: () => void;
  onBlur?: () => void;
}

/** A shadcn/ui-styled number field on `nsh/base`'s: `Input`'s frame, tabular figures and step buttons (test ids `increment` / `decrement`). */
export function NumberInput(props: NumberInputProps) {
  return (
    <NativeNumberInput
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue}
      min={props.min}
      max={props.max}
      step={props.step}
      size={props.size ?? "default"}
      controlsRight={Boolean(props.controlsRight)}
      invalid={Boolean(props.invalid)}
      disabled={Boolean(props.disabled)}
      readonly={Boolean(props.readonly)}
      placeholder={props.placeholder}
      prefix={props.prefix}
      suffix={props.suffix}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
      onSubmit={(e) => props.onSubmit?.(e.value)}
      onFocus={() => props.onFocus?.()}
      onBlur={() => props.onBlur?.()}
    />
  );
}

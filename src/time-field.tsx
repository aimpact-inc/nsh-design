import { type ViewRef } from "nsh";
import { TimeField as NativeTimeField } from "nsh-design/native";

export interface TimeFieldProps {
  /** `"HH:MM"` or `"HH:MM:SS"`, 24-hour whatever the field shows. Omit it to let the field keep its own. */
  value?: string | null;
  /** The time at first while `value` is omitted (default `00:00`). */
  defaultValue?: string;
  min?: string;
  max?: string;
  /** `second` adds a seconds segment. */
  precision?: "minute" | "second";
  /** `h12` adds an AM / PM segment. */
  hourCycle?: "h23" | "h12";
  /** The clock icon before the segments (default true). */
  showIcon?: boolean;
  size?: "default" | "sm";
  invalid?: boolean;
  disabled?: boolean;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  /** The time as `"HH:MM"`, or `"HH:MM:SS"` when its seconds are not zero. */
  onChange?: (value: string) => void;
}

/** gpui-kit's time input on `nsh/base`'s TimeField: `hh:mm(:ss)` segments in `Input`'s frame after a clock icon. */
export function TimeField(props: TimeFieldProps) {
  return (
    <NativeTimeField
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue ?? "00:00"}
      min={props.min}
      max={props.max}
      precision={props.precision ?? "minute"}
      hourCycle={props.hourCycle ?? "h23"}
      showIcon={props.showIcon ?? true}
      size={props.size ?? "default"}
      invalid={Boolean(props.invalid)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
    />
  );
}

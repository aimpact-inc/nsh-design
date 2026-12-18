import { type ViewRef } from "nsh";
import {
  DatePicker as NativeDatePicker,
  type DateMatcher,
  type DatePickerValue,
  type DateRangePreset,
  type HourCycle,
  type TimePrecision,
} from "nsh-design/native";

export type { DatePickerValue, DateRangePreset, HourCycle, TimePrecision };

export interface DatePickerProps {
  /** An ISO date, `[start, end]` with `range`, or a date and time (`"2026-12-18T09:30"`) with `timePrecision`. Omit it to let the picker keep its own. */
  value?: DatePickerValue;
  /** The value at first while `value` is omitted. */
  defaultValue?: DatePickerValue;
  /** Pick a range: the popup stays open from the first press to the second. */
  range?: boolean;
  /** Shown while there is no value (default "Pick a date"). */
  placeholder?: string;
  /** How the trigger shows the value, a `chrono` format (default `Dec 18, 2026`). */
  dateFormat?: string;
  /** A clear button while there is a value. */
  clearable?: boolean;
  /** Edit the time of day too, down to this. */
  timePrecision?: TimePrecision;
  hourCycle?: HourCycle;
  /** Buttons beside the calendar that set the value. */
  presets?: DateRangePreset[];
  /** The month the calendar opens on while there is no value (an ISO date in it). */
  defaultMonth?: string;
  numberOfMonths?: number;
  firstDayOfWeek?: number;
  min?: string;
  max?: string;
  disabledDates?: DateMatcher;
  size?: "default" | "sm";
  invalid?: boolean;
  disabled?: boolean;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  /** On the trigger, with `<testID>-clear` on the clear button. */
  testID?: string;
  class?: string;
  onChange?: (value: DatePickerValue) => void;
  onOpenChange?: (open: boolean) => void;
}

/** gpui-kit's DatePicker on `nsh/base`'s: `Input`'s frame with a calendar icon and the formatted date, and the styled `Calendar` in a popover. */
export function DatePicker(props: DatePickerProps) {
  return (
    <NativeDatePicker
      class={props.class}
      triggerTestId={props.testID}
      value={props.value}
      defaultValue={props.defaultValue}
      range={Boolean(props.range)}
      placeholder={props.placeholder}
      dateFormat={props.dateFormat}
      clearable={Boolean(props.clearable)}
      timePrecision={props.timePrecision}
      hourCycle={props.hourCycle ?? "h23"}
      presets={props.presets ?? []}
      defaultMonth={props.defaultMonth}
      numberOfMonths={props.numberOfMonths ?? 1}
      firstDayOfWeek={props.firstDayOfWeek ?? 0}
      min={props.min}
      max={props.max}
      disabledDates={props.disabledDates}
      size={props.size ?? "default"}
      invalid={Boolean(props.invalid)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    />
  );
}

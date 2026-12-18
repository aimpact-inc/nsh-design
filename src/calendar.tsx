import { type ViewRef } from "nsh";
import { Calendar as NativeCalendar, type CalendarValue, type DateMatcher } from "nsh-design/native";

export type { CalendarValue, DateMatcher };

export interface CalendarProps {
  /** An ISO date (`"2026-12-18"`), or `[start, end]` with `range`. Omit it to let the calendar keep its own. */
  value?: CalendarValue;
  /** The value at first while `value` is omitted. */
  defaultValue?: CalendarValue;
  /** The month shown at first while there is no value (an ISO date in it; default this month). */
  defaultMonth?: string;
  /** Pick a range: the first press starts it, the second ends it. */
  range?: boolean;
  /** Months side by side (default 1). */
  numberOfMonths?: number;
  /** The day weeks start on, `0` Sunday (default) to `6` Saturday. */
  firstDayOfWeek?: number;
  /** The earliest date that can be picked (an ISO date). */
  min?: string;
  /** The latest date that can be picked (an ISO date). */
  max?: string;
  /** More dates that cannot be picked: days of the week, an interval, a range or a function. */
  disabledDates?: DateMatcher;
  previousLabel?: string;
  nextLabel?: string;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  /** A day, or a range's end. */
  onChange?: (value: CalendarValue) => void;
  /** A range's start (`[start, null]`). */
  onChangeStart?: (value: CalendarValue) => void;
}

/** gpui-kit's Calendar on `nsh/base`'s: a bordered month with outlined chevrons, weekday names, 32 pt days, today ringed and the selected day (or range) filled. */
export function Calendar(props: CalendarProps) {
  return (
    <NativeCalendar
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue}
      defaultMonth={props.defaultMonth}
      range={Boolean(props.range)}
      numberOfMonths={props.numberOfMonths ?? 1}
      firstDayOfWeek={props.firstDayOfWeek ?? 0}
      min={props.min}
      max={props.max}
      disabledDates={props.disabledDates}
      previousAccessibilityLabel={props.previousLabel}
      nextAccessibilityLabel={props.nextLabel}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
      onChangeStart={(e) => props.onChangeStart?.(e.value)}
    />
  );
}

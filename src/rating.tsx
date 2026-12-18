import { Rating as NativeRating } from "nsh-design/native";

export interface RatingProps {
  /** From 0 to `max`. Omit it to let the rating keep its own from `defaultValue`. */
  value?: number;
  /** The value at first while `value` is omitted (default `0`). */
  defaultValue?: number;
  /** How many stars (default `5`). */
  max?: number;
  /** `sm` 16 pt, `md` 20 pt (default) or `lg` 24 pt stars. */
  size?: "sm" | "md" | "lg";
  disabled?: boolean;
  /** Shows the value without taking changes, at full strength (a review's score). */
  readOnly?: boolean;
  /** What screen readers call the rating (default "Rating"); they hear the value as "3 of 5". */
  accessibilityLabel?: string;
  /** Names the rating; its stars are `<testID>-star-1` to `<testID>-star-<max>`. */
  testID?: string;
  class?: string;
  /** A press on a star (again on the last filled one clears it), an arrow key, Home or End. */
  onChange?: (value: number) => void;
}

/** A row of Lucide stars after gpui-kit's rating: filled in the warning tone, previewed under the pointer, one adjustable value. */
export function Rating(props: RatingProps) {
  return (
    <NativeRating
      testID={props.testID}
      class={props.class}
      starTestId={props.testID === undefined ? undefined : props.testID + "-star"}
      value={props.value}
      defaultValue={props.defaultValue ?? 0}
      max={props.max ?? 5}
      size={props.size ?? "md"}
      disabled={Boolean(props.disabled)}
      readonly={Boolean(props.readOnly)}
      accessibilityLabel={props.accessibilityLabel}
      onChange={(e) => props.onChange?.(e.value)}
    />
  );
}

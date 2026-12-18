import { ProgressCircle as NativeProgressCircle } from "nsh-design/native";

export interface ProgressCircleProps {
  /** How far the work is, from 0 to 100 (clamped). */
  value?: number;
  /** The extent is unknown: a quarter arc turns (still with reduced motion), and screen readers hear it busy. */
  indeterminate?: boolean;
  /** `sm` (24 pt), `md` (40 pt, default) or `lg` (64 pt). */
  size?: "sm" | "md" | "lg";
  /** Text in the middle of the ring ("42%"); `md` and `lg` have room for a few characters. */
  label?: string;
  /** What screen readers say: what is in progress. */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
}

/** A ring after gpui-kit's progress circle: a `muted` track, a `primary` arc from the top, clockwise. */
export function ProgressCircle(props: ProgressCircleProps) {
  return (
    <NativeProgressCircle
      testID={props.testID}
      class={props.class}
      value={props.value ?? 0}
      indeterminate={Boolean(props.indeterminate)}
      size={props.size ?? "md"}
      label={props.label}
      accessibilityLabel={props.accessibilityLabel}
    />
  );
}

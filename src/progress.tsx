// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import {
  Meter as NativeMeter,
  Progress as NativeProgress,
  ProgressSegments as NativeProgressSegments,
} from "nsh-design/native";

export type ProgressSize = "default" | "sm";
export type ProgressTone = "default" | "warning";

export interface ProgressProps {
  /** 0 to 100; without it the bar is indeterminate (a third pulsing, still under reduced motion). */
  value?: number;
  /** What it measures: shown under the bar with `valueText`, and read by screen readers. */
  label?: string;
  /** What it measures, for screen readers, when no `label` shows. */
  accessibilityLabel?: string;
  /** The progress in words (a percentage), so it never depends on the bar alone. */
  valueText: string;
  /** `sm` is the 4 pt rail of a compact list (the usage popover). */
  size?: ProgressSize;
  /** `warning` colours the run when it nears its limit; the value in words says so too. */
  tone?: ProgressTone;
  testID?: string;
  class?: string;
}

/** shadcn/ui's Progress: an 8 pt `progress/20` rail with a `progress` run, read as one progress bar with its value in words. */
export function Progress(props: ProgressProps) {
  return (
    <NativeProgress
      testID={props.testID}
      class={props.class}
      value={props.value}
      label={props.label}
      accessibilityLabel={props.accessibilityLabel}
      valueText={props.valueText}
      size={props.size ?? "default"}
      tone={props.tone ?? "default"}
    />
  );
}

export interface ProgressSegment {
  value: number;
  variant: "success" | "warning" | "danger";
}

export interface ProgressSegmentsProps {
  segments: readonly ProgressSegment[];
  testID?: string;
  class?: string;
}

/**
 * Kit extension: Progress's 8 pt rail split into status runs, each as wide as its share of the total (disk space by
 * judgment). Hidden from screen readers: the words beside it carry every number, so it never stands on color alone.
 */
export function ProgressSegments(props: ProgressSegmentsProps) {
  return (
    <NativeProgressSegments
      segmentsTestId={props.testID}
      class={props.class}
      segments={[...props.segments]}
    />
  );
}

export interface MeterProps {
  value: number;
  label: string;
  testID?: string;
  class?: string;
}

/** A compact, labeled meter for numeric usage. Values outside [0, 100] are clamped. */
export function Meter(props: MeterProps) {
  return (
    <NativeMeter
      testID={props.testID}
      class={props.class}
      value={props.value}
      label={props.label}
    />
  );
}

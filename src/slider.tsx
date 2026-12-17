import { type JSX, type ViewRef } from "nsh";
import { Slider as NativeSlider, type SliderValue } from "nsh-design/native";

export type { SliderValue };

export interface SliderProps {
  /** One number, or `[start, end]` for a range with two thumbs. Omit it to let the slider keep its own. */
  value?: SliderValue;
  /** The value at first while `value` is omitted (default `0`). */
  defaultValue?: SliderValue;
  min?: number;
  max?: number;
  /** The step values snap to, counted from `min` (default `1`; `0` for any value). */
  step?: number;
  /** `vertical` puts `min` at the bottom; read when the slider is made. */
  orientation?: "horizontal" | "vertical";
  disabled?: boolean;
  /** What screen readers say for the thumb (on a range, the end thumb). */
  accessibilityLabel?: string;
  /** What screen readers say for a range's start thumb. */
  startAccessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  class?: string;
  /** Content after the track: a label, the value as text. */
  children?: JSX.Element;
  /** As often as the value changes during a drag, snapped to the step. */
  onChange?: (value: SliderValue) => void;
  /** Once, when the pointer lifts or a key step is done. */
  onChangeEnd?: (value: SliderValue) => void;
}

/** shadcn/ui's Slider on `nsh/base`'s: a 6 pt rail, the `primary` range and 16 pt thumbs ringed on hover, drag and focus. */
export function Slider(props: SliderProps) {
  return (
    <NativeSlider
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue}
      min={props.min}
      max={props.max}
      step={props.step}
      orientation={props.orientation ?? "horizontal"}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      startAccessibilityLabel={props.startAccessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
      onChangeEnd={(e) => props.onChangeEnd?.(e.value)}
    >
      {props.children}
    </NativeSlider>
  );
}

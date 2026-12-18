import { Stepper as NativeStepper } from "nsh-design/native";

export interface StepperItem {
  title: string;
  /** A line under the title. */
  description?: string;
}

export interface StepperProps {
  items: readonly StepperItem[];
  /** The step the user is on, from 0; the ones before it are completed (`items.length`: all of them). */
  current: number;
  /** `horizontal` (default: markers in a row, titles under them) or `vertical`; read when the stepper is made. */
  orientation?: "horizontal" | "vertical";
  /** What screen readers call the steps (default "Steps"). */
  accessibilityLabel?: string;
  /** Names the stepper; its steps are `<testID>-step-0` and on. */
  testID?: string;
  class?: string;
  /** With it, the steps are buttons that report their index. */
  onSelect?: (index: number) => void;
}

/** The steps of a flow after gpui-kit's stepper: 24 pt round markers (a number, a check once done) joined by rules. */
export function Stepper(props: StepperProps) {
  return (
    <NativeStepper
      testID={props.testID}
      class={props.class}
      stepTestId={props.testID === undefined ? undefined : props.testID + "-step"}
      items={props.items.map((item) => ({ title: item.title, description: item.description }))}
      current={props.current}
      orientation={props.orientation ?? "horizontal"}
      clickable={props.onSelect !== undefined}
      accessibilityLabel={props.accessibilityLabel}
      onSelect={(e) => props.onSelect?.(e.index)}
    />
  );
}

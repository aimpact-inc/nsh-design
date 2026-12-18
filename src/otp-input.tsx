import { OtpInput as NativeOtpInput } from "nsh-design/native";

export interface OtpInputProps {
  /** How many characters the code has, one box each (default 6). */
  length?: number;
  /** The code. Omit it to let the input keep its own from `defaultValue`. */
  value?: string;
  defaultValue?: string;
  /** `alphanumeric` takes ASCII letters too, upper-cased (default `numeric`, on the number pad). */
  validationType?: "numeric" | "alphanumeric";
  /** Filled boxes show a bullet; screen readers do not read the code. */
  masked?: boolean;
  /** A dash between the two halves of the boxes (3 – 3 for six). */
  separator?: boolean;
  /** The destructive ring on every box (a wrong code). */
  invalid?: boolean;
  disabled?: boolean;
  /** What screen readers call the field (default "Verification code, 6 digits"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  /** Typed, deleted, pasted or autofilled: the new code. */
  onChange?: (value: string) => void;
  /** The user filled the last box: the code, to verify. */
  onComplete?: (value: string) => void;
}

/** A one-time code in 36 pt boxes on `nsh/base`'s OtpInput: typing fills the next box, Backspace empties the last, a paste fills them all. */
export function OtpInput(props: OtpInputProps) {
  return (
    <NativeOtpInput
      testID={props.testID}
      class={props.class}
      length={props.length ?? 6}
      value={props.value}
      defaultValue={props.defaultValue}
      validationType={props.validationType ?? "numeric"}
      masked={Boolean(props.masked)}
      separator={Boolean(props.separator)}
      invalid={Boolean(props.invalid)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      onChange={(e) => props.onChange?.(e.value)}
      onComplete={(e) => props.onComplete?.(e.value)}
    />
  );
}

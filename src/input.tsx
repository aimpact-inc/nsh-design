// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { controlDefaults } from "./controls.ts";
import { type InputRef, type SubmitBehavior, type ViewRef } from "nsh";
import { type InputProps as BaseInputProps } from "nsh/base";
import { Input as NativeInput, Recipes } from "nsh-design/native";

/** shadcn/ui's field frame: `border-input`, transparent (a white wash in dark), a light shadow, the focus ring. */
export function fieldFrame(invalid: boolean | undefined): string {
  return Recipes.fieldFrame(Boolean(invalid));
}

/** The text of a field: its colors and the optional host field font. */
export function fieldText(mono?: boolean): string {
  return Recipes.fieldText(Boolean(mono), controlDefaults().fieldFont ?? null);
}

/** What a phone's software keyboard shows and corrects, and what autofill offers (`autoCapitalize="none"` for an id). */
export type KeyboardProps = Pick<BaseInputProps, "keyboardType" | "returnKeyType" | "autoCapitalize" | "autoCorrect" | "autoComplete">;

export interface InputProps extends KeyboardProps {
  ref?: InputRef | ((ref: InputRef) => void);
  /** `password` hides what is typed. */
  type?: "text" | "password";
  /** `sm` is 32 pt tall, for toolbars and dense rows (shadcn/ui's `h-8`). */
  size?: "default" | "sm";
  /** The mono family, for an identifier typed in full (a model id, a path, a number). */
  mono?: boolean;
  value?: string;
  defaultValue?: string;
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readonly?: boolean;
  autoFocus?: boolean;
  selectTextOnFocus?: boolean;
  maxLength?: number;
  submitBehavior?: SubmitBehavior;
  accessibilityLabel?: string;
  accessibilityHint?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  /** Layout only. */
  class?: string;
  onChange?: (e: { value: string }) => void;
  onSubmit?: (e: { text: string }) => void;
  onKeyPress?: (e: { key: string }) => void;
  onFocus?: () => void;
  onBlur?: () => void;
  onSelectionChange?: (e: { start: number; end: number }) => void;
  onCompositionChange?: (e: { composing: boolean; text: string }) => void;
}

/** shadcn/ui's Input on `nsh/base`'s `Input`. */
export function Input(props: InputProps) {
  return (
    <NativeInput
      ref={props.ref as ((ref: ViewRef) => void) | ViewRef | undefined}
      type={props.type}
      size={props.size}
      mono={props.mono}
      value={props.value}
      defaultValue={props.defaultValue}
      placeholder={props.placeholder}
      invalid={props.invalid}
      disabled={props.disabled}
      readonly={props.readonly}
      autoFocus={props.autoFocus}
      selectTextOnFocus={props.selectTextOnFocus}
      maxLength={props.maxLength}
      keyboardType={props.keyboardType}
      returnKeyType={props.returnKeyType}
      autoCapitalize={props.autoCapitalize}
      autoCorrect={props.autoCorrect}
      autoComplete={props.autoComplete}
      submitBehavior={props.submitBehavior}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      testID={props.testID}
      class={props.class}
      onChange={props.onChange}
      onSubmit={props.onSubmit}
      onKeyPress={props.onKeyPress}
      onFocus={props.onFocus}
      onBlur={props.onBlur}
      onSelectionChange={props.onSelectionChange}
      onCompositionChange={props.onCompositionChange}
    />
  );
}

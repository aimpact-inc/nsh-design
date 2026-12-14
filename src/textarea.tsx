// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type InputRef, type SubmitBehavior, type ViewRef } from "nsh";
import { Textarea as NativeTextarea, TextareaBase as NativeTextareaBase } from "nsh-design/native";
import { type KeyboardProps } from "./input.tsx";

export interface TextareaProps extends KeyboardProps {
  ref?: InputRef | ((ref: InputRef) => void);
  value?: string;
  defaultValue?: string;
  placeholder?: string;
  invalid?: boolean;
  /** The mono family, for text an agent reads back verbatim (a prompt, a command). */
  mono?: boolean;
  disabled?: boolean;
  readonly?: boolean;
  autoFocus?: boolean;
  selectTextOnFocus?: boolean;
  maxLength?: number;
  accessibilityLabel?: string;
  /** What a screen reader adds after the label (the keys a completion list under way takes). */
  accessibilityHint?: string;
  accessibilityDescribedBy?: ViewRef | null;
  testID?: string;
  /** What Return does: `"newline"` (default), `"submit"` (Shift / Option+Return still breaks the line), `"blurAndSubmit"`. */
  submitBehavior?: SubmitBehavior;
  /** Layout only. */
  class?: string;
  onChange?: (e: { value: string }) => void;
  onSubmit?: (e: { text: string }) => void;
  /** Before the text changes: `key` is the typed text, `Backspace` or `Enter`. */
  onKeyPress?: (e: { key: string }) => void;
  onFocus?: () => void;
  onBlur?: () => void;
  onSelectionChange?: (e: { start: number; end: number }) => void;
  onCompositionChange?: (e: { composing: boolean; text: string }) => void;
}

/** The native multi-line input with the props every textarea shares; `frame` is its look. */
export function TextareaBase(props: TextareaProps & { frame: string }) {
  return (
    <NativeTextareaBase
      ref={props.ref as ((ref: ViewRef) => void) | ViewRef | undefined}
      frame={props.frame}
      value={props.value}
      defaultValue={props.defaultValue}
      placeholder={props.placeholder}
      invalid={props.invalid}
      mono={props.mono}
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
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      testID={props.testID}
      submitBehavior={props.submitBehavior}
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

/** shadcn/ui's Textarea on `nsh/base`'s multi-line `Input`. */
export function Textarea(props: TextareaProps) {
  return (
    <NativeTextarea
      ref={props.ref as ((ref: ViewRef) => void) | ViewRef | undefined}
      value={props.value}
      defaultValue={props.defaultValue}
      placeholder={props.placeholder}
      invalid={props.invalid}
      mono={props.mono}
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
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      testID={props.testID}
      submitBehavior={props.submitBehavior}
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

// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import {
  InputGroup as NativeInputGroup,
  InputGroupAddon as NativeInputGroupAddon,
  InputGroupInput as NativeInputGroupInput,
  InputGroupTextarea as NativeInputGroupTextarea,
} from "nsh-design/native";
import { Button, type ButtonProps } from "./button.tsx";
import { type InputProps } from "./input.tsx";
import { type TextareaProps } from "./textarea.tsx";

export interface InputGroupProps {
  invalid?: boolean;
  disabled?: boolean;
  testID?: string;
  /** Layout, and the corner radius where a screen rounds it further (the chat composer's `rounded-2xl`). */
  class?: string;
  children?: JSX.Element;
}

/**
 * shadcn/ui's InputGroup: one field frame around a borderless control and its addons (a hint, a send button), ringed
 * while anything inside has the focus.
 */
export function InputGroup(props: InputGroupProps) {
  return (
    <NativeInputGroup
      invalid={props.invalid}
      disabled={props.disabled}
      testID={props.testID}
      class={props.class}
    >
      {props.children}
    </NativeInputGroup>
  );
}

/** The group's borderless multi-line input (`InputGroupTextarea`), growing with its text up to a limit. */
export function InputGroupTextarea(props: TextareaProps) {
  return (
    <NativeInputGroupTextarea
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

/**
 * The group's borderless one-line input (shadcn/ui's `InputGroupInput`): the search field with its icon and shortcut
 * inside the frame. The group's `class` sets its height (`h-8`, `h-9`).
 */
export function InputGroupInput(props: Omit<InputProps, "size" | "invalid" | "type">) {
  return (
    <NativeInputGroupInput
      ref={props.ref as ((ref: ViewRef) => void) | ViewRef | undefined}
      mono={props.mono}
      value={props.value}
      defaultValue={props.defaultValue}
      placeholder={props.placeholder}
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

export interface InputGroupAddonProps {
  /**
   * `block-end`: a row under the control (shadcn/ui's chat composer); `inline-start` / `inline-end`: before or after
   * an `InputGroupInput` (a search icon, a shortcut).
   */
  align?: "block-end" | "inline-start" | "inline-end";
  class?: string;
  children?: JSX.Element;
}

export function InputGroupAddon(props: InputGroupAddonProps) {
  return (
    <NativeInputGroupAddon align={props.align} class={props.class}>
      {props.children}
    </NativeInputGroupAddon>
  );
}

/** A button in an addon: `xs` / `icon-xs` by default, and round for the composer's Send / Stop (`class="rounded-full"`). */
export function InputGroupButton(props: ButtonProps) {
  return <Button {...props} variant={props.variant ?? "ghost"} size={props.size ?? "icon-xs"} />;
}

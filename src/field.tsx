// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import {
  Field as NativeField,
  FieldContent as NativeFieldContent,
  FieldDescription as NativeFieldDescription,
  FieldError as NativeFieldError,
  FieldGroup as NativeFieldGroup,
  FieldLabel as NativeFieldLabel,
  FieldLegend as NativeFieldLegend,
  FieldSet as NativeFieldSet,
  Recipes,
} from "nsh-design/native";
import { renderContent } from "./utils.tsx";

/** shadcn/ui's FieldSet: a group of related fields, under a `FieldLegend`. */
export function FieldSet(props: { testID?: string; class?: string; children?: JSX.Element }) {
  return (
    <NativeFieldSet testID={props.testID} class={props.class}>
      {props.children}
    </NativeFieldSet>
  );
}

export function FieldLegend(props: { children: string }) {
  return <NativeFieldLegend>{props.children}</NativeFieldLegend>;
}

/** Fields stacked with the form's rhythm. */
export function FieldGroup(props: { class?: string; children?: JSX.Element }) {
  return <NativeFieldGroup class={props.class}>{props.children}</NativeFieldGroup>;
}

export interface FieldProps {
  /** `vertical` (default): label over control. `horizontal`: the control at the end of a row (a switch, a checkbox). */
  orientation?: "vertical" | "horizontal";
  invalid?: boolean;
  testID?: string;
  class?: string;
  children?: JSX.Element;
}

/** shadcn/ui's Field: a label, its control, a description and an error on one spine. */
export function Field(props: FieldProps) {
  return (
    <NativeField
      orientation={props.orientation}
      invalid={props.invalid}
      testID={props.testID}
      class={props.class}
    >
      {props.children}
    </NativeField>
  );
}

/** A horizontal field's text column: its label and description beside the control. */
export function FieldContent(props: { children?: JSX.Element }) {
  return <NativeFieldContent>{props.children}</NativeFieldContent>;
}

export function FieldLabel(props: { required?: boolean; disabled?: boolean; children: string }) {
  return (
    <NativeFieldLabel required={props.required} disabled={props.disabled}>
      {props.children}
    </NativeFieldLabel>
  );
}

export function FieldDescription(props: { ref?: ViewRef | ((ref: ViewRef) => void); testID?: string; children?: JSX.Element }) {
  return (
    <NativeFieldDescription ref={props.ref} testID={props.testID}>
      {() => renderContent(props.children, Recipes.fieldDescriptionClass())}
    </NativeFieldDescription>
  );
}

/** The field's error, announced as it appears; renders nothing without text. */
export function FieldError(props: { ref?: ViewRef | ((ref: ViewRef) => void); testID?: string; children?: string | null | false }) {
  return (
    <If when={Boolean(props.children)}>
      <NativeFieldError ref={props.ref} testID={props.testID}>
        {props.children as string}
      </NativeFieldError>
    </If>
  );
}

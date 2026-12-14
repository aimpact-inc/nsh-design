// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { Label as NativeLabel } from "nsh-design/native";

export interface LabelProps {
  /** Marks a required field with a `*` after the text. */
  required?: boolean;
  disabled?: boolean;
  class?: string;
  children: string;
}

/** shadcn/ui's Label: `text-sm font-medium`, beside or above its control. */
export function Label(props: LabelProps) {
  return (
    <NativeLabel required={props.required} disabled={props.disabled} class={props.class}>
      {props.children}
    </NativeLabel>
  );
}

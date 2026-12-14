// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { Separator as NativeSeparator } from "nsh-design/native";

export type SeparatorOrientation = "horizontal" | "vertical";

export interface SeparatorProps {
  orientation?: SeparatorOrientation;
  decorative?: boolean;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
}

/** shadcn/ui's Separator: a 1 pt `border` rule, decorative by default. */
export function Separator(props: SeparatorProps) {
  return (
    <NativeSeparator
      orientation={props.orientation ?? "horizontal"}
      decorative={props.decorative ?? true}
      testID={props.testID}
      class={props.class}
      ref={props.ref}
    />
  );
}

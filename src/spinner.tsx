// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { Spinner as NativeSpinner } from "nsh-design/native";
import { Foreground, uiStrings } from "./utils.tsx";

export interface SpinnerProps {
  /** Shown beside it in muted text, and what a screen reader says (a status: "Loading skills…"). */
  label?: string;
  /** What a screen reader says when no `label` shows (default: the kit's "Loading"). */
  accessibilityLabel?: string;
  /** Size and color, as on an `Icon` (`size-4` by default; the color of the control it sits in). */
  class?: string;
  testID?: string;
}

/**
 * shadcn/ui's Spinner: Lucide's `loader-circle` turning (`animate-spin`; still under reduced motion), with the kit's
 * optional `label` beside it, the whole read as one busy element.
 */
export function Spinner(props: SpinnerProps) {
  const foreground = Foreground();
  return (
    <NativeSpinner
      testID={props.testID}
      label={props.label}
      accessibilityLabel={props.accessibilityLabel ?? uiStrings().loading}
      iconClass={props.class}
      inheritedClass={foreground()}
    />
  );
}

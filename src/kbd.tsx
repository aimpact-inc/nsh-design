// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { Kbd as NativeKbd } from "nsh-design/native";

export interface KbdProps {
  children: string;
  class?: string;
  testID?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
}

/** shadcn/ui's Kbd: a key or shortcut (`⌘K`, `Ctrl+Shift+K`), in a muted keycap. */
export function Kbd(props: KbdProps) {
  return (
    <NativeKbd testID={props.testID} class={props.class} ref={props.ref}>
      {props.children}
    </NativeKbd>
  );
}

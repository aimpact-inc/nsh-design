import { type JSX } from "nsh";
import { Tag as NativeTag } from "nsh-design/native";
import { type IconName } from "./icon";

/** Badge's palette as tinted, bordered chips. */
export type TagVariant = "default" | "secondary" | "outline" | "success" | "warning" | "danger" | "info";

export interface TagProps {
  variant?: TagVariant;
  /** A Lucide icon drawn at 12 pt before the words. */
  icon?: IconName;
  /** What screen readers say for the close button (default "Remove"); it shows with `onClose`. */
  closeLabel?: string;
  /** Dims the tag; its close button takes no press. */
  disabled?: boolean;
  /** Names the tag; its close button is `<testID>-close`. */
  testID?: string;
  class?: string;
  /** The words. */
  children?: JSX.Element;
  /** With it, a close button follows the words. */
  onClose?: () => void;
}

/**
 * A small labelled chip after gpui-kit's tag: 24 pt high, 6 pt corners, a tint and a border in its tone. A value the
 * user picked or can remove (a filter, a keyword); `Badge`, a borderless pill, is a status.
 */
export function Tag(props: TagProps) {
  return (
    <NativeTag
      testID={props.testID}
      class={props.class}
      variant={props.variant ?? "default"}
      icon={props.icon}
      closable={props.onClose !== undefined}
      closeLabel={props.closeLabel}
      closeTestId={props.testID === undefined ? undefined : props.testID + "-close"}
      disabled={Boolean(props.disabled)}
      onClose={() => props.onClose?.()}
    >
      {props.children}
    </NativeTag>
  );
}

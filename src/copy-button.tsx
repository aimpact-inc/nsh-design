import { CopyButton as NativeCopyButton } from "nsh-design/native";

export interface CopyButtonProps {
  /** The text a press puts on the clipboard. */
  value: string;
  /** What screen readers and the tooltip say (default "Copy"). */
  label?: string;
  /** What they say while the check shows, two seconds after a copy (default "Copied"). */
  copiedLabel?: string;
  disabled?: boolean;
  /** A 36 pt target instead of 44 pt. */
  compact?: boolean;
  /** Glyph size in points (default 16). */
  size?: number;
  /** Draws the glyph in the secondary foreground. */
  quiet?: boolean;
  testID?: string;
  class?: string;
  onCopy?: (value: string) => void;
}

/** An icon button after gpui-kit's clipboard button: copies `value`, then shows a check, labelled "Copied", for two seconds. */
export function CopyButton(props: CopyButtonProps) {
  return (
    <NativeCopyButton
      testID={props.testID}
      class={props.class}
      value={props.value}
      label={props.label}
      copiedLabel={props.copiedLabel}
      disabled={Boolean(props.disabled)}
      compact={Boolean(props.compact)}
      size={props.size}
      quiet={Boolean(props.quiet)}
      onCopy={(e) => props.onCopy?.(e.value)}
    />
  );
}

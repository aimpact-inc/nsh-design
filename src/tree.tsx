import { Tree as NativeTree, type TreeItem } from "nsh-design/native";

export type { TreeItem };

export interface TreeProps {
  /** The items at the top, each with its `children`. */
  items: TreeItem[];
  /** The expanded items' ids. Omit it to let the tree keep its own. */
  expanded?: string[];
  defaultExpanded?: string[];
  /** The selected item's id (`null` for none). Omit it to let the tree keep its own. */
  selected?: string | null;
  defaultSelected?: string | null;
  /** Folder and file icons before the labels. */
  icons?: boolean;
  disabled?: boolean;
  accessibilityLabel?: string;
  testID?: string;
  /** Give it a height for its rows to scroll. */
  class?: string;
  onExpandedChange?: (expanded: string[]) => void;
  onSelectedChange?: (selected: string) => void;
  /** Return on a leaf, or a double press. */
  onAction?: (id: string) => void;
}

/** gpui-kit's Tree on `nsh/base`'s: rows with a chevron that turns, a guide per level, optional icons, the selected row filled. */
export function Tree(props: TreeProps) {
  return (
    <NativeTree
      testID={props.testID}
      class={props.class}
      items={props.items}
      expanded={props.expanded}
      defaultExpanded={props.defaultExpanded ?? []}
      selected={props.selected}
      defaultSelected={props.defaultSelected}
      icons={Boolean(props.icons)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      onExpandedChange={(e) => props.onExpandedChange?.(e.expanded)}
      onSelectedChange={(e) => props.onSelectedChange?.(e.selected)}
      onAction={(e) => props.onAction?.(e.id)}
    />
  );
}

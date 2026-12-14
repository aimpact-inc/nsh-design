// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import type { ScrollbarTheme } from "nsh/base";
import { ScrollArea as NativeScrollArea } from "nsh-design/native";

/** shadcn/ui's scroll bar: a thin rounded `border` thumb on a clear track, shown while scrolling. */
export const scrollbarTheme: ScrollbarTheme = {
  vertical: { class: "w-2.5 p-px", thumbClass: "rounded-full bg-border" },
  horizontal: { class: "h-2.5 p-px", thumbClass: "rounded-full bg-border" },
};

export interface ScrollAreaProps {
  horizontal?: boolean;
  scrollable?: boolean;
  testID?: string;
  /** The viewport's layout (`flex-1`). */
  class?: string;
  /** The content's layout (`gap-4 p-4`). */
  contentClass?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onScroll?: (offset: { x: number; y: number }) => void;
  children?: JSX.Element;
}

/** shadcn/ui's ScrollArea: NSH's `Scroll` with the kit's scroll bar. */
export function ScrollArea(props: ScrollAreaProps) {
  return (
    <NativeScrollArea
      horizontal={Boolean(props.horizontal)}
      scrollable={props.scrollable ?? true}
      testID={props.testID}
      class={props.class}
      contentClass={props.contentClass}
      ref={props.ref}
      onScroll={props.onScroll ? (e) => props.onScroll?.(e.offset) : undefined}
    >
      {props.children}
    </NativeScrollArea>
  );
}

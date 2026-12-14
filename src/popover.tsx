// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import { Popover as NativePopover } from "nsh-design/native";

export interface PopoverProps {
  /** What opens it (shadcn/ui's `PopoverTrigger asChild`). */
  trigger: JSX.Element;
  open?: boolean | null;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  onOpen?: () => void;
  onClose?: () => void;
  onCancel?: () => void;
  placement?: "top" | "bottom" | "left" | "right";
  align?: "start" | "center" | "end";
  offset?: number;
  margin?: number;
  closeOnEscape?: boolean;
  closeOnPressOutside?: boolean;
  /** External anchor element to position the popup against instead of the trigger. */
  anchor?: ViewRef | null;
  testID?: string;
  /** Width and layout of the content (`w-72` by default, as shadcn/ui's). */
  class?: string;
  /** The content (shadcn/ui's `PopoverContent`). */
  children?: JSX.Element;
}

/** shadcn/ui's Popover on `nsh/base`'s: the kit's popup surface, `p-4`, anchored to its trigger. */
export function Popover(props: PopoverProps) {
  return (
    <NativePopover
      testID={props.testID}
      open={props.open}
      defaultOpen={Boolean(props.defaultOpen)}
      placement={props.placement ?? "bottom"}
      align={props.align ?? "center"}
      offset={props.offset ?? 4}
      margin={props.margin ?? 0}
      closeOnEscape={props.closeOnEscape ?? true}
      closeOnPressOutside={props.closeOnPressOutside ?? true}
      anchor={props.anchor}
      trigger={props.trigger}
      popupClass={props.class}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onOpen={props.onOpen}
      onClose={props.onClose}
      onCancel={props.onCancel}
    >
      {props.children}
    </NativePopover>
  );
}

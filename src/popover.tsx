// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { signal, type JSX, type ViewRef } from "nsh";
import { Popover as BasePopover } from "nsh/base";
import { motion } from "./motion.ts";
import { trackOverlay } from "./overlay.ts";
import { popupSurface } from "./popup.ts";
import { cn } from "./utils.tsx";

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

/**
 * shadcn/ui's Popover on `nsh/base`'s: the kit's Rust popup surface recipe, `p-4`, anchored to its trigger at a single
 * JS slot hop (`slot_target_of` adopts trigger presses & anchor rect) with single-owner Rust `OverlayTracker`.
 */
export function Popover(props: PopoverProps) {
  const shown = signal(Boolean(props.defaultOpen));
  const controlled = () => props.open !== undefined && props.open !== null;
  trackOverlay(() => (controlled() ? Boolean(props.open) : shown()));
  return (
    <BasePopover
      testID={props.testID}
      open={controlled() ? Boolean(props.open) : undefined}
      defaultOpen={Boolean(props.defaultOpen)}
      placement={props.placement ?? "bottom"}
      align={props.align ?? "center"}
      offset={props.offset ?? 4}
      margin={props.margin ?? 0}
      closeOnEscape={props.closeOnEscape ?? true}
      closeOnPressOutside={props.closeOnPressOutside ?? true}
      anchor={props.anchor}
      trigger={props.trigger}
      popupClass={cn(popupSurface, "w-72 gap-2 p-4", props.class)}
      popupStartingClass={motion.popupHidden}
      popupEndingClass={motion.popupHidden}
      onOpenChange={(e) => {
        if (!controlled()) shown.set(e.open);
        props.onOpenChange?.(e.open);
      }}
      onOpen={props.onOpen}
      onClose={props.onClose}
      onCancel={props.onCancel}
    >
      {props.children}
    </BasePopover>
  );
}

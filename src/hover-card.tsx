// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import { HoverCard as BaseHoverCard } from "nsh/base";
import { motion } from "./motion.ts";
import { popupSurface } from "./popup.ts";
import { cn } from "./utils.tsx";

export interface HoverCardProps {
  trigger: JSX.Element;
  open?: boolean | null;
  defaultOpen?: boolean;
  openDelay?: number;
  closeDelay?: number;
  onOpenChange?: (open: boolean) => void;
  placement?: "top" | "bottom" | "left" | "right";
  align?: "start" | "center" | "end";
  offset?: number;
  testID?: string;
  /** Width and layout (`w-64` by default). */
  class?: string;
  children?: JSX.Element;
}

/**
 * shadcn/ui's HoverCard on `nsh/base`'s: a passive preview on hover/focus (never increments `overlayOpen()`), styled
 * with the kit's Rust popup surface recipe and mounted directly for single-hop `trigger` slot adoption.
 */
export function HoverCard(props: HoverCardProps) {
  const controlled = () => props.open !== undefined && props.open !== null;
  return (
    <BaseHoverCard
      testID={props.testID}
      open={controlled() ? Boolean(props.open) : undefined}
      defaultOpen={Boolean(props.defaultOpen)}
      openDelay={props.openDelay ?? 600}
      closeDelay={props.closeDelay ?? 300}
      placement={props.placement ?? "bottom"}
      align={props.align ?? "center"}
      offset={props.offset ?? 4}
      trigger={props.trigger}
      popupClass={cn(popupSurface, "w-64 gap-2 p-4", props.class)}
      popupStartingClass={motion.popupHidden}
      popupEndingClass={motion.popupHidden}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    >
      {props.children}
    </BaseHoverCard>
  );
}

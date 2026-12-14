// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import { HoverCard as NativeHoverCard } from "nsh-design/native";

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

/** shadcn/ui's HoverCard on `nsh/base`'s: a preview on hover, on the kit's popup surface. */
export function HoverCard(props: HoverCardProps) {
  return (
    <NativeHoverCard
      testID={props.testID}
      open={props.open}
      defaultOpen={Boolean(props.defaultOpen)}
      openDelay={props.openDelay ?? 600}
      closeDelay={props.closeDelay ?? 300}
      placement={props.placement ?? "bottom"}
      align={props.align ?? "center"}
      offset={props.offset ?? 4}
      trigger={props.trigger}
      popupClass={props.class}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    >
      {props.children}
    </NativeHoverCard>
  );
}

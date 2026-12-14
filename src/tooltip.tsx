// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import { Tooltip as NativeTooltip } from "nsh-design/native";

export interface TooltipProps {
  /** The tip (shadcn/ui's `TooltipContent`): short text naming what its control does. */
  content: string;
  shortcut?: string;
  placement?: "top" | "bottom" | "left" | "right";
  delay?: number;
  disabled?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  testID?: string;
  class?: string;
  /** The control it describes (shadcn/ui's `TooltipTrigger asChild`). */
  children: JSX.Element;
}

/** shadcn/ui's Tooltip: inverted (`bg-foreground`, `text-background`), `text-xs`, on hover and keyboard focus. */
export function Tooltip(props: TooltipProps) {
  if ("open" in props) {
    return (
      <NativeTooltip
        content={props.content}
        shortcut={props.shortcut}
        placement={props.placement ?? "top"}
        delay={props.delay}
        disabled={Boolean(props.disabled)}
        open={props.open}
        defaultOpen={Boolean(props.defaultOpen)}
        testID={props.testID}
        class={props.class}
        onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
      >
        {props.children}
      </NativeTooltip>
    );
  }
  return (
    <NativeTooltip
      content={props.content}
      shortcut={props.shortcut}
      placement={props.placement ?? "top"}
      delay={props.delay}
      disabled={Boolean(props.disabled)}
      defaultOpen={Boolean(props.defaultOpen)}
      testID={props.testID}
      class={props.class}
      onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
    >
      {props.children}
    </NativeTooltip>
  );
}

// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { Text, View, type JSX } from "nsh";
import { Tooltip as BaseTooltip } from "nsh/base";
import { cn } from "./utils.tsx";
import { motion } from "./motion.ts";

export interface TooltipProps {
  /** The tip (shadcn/ui's `TooltipContent`): short text naming what its control does. */
  content: string;
  shortcut?: string;
  placement?: "top" | "bottom" | "left" | "right";
  /** The control it describes (shadcn/ui's `TooltipTrigger asChild`). */
  children: JSX.Element;
}

/** shadcn/ui's Tooltip: inverted (`bg-foreground`, `text-background`), `text-xs`, on hover and keyboard focus. */
export function Tooltip(props: TooltipProps) {
  return (
    <View
      tooltip={
        <BaseTooltip
          placement={props.placement ?? "top"}
          offset={4}
          class={cn("flex-row items-center gap-3 rounded-md bg-foreground px-3 py-1.5", motion.popup)}
          startingClass={motion.popupHidden}
          endingClass={motion.popupHidden}
        >
          <Text class="text-xs text-background">{props.content}</Text>
          <If when={props.shortcut}>
            {(key) => <Text class="font-mono text-xs text-background">{key()}</Text>}
          </If>
        </BaseTooltip>
      }
    >
      {props.children}
    </View>
  );
}

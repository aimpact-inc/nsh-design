// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import {
  Collapsible as NativeCollapsible,
  CollapsibleTrigger as NativeCollapsibleTrigger,
} from "nsh-design/native";

export interface CollapsibleProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  /** Animates height reveal when `true` (default); automatically off under reduced motion. */
  reveal?: boolean;
  /** Always shown: what opens it (a `CollapsibleTrigger`) and a summary beside it. */
  trigger: JSX.Element;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  /** Shown while open, revealed with a height animation (none under reduced motion). */
  children?: JSX.Element;
}

/** shadcn/ui's Collapsible on `nsh/base`'s: unstyled, a trigger and the content it shows. */
export function Collapsible(props: CollapsibleProps) {
  if ("open" in props) {
    return (
      <NativeCollapsible
        testID={props.testID}
        class={props.class}
        ref={props.ref}
        open={Boolean(props.open)}
        disabled={Boolean(props.disabled)}
        reveal={props.reveal ?? true}
        trigger={props.trigger}
        onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
      >
        {props.children}
      </NativeCollapsible>
    );
  }
  return (
    <NativeCollapsible
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      defaultOpen={Boolean(props.defaultOpen)}
      disabled={Boolean(props.disabled)}
      reveal={props.reveal ?? true}
      trigger={props.trigger}
      onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
    >
      {props.children}
    </NativeCollapsible>
  );
}

export type CollapsibleTriggerLook = "button" | "heading";

export interface CollapsibleTriggerProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  /**
   * `button` (default): a ghost button, its chevron before the words. `heading`: a list's group heading ("Working · 2 ⌄"),
   * small muted text followed by the chevron, for groups in a sidebar.
   */
  look?: CollapsibleTriggerLook;
  children: string;
}

/** A ghost button with a chevron that turns as the content opens, exposing `expanded` to screen readers. */
export function CollapsibleTrigger(props: CollapsibleTriggerProps) {
  if ("open" in props) {
    return (
      <NativeCollapsibleTrigger
        testID={props.testID}
        class={props.class}
        ref={props.ref}
        open={Boolean(props.open)}
        look={props.look ?? "button"}
        disabled={Boolean(props.disabled)}
        label={props.children}
        accessibilityLabel={props.accessibilityLabel ?? props.children}
        onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
      />
    );
  }
  return (
    <NativeCollapsibleTrigger
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      defaultOpen={Boolean(props.defaultOpen)}
      look={props.look ?? "button"}
      disabled={Boolean(props.disabled)}
      label={props.children}
      accessibilityLabel={props.accessibilityLabel ?? props.children}
      onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
    />
  );
}

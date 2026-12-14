// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { controlDefaults } from "./controls.ts";
import { context, type JSX } from "nsh";
import {
  Card as NativeCard,
  CardAction as NativeCardAction,
  CardContent as NativeCardContent,
  CardDescription as NativeCardDescription,
  CardFooter as NativeCardFooter,
  CardHeader as NativeCardHeader,
  CardTitle as NativeCardTitle,
  Recipes,
} from "nsh-design/native";
import { renderContent } from "./utils.tsx";

/** `default` 24 pt of padding, `sm` 16 pt for dense panels, `xs` 12 pt for list cards and tiles. */
export type CardSize = "default" | "sm" | "xs";

/**
 * shadcn/ui's card, plus two kit variants: `muted` (a flat `muted` well: a figure tile, a quoted block) and `warning`
 * (outlined in `warning`: something that waits on the user, an approval).
 */
export type CardVariant = "default" | "muted" | "warning";

const CardSizeContext = context<CardSize>("default");

export interface CardProps {
  variant?: CardVariant;
  size?: CardSize;
  testID?: string;
  /** Layout only (width, direction, alignment, gaps between its own children). */
  class?: string;
  children?: JSX.Element;
}

/** Reuse the card surface on a view that has its own ref, role or layout contract. */
export function cardVariants(options: Pick<CardProps, "variant" | "size"> = {}): string {
  return Recipes.cardVariants(options.variant, options.size, controlDefaults().cardRadius);
}

/** A hairline border, light shadow, and padding determined by size. */
export function Card(props: CardProps) {
  const size = () => props.size ?? "default";
  return (
    <CardSizeContext.Provider value={size()}>
      <NativeCard
        variant={props.variant}
        size={size()}
        testID={props.testID}
        class={props.class}
      >
        {props.children}
      </NativeCard>
    </CardSizeContext.Provider>
  );
}

/**
 * The card's heading: title over description, with an optional `action` at its top end (shadcn/ui's `CardAction`). The
 * action keeps its width and the heading wraps beside it, so a long title never runs under it.
 */
export function CardHeader(props: { class?: string; action?: JSX.Element; children?: JSX.Element }) {
  // `in` tells whether the caller passed an action without building it a second time.
  if (!("action" in props)) {
    return <NativeCardHeader class={props.class}>{props.children}</NativeCardHeader>;
  }
  return (
    <NativeCardHeader action={props.action} class={props.class}>
      {props.children}
    </NativeCardHeader>
  );
}

export function CardTitle(props: { level?: number; children?: JSX.Element }) {
  const size = CardSizeContext();
  return (
    <NativeCardTitle level={props.level ?? 2} size={size}>
      {props.children}
    </NativeCardTitle>
  );
}

export function CardDescription(props: { children?: JSX.Element }) {
  return (
    <NativeCardDescription>
      {() => renderContent(props.children, "text-sm text-muted-foreground")}
    </NativeCardDescription>
  );
}

/** The header's trailing control (a button or menu), top-aligned. */
export function CardAction(props: { children?: JSX.Element }) {
  return <NativeCardAction>{props.children}</NativeCardAction>;
}

export function CardContent(props: { class?: string; children?: JSX.Element }) {
  return <NativeCardContent class={props.class}>{props.children}</NativeCardContent>;
}

export function CardFooter(props: { class?: string; children?: JSX.Element }) {
  return <NativeCardFooter class={props.class}>{props.children}</NativeCardFooter>;
}

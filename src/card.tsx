// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { controlDefaults } from "./controls.ts";
import { CARD_SIZE_CLASSES, CARD_VARIANT_CLASSES } from "./generated/controls.ts";
import { context, Text, View, type JSX } from "nsh";
import { Card as NativeCard } from "nsh-design/native";
import { cn, renderContent } from "./utils.tsx";

/** `default` 24 pt of padding, `sm` 16 pt for dense panels, `xs` 12 pt for list cards and tiles. */
export type CardSize = keyof typeof CARD_SIZE_CLASSES;

/**
 * shadcn/ui's card, plus two kit variants: `muted` (a flat `muted` well: a figure tile, a quoted block) and `warning`
 * (outlined in `warning`: something that waits on the user, an approval).
 */
export type CardVariant = keyof typeof CARD_VARIANT_CLASSES;

const VARIANT_CLASSES: Readonly<Record<CardVariant, string>> = CARD_VARIANT_CLASSES;

const SIZE_CLASSES: Readonly<Record<CardSize, string>> = CARD_SIZE_CLASSES;

const CardSizeContext = context<CardSize>("default");

export interface CardProps {
  variant?: CardVariant;
  size?: CardSize;
  testID?: string;
  /** Layout only (`flex-1`, `max-w-md`). */
  class?: string;
  children?: JSX.Element;
}

/**
 * The card surface classes for a host that owns the container element,
 * for example an interactive wrapper around a card.
 */
export function cardVariants(options: { variant?: CardVariant; size?: CardSize } = {}): string {
  const variant = options.variant ?? "default";
  const size = options.size ?? "default";
  return cn(
    controlDefaults().cardRadius === "xl" ? "rounded-xl" : "rounded-lg",
    "border",
    VARIANT_CLASSES[variant],
    SIZE_CLASSES[size],
  );
}

/** shadcn/ui's Card: `card` surface, hairline border, `shadow-sm`; `size` sets the padding and `CardTitle`'s scale. */
export function Card(props: CardProps) {
  const size = () => props.size ?? "default";
  return (
    <CardSizeContext.Provider value={size()}>
      <NativeCard
        testID={props.testID}
        variant={props.variant ?? "default"}
        size={size()}
        class={props.class}
      >
        {props.children}
      </NativeCard>
    </CardSizeContext.Provider>
  );
}

/** Holds `CardTitle` and `CardDescription`, with an optional `CardAction` aligned at the top right. */
export function CardHeader(props: { action?: JSX.Element; class?: string; children?: JSX.Element }) {
  return (
    <View class={cn("flex-row items-start justify-between gap-3", props.class)}>
      <View class="min-w-0 flex-1 gap-1.5">{props.children}</View>
      <If when={props.action !== undefined}>{props.action}</If>
    </View>
  );
}

export function CardTitle(props: { children: string }) {
  const size = CardSizeContext();
  return (
    <Text class={cn(size === "default" ? "text-base" : "text-sm", "font-semibold leading-snug text-card-foreground")}>
      {props.children}
    </Text>
  );
}

export function CardDescription(props: { children?: JSX.Element }) {
  return <View>{() => renderContent(props.children, "text-sm text-muted-foreground")}</View>;
}

/** Passed to `CardHeader`'s `action` prop: a badge or button in the header's top right corner. */
export function CardAction(props: { children?: JSX.Element }) {
  return <View class="shrink-0">{props.children}</View>;
}

export function CardContent(props: { class?: string; children?: JSX.Element }) {
  return <View class={cn("gap-3", props.class)}>{props.children}</View>;
}

export function CardFooter(props: { class?: string; children?: JSX.Element }) {
  return <View class={cn("flex-row items-center justify-end gap-2", props.class)}>{props.children}</View>;
}

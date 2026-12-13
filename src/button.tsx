// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { controlDefaults } from "./controls.ts";
import { colorClass, colorToken, destructiveText } from "./tokens.ts";
import { floatingSurface, glassMaterial } from "./material.ts";
import { refraction } from "./refraction.ts";
import { signal, type JSX, type ViewRef } from "nsh";
import { Button as BaseButton } from "nsh/base";
import { Spinner } from "./spinner.tsx";
import { cn, focusRing, Foreground, renderContent } from "./utils.tsx";
import { motion } from "./motion.ts";
import { buttonSlop } from "./touch.ts";

/**
 * shadcn/ui's variants, plus `overlay` (kit extension): a transparent hit area over a picture (a pixel scene). It draws
 * no fill, so the picture under it stays visible, and only a ring: on hover a two-tone ring, a `foreground` border inside
 * a `card` halo, so one of the two tones holds `3:1` on any pixel under it; `primary` while selected.
 */
export type ButtonVariant = "default" | "destructive" | "outline" | "secondary" | "ghost" | "link" | "overlay" | "floating";
export type ButtonSize = "default" | "xs" | "sm" | "lg" | "icon" | "icon-xs" | "icon-sm" | "icon-lg";
type Finish = ButtonVariant | "lens";

// shadcn/ui new-york v4 `buttonVariants`, split into the box (the `nsh/base` Button) and its label's color, since a
// native text takes no color from its parent.
const VARIANT_BOX: Readonly<Record<Finish, string>> = {
  // A selected box keeps the accent fill under the pointer: its label is `accent-foreground`, unreadable on `primary`.
  default: "bg-primary shadow-xs hover:bg-[color-mix(in_srgb,var(--primary)_90%,var(--foreground))] selected:hover:bg-accent dark:selected:hover:bg-accent",
  destructive:
    "bg-destructive shadow-xs hover:bg-destructive/90 selected:hover:bg-accent dark:selected:hover:bg-accent focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:focus-visible:ring-destructive/40",
  outline:
    "border border-border bg-background shadow-xs hover:bg-accent dark:border-input dark:bg-input/30 dark:hover:bg-input/50",
  secondary: "bg-secondary shadow-xs hover:bg-secondary/80",
  ghost: "hover:bg-accent dark:hover:bg-accent/50",
  // No hover fade: `opacity-80` took the link label under 4.5:1 on a row's hover wash. The underline marks it.
  link: "",
  overlay: "border-2 hover:border-foreground hover:ring-2 hover:ring-card selected:border-primary",
  get floating() { return cn("rounded-full hover:border-ring", floatingSurface()); },
  // The shader samples through this box. Don't also blur or tint its input.
  lens: "rounded-full hover:border-ring shadow-sm",
};

const VARIANT_TEXT: Readonly<Record<Finish, string>> = {
  default: "text-primary-foreground",
  get destructive() { return destructiveText(); },
  outline: "text-foreground",
  secondary: "text-secondary-foreground",
  ghost: "text-foreground",
  link: "text-link underline",
  overlay: "text-foreground",
  get floating() {
    return glassMaterial() === "solid" ? "text-card-foreground" : this.lens;
  },
  get lens() { return colorClass("text", "glass-foreground", "text-card-foreground"); },
};

const SIZE_BOX: Readonly<Record<ButtonSize, string>> = {
  default: "h-9 px-4 gap-2",
  xs: "h-6 px-2 gap-1",
  sm: "h-8 px-3 gap-1.5",
  lg: "h-10 px-6 gap-2",
  icon: "size-9",
  "icon-xs": "size-6",
  "icon-sm": "size-8",
  "icon-lg": "size-10",
};

/** shadcn/ui's `buttonVariants`: the box classes of a button, for a trigger that is not a `Button` itself. */
export function buttonVariants(options: { variant?: ButtonVariant; size?: ButtonSize } = {}): string {
  return box(options.variant ?? "default", options.size ?? "default");
}

function box(variant: Finish, size: ButtonSize) {
  return cn(
    "flex-row shrink-0 items-center justify-center rounded-md border border-transparent",
    variant === "link" || variant === "overlay" ? "" : motion.press,
    motion.color,
    focusRing,
    SIZE_BOX[size],
    VARIANT_BOX[variant],
    variant === "overlay" ? "" : "selected:bg-accent",
    "disabled:opacity-50",
    // A host may need extra contrast in dark mode.
    // A link keeps `accent`, since its `link` text on `input` falls below 4.5:1.
    variant !== "link" && variant !== "overlay" && controlDefaults().darkSelection === "input" && "dark:selected:bg-input",
  );
}

function variantText(variant: Finish, selected = false): string {
  if (selected && (variant === "default" || variant === "destructive" || variant === "floating")) {
    return "text-accent-foreground";
  }
  return VARIANT_TEXT[variant];
}

/** The label classes of a button: its variant's color, at its size. */
export function buttonText(options: { variant?: ButtonVariant; size?: ButtonSize; selected?: boolean } = {}): string {
  return label(options.size ?? "default", variantText(options.variant ?? "default", Boolean(options.selected)));
}

function label(size: ButtonSize, foreground: string) {
  return cn(size === "xs" ? "text-xs" : "text-sm", "font-medium", foreground);
}

export interface ButtonProps {
  variant?: ButtonVariant;
  size?: ButtonSize;
  disabled?: boolean;
  /** Work it started is going on: a `Spinner` before the label, the button disabled. */
  loading?: boolean;
  /** Shown as chosen (what it opens is open, or it is the current one of a few). */
  selected?: boolean;
  /** For a button that shows something (a disclosure, a menu): whether it is shown now (`aria-expanded`). */
  expanded?: boolean;
  /** It opens a menu or popover (`aria-haspopup`); `expanded` then says whether it is open. */
  hasPopup?: boolean;
  /** `link` for a button that opens a page outside the app (a URL, an issue on GitHub; shadcn/ui's `<Button asChild><a>`): screen readers list it with the links. */
  role?: "button" | "link";
  /** Required for the icon sizes, which have no text to read. */
  accessibilityLabel?: string;
  accessibilityHint?: string;
  testID?: string;
  /** How far outside its bounds a press still counts. On phones 4 pt by default (none for `overlay`, whose box is exact). */
  hitSlop?: number;
  /** Layout only (width, flex, margin): the look comes from `variant` and `size`. */
  class?: string;
  /** Forwarded to the base button, so that an owner can give it the focus back. */
  ref?: ViewRef | ((node: ViewRef) => void);
  onPress?: () => void;
  /** Reports when the floating lens of `nsh-design/liquid` starts or stops drawing. */
  onRefractionChange?: (active: boolean) => void;
  /** Text, a Lucide `Icon`, or both (`<Icon name="plus" />Add`). */
  children?: JSX.Element;
}

/**
 * shadcn/ui's Button on `nsh/base`'s `Button`, which owns press, focus, keyboard and accessibility. The default cursor,
 * never `cursor-pointer` (NSH Design Guides: a pointing hand is for links).
 */
export function Button(props: ButtonProps) {
  const variant = () => props.variant ?? "default";
  const size = () => props.size ?? "default";
  const selected = () => Boolean(props.selected);
  const ready = signal(false);
  const lens = () => variant() === "floating" && !selected() ? refraction() : undefined;
  const finish = () => ready() && lens() ? "lens" : variant();
  const foreground = () => variantText(finish(), selected());
  function setActive(next: boolean) {
    if (ready() === next) return;
    ready.set(next);
    props.onRefractionChange?.(next);
  }
  return (
    <BaseButton
      testID={props.testID}
      disabled={Boolean(props.disabled || props.loading)}
      busy={Boolean(props.loading)}
      selected={selected()}
      expanded={props.expanded}
      hasPopup={props.hasPopup}
      role={props.role}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      hitSlop={props.hitSlop ?? (variant() === "overlay" ? undefined : buttonSlop)}
      onPress={props.onPress}
      ref={props.ref}
      style={variant() === "floating" && glassMaterial() === "native"
        ? { glassTintColor: colorToken("glass-native-tint", "") || undefined } : undefined}
      class={cn(box(finish(), size()), props.class)}
    >
      <If when={lens()}>{layer => { const { Layer } = layer(); return <Layer onActive={setActive} />; }}</If>
      <Foreground.Provider value={foreground}>
        <If when={props.loading}>
          <Spinner />
        </If>
        {() => renderContent(props.children, label(size(), foreground()))}
      </Foreground.Provider>
    </BaseButton>
  );
}

// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { controlDefaults } from "./controls.ts";
import { BUTTON_SIZE_CLASSES, BUTTON_VARIANT_NAMES } from "./generated/controls.ts";
import { colorClass, destructiveText } from "./tokens.ts";
import { floatingSurface, glassMaterial } from "./material.ts";
import { refraction } from "./refraction.ts";
import { signal, type JSX, type ViewRef } from "nsh";
import { Button as NativeButton } from "nsh-design/native";
import { cn, focusRing, Foreground, renderContent } from "./utils.tsx";
import { motion } from "./motion.ts";

/**
 * shadcn/ui's variants, plus `overlay` (kit extension): a transparent hit area over a picture (a pixel scene). It draws
 * no fill, so the picture under it stays visible, and only a ring: on hover a two-tone ring, a `foreground` border inside
 * a `card` halo, so one of the two tones holds `3:1` on any pixel under it; `primary` while selected.
 */
export type ButtonVariant = (typeof BUTTON_VARIANT_NAMES)[number];
export type ButtonSize = keyof typeof BUTTON_SIZE_CLASSES;
type Finish = ButtonVariant | "lens";

// Tailwind class recipes kept for host triggers that are not a `Button` itself (`buttonVariants`, `buttonText`).
const VARIANT_BOX: Readonly<Record<Finish, string>> = {
  default: "bg-primary shadow-xs hover:bg-[color-mix(in_srgb,var(--primary)_90%,var(--foreground))] selected:hover:bg-accent dark:selected:hover:bg-accent",
  destructive:
    "bg-destructive shadow-xs hover:bg-destructive/90 selected:hover:bg-accent dark:selected:hover:bg-accent focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:focus-visible:ring-destructive/40",
  outline:
    "border border-border bg-background shadow-xs hover:bg-accent dark:border-input dark:bg-input/30 dark:hover:bg-input/50",
  secondary: "bg-secondary shadow-xs hover:bg-secondary/80",
  ghost: "hover:bg-accent dark:hover:bg-accent/50",
  link: "",
  overlay: "border-2 hover:border-foreground hover:ring-2 hover:ring-card selected:border-primary",
  get floating() { return cn("rounded-full hover:border-ring", floatingSurface()); },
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

const SIZE_BOX: Readonly<Record<ButtonSize, string>> = BUTTON_SIZE_CLASSES;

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
 * Thin TSX adapter over the native Rust `Button` (`nsh-design/native`), preserving
 * `Foreground`, `renderContent`, and the opt-in `nsh-design/liquid` floating lens slot.
 */
export function Button(props: ButtonProps) {
  const variant = () => props.variant ?? "default";
  const size = () => props.size ?? "default";
  const selected = () => Boolean(props.selected);
  const ready = signal(false);
  const lens = () => variant() === "floating" && !selected() ? refraction() : undefined;
  const lensActive = () => Boolean(ready() && lens());
  const finish = () => lensActive() ? "lens" : variant();
  const foreground = () => variantText(finish(), selected());
  function setActive(next: boolean) {
    if (ready() === next) return;
    ready.set(next);
    props.onRefractionChange?.(next);
  }
  return (
    <NativeButton
      testID={props.testID}
      variant={variant()}
      size={size()}
      disabled={Boolean(props.disabled)}
      loading={Boolean(props.loading)}
      selected={selected()}
      expanded={props.expanded}
      hasPopup={props.hasPopup}
      role={props.role}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      hitSlop={props.hitSlop}
      lensActive={lensActive()}
      onPress={props.onPress}
      ref={props.ref}
      class={props.class}
      backdrop={
        variant() === "floating"
          ? <If when={lens()}>{layer => { const { Layer } = layer(); return <Layer onActive={setActive} />; }}</If>
          : undefined
      }
    >
      <Foreground.Provider value={foreground}>
        {() => renderContent(props.children, label(size(), foreground()))}
      </Foreground.Provider>
    </NativeButton>
  );
}

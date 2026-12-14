// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { signal, type JSX, type ViewRef } from "nsh";
import { Button as NativeButton, Recipes } from "nsh-design/native";
import { controlDefaults } from "./controls.ts";
import { floatingSurface, glassMaterial } from "./material.ts";
import { refraction } from "./refraction.ts";
import { colorClass, destructiveText } from "./tokens.ts";
import { Foreground, renderContent, uiStrings } from "./utils.tsx";

/**
 * shadcn/ui's variants, plus `overlay` (kit extension): a transparent hit area over a picture (a pixel scene). It draws
 * no fill, so the picture under it stays visible, and only a ring: on hover a two-tone ring, a `foreground` border inside
 * a `card` halo, so one of the two tones holds `3:1` on any pixel under it; `primary` while selected.
 */
export type ButtonVariant = "default" | "destructive" | "outline" | "secondary" | "ghost" | "link" | "overlay" | "floating";
export type ButtonSize = "default" | "xs" | "sm" | "lg" | "icon" | "icon-xs" | "icon-sm" | "icon-lg";

/** shadcn/ui's `buttonVariants`: the box classes of a button, for a trigger that is not a `Button` itself. */
export function buttonVariants(options: { variant?: ButtonVariant; size?: ButtonSize } = {}): string {
  return Recipes.buttonVariants(
    options.variant ?? null,
    options.size ?? null,
    controlDefaults().darkSelection ?? null,
    floatingSurface(),
  );
}

/** The label classes of a button: its variant's color, at its size. */
export function buttonText(options: { variant?: ButtonVariant; size?: ButtonSize; selected?: boolean } = {}): string {
  const glassFg = colorClass("text", "glass-foreground", "text-card-foreground");
  return Recipes.buttonText(
    options.variant ?? null,
    options.size ?? null,
    false,
    Boolean(options.selected),
    glassMaterial(),
    glassFg,
    destructiveText(),
  );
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
  const lens = () => (variant() === "floating" && !selected() ? refraction() : undefined);
  const refractionActive = () => Boolean(ready() && lens());
  const glassFg = () => colorClass("text", "glass-foreground", "text-card-foreground");
  const foreground = () =>
    Recipes.buttonForeground(
      variant(),
      refractionActive(),
      selected(),
      glassMaterial(),
      glassFg(),
      destructiveText(),
    );
  const labelClass = () =>
    Recipes.buttonText(
      variant(),
      size(),
      refractionActive(),
      selected(),
      glassMaterial(),
      glassFg(),
      destructiveText(),
    );
  function setActive(next: boolean) {
    if (ready() === next) return;
    ready.set(next);
    props.onRefractionChange?.(next);
  }
  return (
    <NativeButton
      variant={variant()}
      size={size()}
      disabled={props.disabled}
      loading={props.loading}
      loadingLabel={props.loading ? uiStrings().loading : undefined}
      selected={selected()}
      expanded={props.expanded}
      hasPopup={props.hasPopup}
      role={props.role}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityHint={props.accessibilityHint}
      hitSlop={props.hitSlop}
      refractionActive={refractionActive()}
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      onPress={props.onPress}
      backdrop={
        variant() === "floating" ? (
          <If when={lens()}>
            {layer => {
              const { Layer } = layer();
              return <Layer onActive={setActive} />;
            }}
          </If>
        ) : undefined
      }
    >
      <Foreground.Provider value={foreground}>
        {() => renderContent(props.children, labelClass())}
      </Foreground.Provider>
    </NativeButton>
  );
}

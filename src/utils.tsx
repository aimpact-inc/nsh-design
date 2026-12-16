// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, context, effect, signal, Text, untracked, type JSX } from "nsh";
import { DesignRuntime } from "nsh-design/native";

/** Joins the truthy class strings (shadcn/ui's `cn`, without tailwind-merge: a kit component's classes never collide). */
export function cn(...parts: (string | false | null | undefined)[]): string {
  return parts.filter((part): part is string => typeof part === "string" && part.length > 0).join(" ");
}

/**
 * shadcn/ui's focus ring (`focus-visible:ring-[3px] focus-visible:ring-ring/50`, the border taking `ring`): drawn
 * outside the control, so a translucent fill stays intact.
 */
export const focusRing = "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

/** The same ring on a box while the field inside it has the focus (`InputGroup`). */
export const focusWithinRing = "focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50";

/**
 * The color of the text and icons inside a control, which a component gives what it renders: `Icon` without a color of
 * its own takes it, as shadcn/ui's `[&_svg]` rules color an icon after the button's text. An accessor, so an icon follows
 * its control when the control's state (a button's variant, a tab's selection) changes.
 */
export const Foreground = context<() => string>(() => "text-foreground");

/** Text the kit says itself (close buttons, placeholders, the spinner): English until the app supplies its own. */
export interface UiStrings {
  close: string;
  loading: string;
  select: string;
  dismiss: (title: string) => string;
}

const ENGLISH: UiStrings = {
  close: "Close",
  loading: "Loading",
  select: "Select an option",
  dismiss: (title) => `Dismiss ${title}`,
};

const strings = signal<{ read: () => UiStrings }>({ read: () => ENGLISH });
let syncingUiStrings = false;

/** The app's words for the kit's own text; a function, so a language change follows reactively. */
export function setUiStrings(next: () => UiStrings): void {
  strings.set({ read: next });
  if (!syncingUiStrings) {
    syncingUiStrings = true;
    effect(() => {
      const current = strings().read();
      untracked(() => DesignRuntime.setUiStrings(current.close, current.loading, current.select));
    });
    cleanup(() => {
      syncingUiStrings = false;
    });
  }
}

/** The kit's own text in the app's language. */
export function uiStrings(): UiStrings {
  return strings().read();
}

/**
 * A control's content: text (a string or number, or an expression giving one) becomes a `Text` in `textClass`;
 * elements pass through. Lets a caller write `<Button><Icon name="plus" />Add</Button>` as in shadcn/ui.
 */
export function renderContent(children: JSX.Element, textClass: string): JSX.Element {
  if (typeof children === "string" || typeof children === "number") {
    return <Text class={textClass}>{String(children)}</Text>;
  }
  if (typeof children === "function") {
    const read = children as () => JSX.Element;
    return () => renderContent(read(), textClass);
  }
  if (Array.isArray(children)) {
    return children.map((child) => renderContent(child, textClass));
  }
  return children;
}

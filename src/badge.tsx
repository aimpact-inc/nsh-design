// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX } from "nsh";
import {
  Badge as NativeBadge,
  Recipes,
  StatusIcon as NativeStatusIcon,
} from "nsh-design/native";
import { controlDefaults } from "./controls.ts";
import { destructiveText } from "./tokens.ts";
import { Foreground, renderContent } from "./utils.tsx";

/**
 * shadcn/ui's badge variants (`ghost`: no fill and no inset, muted, for a status that needs nothing from the user), plus
 * `success`, `warning`, `danger` and `info` (the kit's status tones: a `/15` tint of the theme's `success` / `warning` /
 * `destructive` / `info` with the words in the text step). `danger` is the tinted status beside `success` and `warning`;
 * `destructive` stays shadcn/ui's filled pill. A status pill always pairs its color with words, and a glyph or icon
 * where it can.
 */
export type BadgeVariant =
  | "default"
  | "secondary"
  | "destructive"
  | "outline"
  | "ghost"
  | "success"
  | "warning"
  | "danger"
  | "info";

export interface BadgeProps {
  variant?: BadgeVariant;
  /**
   * What a screen reader reads instead of the text: the words of a status badge without its glyph (`▲ signed out` is
   * read "signed out"), or what a bare count counts.
   */
  accessibilityLabel?: string;
  testID?: string;
  /**
   * It sits over a picture (a pixel scene, kit extension): an opaque `card` pill lies under its fill, so its text holds
   * its contrast whatever pixels lie under it. `testID` names the badge; the pill under it is `<testID>-underlay`.
   */
  overPicture?: boolean;
  /** Layout only. */
  class?: string;
  /** Text, optionally led by a Lucide `Icon` (drawn at `size-3`) or a status glyph. */
  children?: JSX.Element;
}

/** shadcn/ui's Badge: a small pill of text, read as one element. */
export function Badge(props: BadgeProps) {
  const variant = () => props.variant ?? "default";
  const iconForeground = () =>
    Recipes.badgeIconForeground(variant(), controlDefaults().statusColors ?? null, destructiveText());
  const textClass = () =>
    Recipes.badgeText(variant(), controlDefaults().statusColors ?? null, destructiveText());
  return (
    <NativeBadge
      variant={variant()}
      overPicture={props.overPicture}
      badgeTestId={props.testID}
      accessibilityLabel={props.accessibilityLabel}
      class={props.class}
    >
      <Foreground.Provider value={iconForeground}>
        {() => renderContent(props.children, textClass())}
      </Foreground.Provider>
    </NativeBadge>
  );
}

/**
 * A status mark (kit extension): a Lucide icon in the status's text step, so it holds `4.5:1` where a filled dot would
 * not (the `warning` fill is under `3:1`). `success`, `warning`, `destructive` and `info` are the badge tones; `accent`
 * asks for the user (brand text); `muted` is a settled or idle state; `unknown` is a state not read, a dashed ring.
 */
export type StatusTone = "success" | "warning" | "destructive" | "info" | "accent" | "muted" | "unknown";

export interface StatusIconProps {
  tone: StatusTone;
  /** Read by screen readers; without one the mark is decorative, its words beside it. */
  accessibilityLabel?: string;
  testID?: string;
}

/** A status mark beside its words, never alone: `size-3.5`, the tone's icon in the tone's text step. */
export function StatusIcon(props: StatusIconProps) {
  return (
    <NativeStatusIcon
      tone={props.tone}
      accessibilityLabel={props.accessibilityLabel}
      testID={props.testID}
    />
  );
}

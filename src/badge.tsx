// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { statusText } from "./controls.ts";
import { BADGE_VARIANT_BOX_CLASSES, STATUS_ICON_TONES } from "./generated/controls.ts";
import { destructiveText } from "./tokens.ts";
import { type JSX } from "nsh";
import { Badge as NativeBadge, StatusIcon as NativeStatusIcon } from "nsh-design/native";
import { cn, Foreground, renderContent } from "./utils.tsx";

/**
 * shadcn/ui's badge variants (`ghost`: no fill and no inset, muted, for a status that needs nothing from the user), plus
 * `success`, `warning`, `danger` and `info` (the kit's status tones: a `/15` tint of the theme's `success` / `warning` /
 * `destructive` / `info` with the words in the text step). `danger` is the tinted status beside `success` and `warning`;
 * `destructive` stays shadcn/ui's filled pill. A status pill always pairs its color with words, and a glyph or icon
 * where it can.
 */
export type BadgeVariant = keyof typeof BADGE_VARIANT_BOX_CLASSES;

const VARIANT_TEXT: Readonly<Record<BadgeVariant, string>> = {
  default: "text-primary-foreground",
  secondary: "text-secondary-foreground",
  get destructive() { return destructiveText(); },
  outline: "text-foreground",
  ghost: "text-muted-foreground",
  get success() { return statusText().success; },
  get warning() { return statusText().warning; },
  get danger() { return statusText().danger; },
  get info() { return statusText().info; },
};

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
  const rootTestID = () =>
    props.overPicture
      ? (props.testID === undefined ? undefined : `${props.testID}-underlay`)
      : props.testID;

  return (
    <NativeBadge
      testID={rootTestID()}
      pillTestID={props.overPicture ? props.testID : undefined}
      variant={variant()}
      accessibilityLabel={props.accessibilityLabel}
      overPicture={props.overPicture}
      class={props.class}
    >
      <Foreground.Provider value={() => cn("size-3", VARIANT_TEXT[variant()])}>
        {() => renderContent(props.children, cn("text-xs font-medium leading-snug", VARIANT_TEXT[variant()]))}
      </Foreground.Provider>
    </NativeBadge>
  );
}

/**
 * A status mark (kit extension): a Lucide icon in the status's text step, so it holds `4.5:1` where a filled dot would
 * not (the `warning` fill is under `3:1`). `success`, `warning`, `destructive` and `info` are the badge tones; `accent`
 * asks for the user (brand text); `muted` is a settled or idle state; `unknown` is a state not read, a dashed ring.
 */
export type StatusTone = keyof typeof STATUS_ICON_TONES;

export interface StatusIconProps {
  tone: StatusTone;
  /** What a screen reader says, when the icon stands alone rather than beside a label that already names the state. */
  accessibilityLabel?: string;
  testID?: string;
}

/** A 14 pt status icon, decorative unless `accessibilityLabel` is set. */
export function StatusIcon(props: StatusIconProps) {
  return (
    <NativeStatusIcon
      testID={props.testID}
      tone={props.tone}
      accessibilityLabel={props.accessibilityLabel}
    />
  );
}

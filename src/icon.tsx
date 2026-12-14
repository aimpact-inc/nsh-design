// Adapted for NSH Design from byok-sdk, repo-harness and nsh-dev-ui. See NOTICE.
import { Icon as NativeIcon } from "nsh-design/native";
import { shapes } from "./generated/lucide.ts";
import { cn, Foreground } from "./utils.tsx";

/** Any bundled Lucide icon name (kebab-case, matching lucide.dev). */
export type IconName = keyof typeof shapes;

/** Enumerate only when the icon picker is used. Eager enumeration retains all SVG strings in minimal bundles. */
export function iconNames(): readonly IconName[] {
  return Object.keys(shapes) as IconName[];
}

export interface IconProps {
  name: IconName;
  /** Square icon size in points. Overrides the default `size-4` and any class sizing when set. */
  size?: number;
  /** Size (`size-4` by default) and tint (`text-*`, `tint-*`, or the enclosing control's `Foreground`). */
  class?: string;
  /** What a screen reader says; leave unset when the icon sits beside text that already names it. */
  accessibilityLabel?: string;
  testID?: string;
}

/** Normalizes legacy `tint-*` color utilities to `text-*` so native `currentColor` SVGs inherit them. */
function normalizeTint(value: string | undefined): string | undefined {
  if (!value) return undefined;
  return value.replace(/(^|\s)((?:[a-z0-9-]+:)*)tint-/g, "$1$2text-");
}

const COLOR_TOKEN = /(^|:)(?:text|tint)-/;
const DIMENSION_TOKEN = /^(?:size|w|h)-/;

/**
 * A Lucide icon rendered natively via `svg` with `currentColor` inheritance.
 * Defaults to 16 pt (`size-4`) and inherits its enclosing control's `Foreground` unless overridden.
 */
export function Icon(props: IconProps) {
  const foreground = Foreground();
  const classes = () => {
    const own = normalizeTint(props.class) ?? "";
    const ownList = own ? own.split(/\s+/) : [];
    const inheritsColor = !ownList.some(c => COLOR_TOKEN.test(c));
    const inheritsSize = props.size === undefined && !ownList.some(c => DIMENSION_TOKEN.test(c));
    const inherited = foreground().split(/\s+/).filter(c => {
      if (!c) return false;
      if (DIMENSION_TOKEN.test(c)) return inheritsSize;
      return !COLOR_TOKEN.test(c) || inheritsColor;
    });
    return cn(normalizeTint(inherited.join(" ")), own) || undefined;
  };
  return (
    <NativeIcon
      testID={props.testID}
      name={props.name}
      size={props.size}
      accessibilityLabel={props.accessibilityLabel}
      class={classes()}
    />
  );
}

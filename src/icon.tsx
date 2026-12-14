// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { cn, Foreground } from "./utils.tsx";
import { Image } from "nsh";
import { iconStrokeWidth, iconViewBox, shapes } from "./generated/lucide.ts";

const urls = new Map<IconName, string>();

function iconURL(name: IconName) {
  const existing = urls.get(name);
  if (existing) return existing;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="${iconViewBox}" fill="none" stroke="#000" stroke-width="${iconStrokeWidth}" stroke-linecap="round" stroke-linejoin="round">${shapes[name]}</svg>`;
  const url = "data:image/svg+xml," + encodeURIComponent(svg);
  urls.set(name, url);
  return url;
}

export type IconName = keyof typeof shapes;
/** Enumerate only when the icon picker is used. Eager enumeration retains all
 * SVG strings in bundles that only import text and code components. */
export function iconNames(): readonly IconName[] {
  return Object.keys(shapes) as IconName[];
}

export interface IconProps {
  name: IconName;
  /** Color via text-* or tint-* tokens. Decorative by default. */
  class?: string;
  size?: number;
  accessibilityLabel?: string;
  testID?: string;
}

/** Explicit size wins over the class. Untinted glyphs follow their control reactively. */
export function Icon(props: IconProps) {
  const foreground = Foreground();
  const classes = () => {
    const own = props.class ?? "";
    const color = /(^|:)(?:text|tint)-/;
    const dimension = /^(?:size|w|h)-/;
    const classes = own.split(/\s+/);
    const inheritsColor = !classes.some(c => color.test(c));
    const inheritsSize = props.size === undefined && !classes.some(c => dimension.test(c));
    const inherited = foreground().split(/\s+/).filter(c => {
      if (dimension.test(c)) return inheritsSize;
      return !color.test(c) || inheritsColor;
    });
    const size = inheritsSize && !inherited.some(c => dimension.test(c)) && "size-4";
    return cn("shrink-0", size, ...inherited, own).replace(/(^|[\s:])text-/g, "$1tint-");
  };
  return (
    <Image
      src={iconURL(props.name)}
      testID={props.testID}
      fadeDuration={0}
      accessible={Boolean(props.accessibilityLabel)}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityElementsHidden={!props.accessibilityLabel}
      class={classes()}
      style={props.size === undefined ? { pointerEvents: "none" } : {
        pointerEvents: "none", width: props.size, height: props.size,
      }}
    />
  );
}

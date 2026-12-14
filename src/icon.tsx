// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { DesignRuntime, Icon as NativeIcon } from "nsh-design/native";
import type { shapes } from "./generated/lucide.ts";
import { Foreground } from "./utils.tsx";

export type IconName = keyof typeof shapes;

/** Enumerate only when the icon picker is used. Eager enumeration retains all
 * SVG strings in bundles that only import text and code components. */
export function iconNames(): readonly IconName[] {
  return DesignRuntime.iconNames() as readonly IconName[];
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
  return (
    <NativeIcon
      name={props.name}
      size={props.size}
      iconClass={props.class}
      inheritedClass={foreground()}
      accessibilityLabel={props.accessibilityLabel}
      testID={props.testID}
    />
  );
}

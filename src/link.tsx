import { type JSX } from "nsh";
import { Link as NativeLink } from "nsh-design/native";

export interface LinkProps {
  /** Where it goes: a URL (opened by the system) or a path of the app's (only reported to `onOpen`). */
  href?: string;
  /** What the destination is called, shown above it in the hint over the link. */
  title?: string;
  /** `system` (default: a URL opens outside the app) or `app` (only `onOpen` opens it). */
  openWith?: "system" | "app";
  /** `default` (the theme's `brand-text` color) or `muted` (turns to the foreground under the pointer). */
  variant?: "default" | "muted";
  /** Underlined at rest too, not only under the pointer (a link in running text). */
  underline?: boolean;
  /** Ends with Lucide's `external-link` glyph: it leaves the app. */
  external?: boolean;
  disabled?: boolean;
  /** What screen readers say when the words are not enough. */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  children?: JSX.Element;
  onOpen?: (href: string) => void;
  onPress?: () => void;
}

/** A text link on `nsh/base`'s Link, after gpui-kit's: the brand text color or muted, underlined under the pointer. */
export function Link(props: LinkProps) {
  return (
    <NativeLink
      testID={props.testID}
      class={props.class}
      href={props.href}
      title={props.title}
      openWith={props.openWith ?? "system"}
      variant={props.variant ?? "default"}
      underline={Boolean(props.underline)}
      external={Boolean(props.external)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      onOpen={(e) => props.onOpen?.(e.href)}
      onPress={() => props.onPress?.()}
    >
      {props.children}
    </NativeLink>
  );
}

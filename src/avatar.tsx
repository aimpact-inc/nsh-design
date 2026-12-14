// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ImageAsset, type ViewRef } from "nsh";
import { Avatar as NativeAvatar } from "nsh-design/native";

export type AvatarSize = "xs" | "md";

export interface AvatarProps {
  /** Its initials are the fallback while the image loads, or without one. */
  name: string;
  src?: string | ImageAsset | null;
  /** Milliseconds to wait before showing initials while `src` loads (`Infinity` skips the flash for bundled assets). */
  fallbackDelay?: number;
  /** `md` (`size-8`) by default; `xs` (`size-5`) scales the fallback initials down for compact rows. */
  size?: AvatarSize;
  /** `size-8` by default; `size-6` / `size-10` / `size-12` and so on. */
  class?: string;
  accessibilityLabel?: string;
  testID?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
}

/** shadcn/ui's Avatar (image with an initials fallback) on `nsh/base`'s: round, `bg-muted` behind the initials. */
export function Avatar(props: AvatarProps) {
  return (
    <NativeAvatar
      testID={props.testID}
      name={props.name}
      src={props.src}
      fallbackDelay={props.fallbackDelay}
      size={props.size ?? "md"}
      accessibilityLabel={props.accessibilityLabel}
      class={props.class}
      ref={props.ref}
    />
  );
}

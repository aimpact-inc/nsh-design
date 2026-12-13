// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, platform, Text, View, type JSX, type ViewRef } from "nsh";
import { controlDefaults } from "./controls.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { ModalLayer } from "./modal.tsx";
import { trackOverlay } from "./overlay.ts";
import { touchSlop } from "./touch.ts";
import { cn, uiStrings } from "./utils.tsx";

export interface SheetProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  side?: "right" | "left" | "bottom" | "top";
  /** What screen readers call it: its title. */
  accessibilityLabel: string;
  testID?: string;
  /** Width (`w-80` on the sides by default). */
  class?: string;
  /** A `SheetHeader`, the body, a `SheetFooter`. */
  children?: JSX.Element;
}

/** Where the panel sits in the layer, and the border on its inner edge. */
const SIDES = {
  right: { layer: "flex-row justify-end", panel: "h-full w-80 border-l" },
  left: { layer: "flex-row justify-start", panel: "h-full w-80 border-r" },
  bottom: { layer: "justify-end", panel: "w-full border-t" },
  top: { layer: "justify-start", panel: "w-full border-b" },
} as const;

/** On phones the panel fills to the screen's edges and keeps its content clear of the notch and the home indicator. */
const SAFE_AREA = {
  right: "pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pr-[env(safe-area-inset-right)]",
  left: "pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]",
  bottom: "pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]",
  top: "pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]",
} as const;

/** The same for the ✕, which the panel's padding does not move. */
const CLOSE_SAFE_AREA = {
  right: "mt-[env(safe-area-inset-top)] mr-[env(safe-area-inset-right)]",
  left: "mt-[env(safe-area-inset-top)]",
  bottom: "mr-[env(safe-area-inset-right)]",
  top: "mt-[env(safe-area-inset-top)] mr-[env(safe-area-inset-right)]",
} as const;

/**
 * shadcn/ui's Sheet: a `background` panel at an edge, `shadow-lg`, a ✕ at the top right, on the kit's `ModalLayer` (its
 * backdrop is hidden from screen readers, which `nsh/base`'s `Sheet` backdrop is not). Its ✕ takes the focus as it
 * opens; Escape and a press on the backdrop close it.
 */
export function Sheet(props: SheetProps) {
  trackOverlay(() => props.open);
  const edge = () => props.side ?? "right";
  const side = () => SIDES[edge()];
  const close = () => props.onOpenChange(false);
  let closeButton: ViewRef | undefined;
  cleanup(() => {
    closeButton = undefined;
  });
  return (
    <ModalLayer
      testID={props.testID}
      open={props.open}
      closeOnEscape
      accessibilityLabel={props.accessibilityLabel}
      class={side().layer}
      onOpen={() => closeButton?.focus()}
      onDismiss={close}
      onBackdropPress={close}
    >
      <View class={cn("gap-4 border-border bg-background shadow-lg", side().panel, !platform.desktop && SAFE_AREA[edge()], props.class)}>
        {/* The ✕ comes first in the focus order, before the content, and sits over its top right corner. */}
        <View class={cn("absolute right-3 top-3 z-10", !platform.desktop && CLOSE_SAFE_AREA[edge()])}>
          <Button
            testID={props.testID === undefined ? undefined : `${props.testID}-close`}
            variant="ghost"
            size="icon-sm"
            hitSlop={touchSlop(32)}
            accessibilityLabel={uiStrings().close}
            ref={(node) => {
              closeButton = node;
            }}
            onPress={close}
          >
            <Icon name="x" class="text-muted-foreground" />
          </Button>
        </View>
        {props.children}
      </View>
    </ModalLayer>
  );
}

export function SheetHeader(props: { children?: JSX.Element }) {
  return <View class="gap-1.5 p-4 pr-12">{props.children}</View>;
}

export function SheetTitle(props: { children: string }) {
  return (
    <Text role="header" accessibilityLevel={2} class={`${controlDefaults().titleFont ?? ""} text-base font-semibold text-foreground`}>
      {props.children}
    </Text>
  );
}

export function SheetDescription(props: { children: string }) {
  return <Text class="text-sm text-muted-foreground">{props.children}</Text>;
}

/** The body between header and footer, filling the panel. */
export function SheetContent(props: { class?: string; children?: JSX.Element }) {
  return <View class={cn("flex-1 gap-3 px-4", props.class)}>{props.children}</View>;
}

export function SheetFooter(props: { children?: JSX.Element }) {
  return <View class="gap-2 p-4">{props.children}</View>;
}

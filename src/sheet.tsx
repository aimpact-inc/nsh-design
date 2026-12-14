// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, type JSX, type ViewRef } from "nsh";
import {
  Sheet as NativeSheet,
  SheetContent as NativeSheetContent,
  SheetDescription as NativeSheetDescription,
  SheetFooter as NativeSheetFooter,
  SheetHeader as NativeSheetHeader,
  SheetTitle as NativeSheetTitle,
  type SheetRef,
} from "nsh-design/native";

export interface SheetProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  side?: "right" | "left" | "bottom" | "top";
  /** What screen readers call it: its title. */
  accessibilityLabel: string;
  /** Optional accessible description announced alongside the sheet's title. */
  accessibilityDescription?: string;
  /** Escape, the close button and (unless `closeOnBackdropPress` is false) the backdrop close it only while true. Default true. */
  dismissible?: boolean;
  /** A press on the backdrop closes the sheet while true. Default true. */
  closeOnBackdropPress?: boolean;
  /** The control to focus once it opens (else its close button). */
  initialFocusRef?: () => ViewRef | undefined;
  /** Gives the focus back to the opener after it closes. */
  onReturnFocus?: () => void;
  testID?: string;
  /** Width (`w-80` on the sides by default). */
  class?: string;
  /** A `SheetHeader`, the body, a `SheetFooter`. */
  children?: JSX.Element;
}

/**
 * shadcn/ui's Sheet: a `background` panel at an edge, `shadow-lg`, a ✕ at the top right, on the kit's
 * native Rust `Sheet` / `ModalLayer` (its backdrop is hidden from screen readers, which `nsh/base`'s
 * `Sheet` backdrop is not, and overlay open state is single-owner tracked in Rust). Its ✕ takes the
 * focus as it opens (unless `initialFocusRef` targets another control); Escape and a press on the
 * backdrop close it.
 */
export function Sheet(props: SheetProps) {
  let sheetRef: SheetRef | undefined;
  cleanup(() => {
    sheetRef = undefined;
  });
  return (
    <NativeSheet
      open={props.open}
      side={props.side ?? "right"}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescription={props.accessibilityDescription}
      dismissible={props.dismissible ?? true}
      closeOnBackdropPress={props.closeOnBackdropPress ?? true}
      sheetTestId={props.testID}
      panelClass={props.class}
      initialFocus={props.initialFocusRef ? "defer" : "default"}
      ref={(node) => {
        sheetRef = node;
      }}
      onOpenChange={(e) => props.onOpenChange(e.open)}
      onOpen={() => {
        if (!props.initialFocusRef) return;
        const target = props.initialFocusRef();
        if (target) {
          target.focus();
        } else {
          sheetRef?.focusClose();
        }
      }}
      onReturnFocus={() => props.onReturnFocus?.()}
    >
      {props.children}
    </NativeSheet>
  );
}

export function SheetHeader(props: { children?: JSX.Element }) {
  return <NativeSheetHeader>{props.children}</NativeSheetHeader>;
}

export function SheetTitle(props: { children: string }) {
  return <NativeSheetTitle text={props.children} />;
}

export function SheetDescription(props: { children: string }) {
  return <NativeSheetDescription text={props.children} />;
}

/** The body between header and footer, filling the panel. */
export function SheetContent(props: { class?: string; children?: JSX.Element }) {
  return <NativeSheetContent class={props.class}>{props.children}</NativeSheetContent>;
}

export function SheetFooter(props: { children?: JSX.Element }) {
  return <NativeSheetFooter>{props.children}</NativeSheetFooter>;
}

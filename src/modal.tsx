// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import { ModalLayer as NativeModalLayer } from "nsh-design/native";

export interface ModalLayerProps {
  open: boolean;
  testID?: string;
  role?: "dialog" | "alertdialog";
  /** Names the dialog for screen readers: its title. */
  accessibilityLabel: string;
  accessibilityDescription?: string;
  /** Escape closes it while true. */
  closeOnEscape: boolean;
  /** Escape (or the platform's back) closed it, while `closeOnEscape`: set `open` to false. */
  onDismiss: () => void;
  /** A press on the backdrop, the pointer's only. */
  onBackdropPress?: () => void;
  /** The control to focus once it opens. */
  initialFocusRef?: () => ViewRef | undefined;
  /** It finished appearing. */
  onOpen?: () => void;
  /** Gives the focus back to the opener after it closes. */
  onReturnFocus?: () => void;
  /** Lays the panel out in the layer: centered for a `Dialog`, at an edge for a `Sheet`. */
  class: string;
  /** The panel. */
  children?: JSX.Element;
}

/**
 * The modal layer under the kit's `Dialog` and `Sheet`: native Rust `ModalLayer` built on
 * `nsh_base::dialog()`, which owns the focus trap, Escape, single-owner `overlayOpen()` tracking,
 * reduced motion, and the dialog's role and name for screen readers.
 *
 * The backdrop is the kit's own pointer-only scrim (`accessibilityElementsHidden`, `focusable={false}`)
 * rather than `nsh/base`'s built-in backdrop so Windows UI Automation / Narrator never see an unnamed
 * focusable Button over the window (`byok-sdk#2516`).
 */
export function ModalLayer(props: ModalLayerProps) {
  return (
    <NativeModalLayer
      open={props.open}
      modalTestId={props.testID}
      role={props.role ?? "dialog"}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescription={props.accessibilityDescription}
      closeOnEscape={props.closeOnEscape}
      layerClass={props.class}
      onOpen={() => {
        props.initialFocusRef?.()?.focus();
        props.onOpen?.();
      }}
      onDismiss={() => props.onDismiss()}
      onBackdropPress={() => props.onBackdropPress?.()}
      onReturnFocus={() => props.onReturnFocus?.()}
    >
      {props.children}
    </NativeModalLayer>
  );
}

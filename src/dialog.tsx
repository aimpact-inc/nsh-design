// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, context, effect, signal, untracked, type JSX, type ViewRef } from "nsh";
import { AlertDialog as BaseAlertDialog, type AlertDialogOptions as BaseAlertDialogOptions } from "nsh/base";
import {
  Dialog as NativeDialog,
  DialogBody as NativeDialogBody,
  DialogDescription as NativeDialogDescription,
  DialogFooter as NativeDialogFooter,
  DialogHeader as NativeDialogHeader,
  DialogTitle as NativeDialogTitle,
  type DialogRef,
} from "nsh-design/native";
import { renderContent } from "./utils";

interface DialogState {
  setTitle: (title: string) => void;
  setDescription: (description: string | undefined) => void;
}

const DialogContext = /* @__PURE__ */ context<DialogState>({ setTitle: () => {}, setDescription: () => {} });

export interface DialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** `alertdialog` for a dialog that asks before something happens. */
  role?: "dialog" | "alertdialog";
  /** Escape, the close button and (unless `closeOnBackdropPress` is false) the backdrop close it only while true. */
  dismissible?: boolean;
  /** A form keeps its edits: a press on the backdrop does not close it. Default true. */
  closeOnBackdropPress?: boolean;
  /** shadcn/ui's `showCloseButton`: the ✕ at the top right. Default true. */
  showCloseButton?: boolean;
  /** The control to focus once it opens (else its close button). */
  initialFocusRef?: () => ViewRef | undefined;
  /** Gives the focus back to the opener after it closes. */
  onReturnFocus?: () => void;
  testID?: string;
  /** Size and padding (`max-w-lg p-6` by default; a form sheet: `w-140 h-170 p-0 gap-0`). */
  class?: string;
  /** A `DialogHeader` (its `DialogTitle` names the dialog for screen readers), the body, a `DialogFooter`. */
  children?: JSX.Element;
}

/**
 * shadcn/ui's Dialog on the kit's native Rust `Dialog` / `ModalLayer` (`nsh_base::dialog()`, which owns
 * the focus trap, Escape, single-owner `overlayOpen()` bookkeeping, and screen readers, under the kit's
 * own screen-reader-hidden backdrop). The root is also the content panel (shadcn/ui's `DialogContent`).
 * Open it from state; there is no `DialogTrigger`.
 */
export function Dialog(props: DialogProps) {
  const title = signal("");
  const description = signal<string | undefined>(undefined);
  let dialogRef: DialogRef | undefined;
  cleanup(() => {
    dialogRef = undefined;
  });
  return (
    <DialogContext.Provider
      value={{
        setTitle: (next) => title.set(next),
        setDescription: (next) => description.set(next),
      }}
    >
      <NativeDialog
        open={props.open}
        role={props.role ?? "dialog"}
        dismissible={props.dismissible ?? true}
        closeOnBackdropPress={props.closeOnBackdropPress ?? true}
        showCloseButton={props.showCloseButton ?? true}
        accessibilityLabel={title()}
        accessibilityDescription={description()}
        dialogTestId={props.testID}
        panelClass={props.class}
        initialFocus={props.initialFocusRef ? "defer" : "default"}
        ref={(node) => {
          dialogRef = node;
        }}
        onOpenChange={(e) => props.onOpenChange(e.open)}
        onOpen={() => {
          if (!props.initialFocusRef) return;
          const target = props.initialFocusRef();
          if (target) {
            target.focus();
          } else {
            dialogRef?.focusClose();
          }
        }}
        onReturnFocus={() => props.onReturnFocus?.()}
      >
        {props.children}
      </NativeDialog>
    </DialogContext.Provider>
  );
}

export function DialogHeader(props: { class?: string; children?: JSX.Element }) {
  return <NativeDialogHeader class={props.class}>{props.children}</NativeDialogHeader>;
}

/** The dialog's title; it also names the dialog for screen readers. */
export function DialogTitle(props: { children: string }) {
  const dialog = DialogContext();
  effect(() => {
    const title = props.children;
    untracked(() => dialog.setTitle(title));
  });
  cleanup(() => untracked(() => dialog.setTitle("")));
  return <NativeDialogTitle text={props.children} />;
}

export function DialogDescription(props: { children: string }) {
  const dialog = DialogContext();
  effect(() => {
    const description = props.children;
    untracked(() => dialog.setDescription(description));
  });
  cleanup(() => untracked(() => dialog.setDescription(undefined)));
  return <NativeDialogDescription text={props.children} />;
}

/** The actions, at the end: the cancel first, the commit last. */
export function DialogFooter(props: { class?: string; children?: JSX.Element }) {
  return <NativeDialogFooter class={props.class}>{props.children}</NativeDialogFooter>;
}

/** A dialog's body text: `text-sm`, muted. */
export function DialogBody(props: { class?: string; children?: JSX.Element }) {
  return (
    <NativeDialogBody class={props.class}>
      {() => renderContent(props.children, "text-sm text-muted-foreground")}
    </NativeDialogBody>
  );
}

/**
 * shadcn/ui's AlertDialog as `nsh/base` gives it: the platform's own alert (a sheet on the Mac, a task dialog on
 * Windows), asked and answered in one call. Resolves with the pressed action's id.
 */
/** The options of `showAlertDialog`: its title, description and actions. */
export type AlertDialogOptions = BaseAlertDialogOptions;

export function showAlertDialog(options: AlertDialogOptions) {
  return BaseAlertDialog.show(options);
}

import { type JSX } from "nsh";
import { ConfirmDialog as NativeConfirmDialog } from "nsh-design/native";

export interface AlertDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The question; it also names the dialog for screen readers. */
  title: string;
  /** What happens if the user goes on. */
  description?: string;
  /** Default "Cancel". */
  cancelLabel?: string;
  /** Default "Continue". */
  actionLabel?: string;
  /** `destructive` for an action that deletes or destroys something. */
  actionVariant?: "default" | "destructive";
  /** On the dialog, with `<testID>-cancel` and `<testID>-action` on its buttons. */
  testID?: string;
  /** Size and padding of the panel (`max-w-lg p-6` by default). */
  class?: string;
  /** More content between the description and the buttons. */
  children?: JSX.Element;
  /** The action was pressed (then `onOpenChange(false)`). */
  onAction?: () => void;
  /** Cancel was pressed or Escape cancelled (then `onOpenChange(false)`). */
  onCancel?: () => void;
}

/**
 * shadcn/ui's AlertDialog on the kit's native `Dialog`: a modal question before something happens, its title,
 * description, Cancel and one action. No ✕, the backdrop does nothing, Escape cancels, the focus starts on Cancel.
 * (`showAlertDialog` shows the platform's own alert instead.)
 */
export function AlertDialog(props: AlertDialogProps) {
  return (
    <NativeConfirmDialog
      open={props.open}
      title={props.title}
      description={props.description}
      cancelLabel={props.cancelLabel}
      actionLabel={props.actionLabel}
      actionVariant={props.actionVariant ?? "default"}
      dialogTestId={props.testID}
      panelClass={props.class}
      onAction={() => props.onAction?.()}
      onCancel={() => props.onCancel?.()}
      onOpenChange={(e) => props.onOpenChange(e.open)}
    >
      {props.children}
    </NativeConfirmDialog>
  );
}

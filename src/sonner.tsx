// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, effect, signal, type Signal } from "nsh";
import { type ToastTransitionStatus } from "nsh/base";
import {
  Toast as NativeToast,
  Toaster as NativeToaster,
  ToastStore,
} from "nsh-design/native";
import { uiStrings } from "./utils.tsx";

/** A toast's kind (sonner's `toast.success` / `toast.info` / `toast.warning` / `toast.error`). */
export type ToastType = "info" | "success" | "warning" | "error";

/** Action or cancel button displayed inside a toast. */
export interface ToastAction {
  label: string;
  onClick: () => void;
}

export interface ToastData {
  id: string;
  type: ToastType | "loading";
  /** Text, or a function reading it, so a language change follows. */
  title: string | (() => string);
  description?: string | (() => string);
  status?: ToastTransitionStatus;
  action?: ToastAction;
  cancel?: ToastAction;
  dismissible?: boolean;
}

/** Options accepted by the imperative `toast(...)` helpers. */
export interface ToastOptions {
  id?: string;
  description?: string | (() => string);
  /** Auto-dismiss timeout in milliseconds (`Infinity` for persistent). */
  duration?: number;
  action?: ToastAction;
  cancel?: ToastAction;
  dismissible?: boolean;
}

/** Shows a toast (sonner's `toast(...)`): its kind, title and description. */
export type ToastNotify = (type: ToastType, title: ToastData["title"], description?: ToastData["description"]) => void;

/** Viewport edge where `<Toaster />` anchors its stack. */
export type ToastPosition =
  | "top-left"
  | "top-center"
  | "top-right"
  | "bottom-left"
  | "bottom-center"
  | "bottom-right"
  | "topLeft"
  | "topCenter"
  | "topRight"
  | "bottomLeft"
  | "bottomCenter"
  | "bottomRight"
  | "leftCenter"
  | "rightCenter";

type AnchorValue =
  | "topLeft"
  | "topCenter"
  | "topRight"
  | "bottomLeft"
  | "bottomCenter"
  | "bottomRight"
  | "leftCenter"
  | "rightCenter";

const read = (copy: ToastData["description"]) => (typeof copy === "function" ? copy() : copy);

function normalizePlacement(position?: ToastPosition): AnchorValue {
  switch (position) {
    case "top-left":
    case "topLeft":
      return "topLeft";
    case "top-center":
    case "topCenter":
      return "topCenter";
    case "top-right":
    case "topRight":
      return "topRight";
    case "bottom-left":
    case "bottomLeft":
      return "bottomLeft";
    case "bottom-center":
    case "bottomCenter":
      return "bottomCenter";
    case "leftCenter":
      return "leftCenter";
    case "rightCenter":
      return "rightCenter";
    case "bottom-right":
    case "bottomRight":
    default:
      return "bottomRight";
  }
}

interface ReactiveToastEntry {
  title: ToastData["title"];
  description?: ToastData["description"];
}

// Non-overlapping automatic ID namespace (`js-toast-*`) so synchronous TSX `toast(...)` IDs never
// collide with Rust `ToastStoreInner::allocate_id()` (`toast-*`) in the same runtime.
let nextJsToastSeq = 0;

// Tracks live TSX imperative toast copy readers so reactive `() => string` titles/descriptions and
// `setUiStrings(...)` dismiss labels stay live for the toast's lifetime with zero eager side effects.
const reactiveToasts = /* @__PURE__ */ new Map<string, ReactiveToastEntry>();
let reactiveVersion: Signal<number> | null = null;

function bumpReactiveToasts(): void {
  const version = reactiveVersion;
  if (version) version.set(version() + 1);
}

function enqueueToast(kind: ToastType | "loading", title: ToastData["title"], options?: ToastOptions): string {
  const id = options?.id && options.id.length > 0 ? options.id : `js-toast-${++nextJsToastSeq}`;
  const titleText = read(title) ?? "";
  const descriptionText = read(options?.description) ?? null;
  const duration = options?.duration !== undefined ? options.duration : null;
  void ToastStore.push(
    id,
    kind,
    titleText,
    descriptionText,
    duration,
    options?.dismissible ?? true,
    uiStrings().dismiss(titleText),
    options?.action?.label ?? null,
    options?.action ? () => options.action!.onClick() : null,
    options?.cancel?.label ?? null,
    options?.cancel ? () => options.cancel!.onClick() : null,
  );
  reactiveToasts.set(id, { title, description: options?.description });
  bumpReactiveToasts();
  return id;
}

export interface ToastFn {
  (title: ToastData["title"], options?: ToastOptions): string;
  info(title: ToastData["title"], options?: ToastOptions): string;
  success(title: ToastData["title"], options?: ToastOptions): string;
  warning(title: ToastData["title"], options?: ToastOptions): string;
  error(title: ToastData["title"], options?: ToastOptions): string;
  loading(title: ToastData["title"], options?: ToastOptions): string;
  dismiss(id?: string): void;
}

/** Imperative sonner API backed by the active runtime's per-engine Rust `ToastStore`. */
export const toast: ToastFn = /* @__PURE__ */ Object.assign(
  (title: ToastData["title"], options?: ToastOptions) => enqueueToast("info", title, options),
  {
    info: (title: ToastData["title"], options?: ToastOptions) => enqueueToast("info", title, options),
    success: (title: ToastData["title"], options?: ToastOptions) => enqueueToast("success", title, options),
    warning: (title: ToastData["title"], options?: ToastOptions) => enqueueToast("warning", title, options),
    error: (title: ToastData["title"], options?: ToastOptions) => enqueueToast("error", title, options),
    loading: (title: ToastData["title"], options?: ToastOptions) => enqueueToast("loading", title, options),
    dismiss: (id?: string) => {
      if (id) {
        reactiveToasts.delete(id);
      } else {
        reactiveToasts.clear();
      }
      ToastStore.dismiss(id ?? null);
    },
  },
);

/** One toast, as sonner draws it in shadcn/ui: the popover surface, an icon of its kind, its text and a close button. */
export function Toast(props: { toast: ToastData; onDismiss: (id: string) => void }) {
  const title = () => read(props.toast.title) ?? "";
  const description = () => read(props.toast.description);
  return (
    <NativeToast
      kind={props.toast.type}
      title={title()}
      description={description()}
      transitionStatus={props.toast.status ?? "present"}
      dismissible={props.toast.dismissible ?? true}
      dismissLabel={uiStrings().dismiss(title())}
      actionLabel={props.toast.action?.label}
      cancelLabel={props.toast.cancel?.label}
      onDismiss={() => props.onDismiss(props.toast.id)}
      onAction={() => {
        props.toast.action?.onClick();
        props.onDismiss(props.toast.id);
      }}
      onCancel={() => {
        props.toast.cancel?.onClick();
        props.onDismiss(props.toast.id);
      }}
    />
  );
}

export interface ToasterProps {
  /** Controlled toast list. Omit to render imperative `toast(...)` notifications for this runtime. */
  toasts?: ToastData[];
  onDismiss?: (id: string) => void;
  onClearAll?: () => void;
  onExpandedChange?: (expanded: boolean) => void;
  /** Viewport edge where the stack anchors (`"bottom-right"` by default). */
  position?: ToastPosition;
  /** Whether Escape clears the stack (`false` by default so dialogs and menus keep Escape). */
  closeOnEscape?: boolean;
  /** Maximum visible imperative toasts when uncontrolled (`3` by default). */
  visibleToasts?: number;
}

/** shadcn/ui's Toaster (sonner): the stack of toasts at the bottom right, on `nsh/base`'s `ToastStack`. */
export function Toaster(props: ToasterProps) {
  if ("toasts" in props) {
    return (
      <NativeToaster
        controlled
        hasToasts={(props.toasts?.length ?? 0) > 0}
        placement={normalizePlacement(props.position)}
        closeOnEscape={Boolean(props.closeOnEscape)}
        onClearAll={props.onClearAll}
        onExpandedChange={(e) => props.onExpandedChange?.(e.expanded)}
      >
        <Each of={props.toasts ?? []} key={(item) => item.id}>
          {(item) => <Toast toast={item()} onDismiss={(id) => props.onDismiss?.(id)} />}
        </Each>
      </NativeToaster>
    );
  }
  const version = signal(0);
  const ownsVersion = reactiveVersion === null;
  if (ownsVersion) {
    reactiveVersion = version;
  }
  const activeVersion = reactiveVersion!;
  effect(() => {
    activeVersion();
    const strings = uiStrings();
    for (const [id, entry] of [...reactiveToasts.entries()]) {
      const nextTitle = read(entry.title) ?? "";
      const nextDesc = read(entry.description) ?? null;
      const nextDismiss = strings.dismiss(nextTitle);
      void ToastStore.updateCopy(id, nextTitle, nextDesc, nextDismiss).then((alive) => {
        if (!alive && reactiveToasts.get(id) === entry) {
          reactiveToasts.delete(id);
        }
      });
    }
  });
  cleanup(() => {
    if (ownsVersion && reactiveVersion === version) {
      reactiveVersion = null;
    }
  });
  return (
    <NativeToaster
      placement={normalizePlacement(props.position)}
      closeOnEscape={Boolean(props.closeOnEscape)}
      visibleToasts={props.visibleToasts ?? 3}
      onClearAll={props.onClearAll}
      onExpandedChange={(e) => props.onExpandedChange?.(e.expanded)}
    />
  );
}

//! Native Rust `Dialog` family (`Dialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`,
//! `DialogFooter`, `DialogBody`) built on [`crate::native::ModalLayer`], plus imperative
//! [`show_alert_dialog`] (`nsh_base::AlertDialog`).

use nsh_core::prelude::*;

use crate::native::button::button;
use crate::native::icon::icon;
use crate::native::modal::{InitialFocus, ReturnFocus, modal_layer};
use crate::recipes::{
    ButtonSize, ButtonVariant, DIALOG_BODY_CLASS, DIALOG_BODY_TEXT_CLASS, DIALOG_CLOSE_ICON_SIZE,
    DIALOG_CLOSE_WRAPPER_CLASS, DIALOG_DESCRIPTION_CLASS, DIALOG_FOOTER_CLASS, DIALOG_HEADER_CLASS,
    ModalRole, dialog_layer_classes, dialog_panel_classes, dialog_title_classes,
};
use crate::runtime::{control_defaults, ui_strings};
use crate::touch::{current_touch_slop, is_desktop_runtime};

pub use nsh_base::{
    AlertDialog, AlertDialogAction, AlertDialogAnswer, AlertDialogInput, AlertDialogOptions,
    AlertDialogPresentation, AlertDialogResult, AlertDialogRole, alert_dialog,
};

/// Shows a native platform alert dialog (`nsh_base::AlertDialog`) with `options` and returns its
/// awaitable [`AlertDialogAnswer`] (including `.closer()` for imperative dismissal).
pub fn show_alert_dialog(options: AlertDialogOptions) -> AlertDialogAnswer {
    options.show()
}

/// Reactive title and description context provided by [`Dialog`] and populated by [`DialogTitle`]
/// and [`DialogDescription`].
#[derive(Clone, Copy)]
pub struct DialogCtx {
    title: Signal<SharedString>,
    description: Signal<Option<SharedString>>,
}

impl DialogCtx {
    /// Updates the enclosing dialog's accessible name.
    pub fn set_title(self, title: impl Into<SharedString>) {
        self.title.try_set(title.into());
    }

    /// Updates the enclosing dialog's accessible description.
    pub fn set_description(self, description: Option<SharedString>) {
        self.description.try_set(description);
    }

    /// Reads the current title reactively.
    pub fn title(self) -> SharedString {
        self.title.get()
    }

    /// Reads the current description reactively.
    pub fn description(self) -> Option<SharedString> {
        self.description.get()
    }
}

/// Reads the nearest ancestor [`Dialog`]'s [`DialogCtx`], if mounted inside one.
pub fn use_dialog_ctx() -> Option<DialogCtx> {
    use_context::<DialogCtx>()
}

/// Imperative methods exposed on a [`Dialog`] ref (`focusClose`).
pub struct DialogApi {
    close_button: ElementRef,
    show_close_button: Prop<bool>,
}

#[methods]
impl DialogApi {
    /// Focuses the dialog's built-in close button if rendered (used as fallback when a TSX
    /// `initialFocusRef` callback returns `undefined`).
    pub fn focus_close(&self) {
        if self.show_close_button.get_untracked() {
            self.close_button.focus();
        }
    }
}

/// Props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Whether the dialog is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Accessibility role (`"dialog"` by default, or `"alertdialog"` for confirmations).
    #[prop(default)]
    pub role: Prop<ModalRole>,
    /// Whether Escape, the close button, and (unless `close_on_backdrop_press` is `false`) the
    /// scrim backdrop can dismiss the dialog. Defaults to `true`.
    #[prop(default = true)]
    pub dismissible: Prop<bool>,
    /// Whether pressing the scrim backdrop closes the dialog while `dismissible` is `true`.
    /// Defaults to `true` (`false` protects unsaved form edits).
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Whether to render the top-right `✕` close button (`<id>-close`). Defaults to `true`.
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Optional explicit accessible name override (takes precedence over [`DialogTitle`] context;
    /// used by the thin TSX adapter to bridge TSX `DialogContext`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional explicit accessible description override (takes precedence over
    /// [`DialogDescription`] context; used by the thin TSX adapter).
    pub accessibility_description: Prop<Option<SharedString>>,
    /// Test ID applied directly to the presented dialog modal (with `<id>-backdrop` on the
    /// screen-reader-hidden scrim and `<id>-close` on the close button).
    pub dialog_test_id: Prop<Option<SharedString>>,
    /// Optional class overrides appended to the dialog panel (`w-full max-w-lg ...`).
    pub panel_class: Prop<Option<SharedString>>,
    /// Initial keyboard focus policy on open (defaults to the close button, or a Rust
    /// [`ElementRef`], or `"defer"` when TSX supplies `initialFocusRef`).
    #[prop(default)]
    pub initial_focus: Prop<InitialFocus>,
    /// Optional Rust [`ElementRef`] restored to keyboard focus when `open` transitions from
    /// `true` to `false` (safe no-op if the opener has since unmounted).
    #[prop(default)]
    pub return_focus: Prop<ReturnFocus>,
    /// Dialog content (`DialogHeader`, `DialogBody`, `DialogFooter`), lazily mounted while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Emitted when user dismissal requests changing `open` (always `false` on Escape, backdrop
    /// press, or close button press while `dismissible` is `true`).
    #[args(open)]
    OpenChange(bool),
    /// Emitted once the modal layer finishes appearing.
    Open,
    /// Emitted once when `open` transitions from `true` to `false` so callers can restore focus
    /// to the opener.
    ReturnFocus,
}

/// Modal dialog built on [`crate::native::ModalLayer`] (`byok-sdk#2516` hidden non-focusable
/// scrim, single-owner `overlay_open()`, focus entry to `initial_focus` or `<id>-close`, focus
/// restoration on close, phone safe-area gutters, live `UiStrings`, and `DialogCtx`).
#[component(methods = DialogApi)]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let ctx_title = signal(SharedString::default());
    let ctx_description = signal(None::<SharedString>);
    provide_context(DialogCtx {
        title: ctx_title,
        description: ctx_description,
    });

    let close_button_ref = element_ref();
    cx.methods(DialogApi {
        close_button: close_button_ref,
        show_close_button: props.show_close_button,
    });

    let request_close = move || {
        if props.dismissible.get_untracked() {
            cx.emit(DialogEvent::OpenChange(false));
        }
    };

    modal_layer()
        .open(props.open)
        .modal_test_id(props.dialog_test_id)
        .role(props.role)
        .close_on_escape(props.dismissible)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| ctx_title.get())
        })
        .accessibility_description(move || {
            props
                .accessibility_description
                .get()
                .filter(|desc| !desc.is_empty())
                .or_else(|| ctx_description.get().filter(|desc| !desc.is_empty()))
        })
        .layer_class(move || Some(SharedString::from(dialog_layer_classes(is_desktop_runtime()))))
        .return_focus(props.return_focus)
        .on_open(move |_: &()| {
            // Focus initial target (or close button fallback), which also blurs any previously
            // focused background input on Windows so Escape reaches the dialog immediately.
            match props.initial_focus.get_untracked() {
                InitialFocus::Ref(target) => {
                    if target.node().is_some() {
                        target.focus();
                    } else if props.show_close_button.get_untracked() {
                        close_button_ref.focus();
                    }
                }
                InitialFocus::Default => {
                    if props.show_close_button.get_untracked() {
                        close_button_ref.focus();
                    }
                }
                InitialFocus::Defer => {}
            }
            cx.emit(DialogEvent::Open);
        })
        .on_dismiss(move |_: &()| request_close())
        .on_backdrop_press(move |_: &()| {
            if props.close_on_backdrop_press.get_untracked() {
                request_close();
            }
        })
        .on_return_focus(move |_: &()| cx.emit(DialogEvent::ReturnFocus))
        .child(
            view()
                .app_class(move || {
                    Some(SharedString::from(dialog_panel_classes(
                        props.panel_class.get().as_deref(),
                    )))
                })
                // The ✕ comes first in the focus order, before the content, over the top-right.
                .child(when(
                    move || props.show_close_button.get(),
                    move || {
                        let close_id = props
                            .dialog_test_id
                            .get_untracked()
                            .filter(|id| !id.is_empty())
                            .map(|id| format!("{id}-close"));
                        view()
                            .app_class(DIALOG_CLOSE_WRAPPER_CLASS)
                            .child(
                                button()
                                    .when_some(close_id, |b, id| b.test_id(&id))
                                    .element_ref(&close_button_ref)
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .hit_slop(move || current_touch_slop(DIALOG_CLOSE_ICON_SIZE))
                                    .disabled(move || !props.dismissible.get())
                                    .accessibility_label(move || Some(ui_strings().close))
                                    .on_press(move |_: &()| request_close())
                                    .child(icon().name("x").icon_class(Some(SharedString::from(
                                        "text-muted-foreground",
                                    )))),
                            )
                    },
                ))
                .child(props.children),
        )
}

/// Props of [`DialogHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// Header children (`DialogTitle`, optional `DialogDescription`).
    pub children: Prop<Children>,
}

/// Header container (`gap-2 pr-8`, leaving room for the top-right close button).
#[component]
pub fn DialogHeader(props: DialogHeaderProps) -> impl IntoElement {
    view().app_class(DIALOG_HEADER_CLASS).child(props.children)
}

/// Props of [`DialogTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTitleProps {
    /// Title text rendered as a level-2 header and wired synchronously to [`DialogCtx`].
    pub text: Prop<Option<SharedString>>,
    /// Fallback or inline child nodes when `text` is not set.
    pub children: Prop<Children>,
}

/// Dialog heading (`role="header"`, `accessibilityLevel=2`, honoring `ControlDefaults::title_font`)
/// that also names its enclosing [`Dialog`] for screen readers.
#[component]
pub fn DialogTitle(props: DialogTitleProps) -> impl IntoElement {
    let title_ref = element_ref();

    if let Some(dialog_ctx) = use_dialog_ctx() {
        effect(move || {
            if let Some(title) = props.text.get() {
                dialog_ctx.set_title(title);
            }
        });
        if props.text.get_untracked().is_none() {
            let answer = title_ref.text_content();
            spawn(async move {
                let resolved = answer.await;
                if !resolved.is_empty() && props.text.get_untracked().is_none() {
                    dialog_ctx.set_title(resolved);
                }
            });
        }
        cleanup(move || {
            dialog_ctx.set_title(SharedString::default());
        });
    }

    text(move || props.text.get().unwrap_or_default())
        .element_ref(&title_ref)
        .role(AccessibilityRole::Header)
        .accessibility_level(2)
        .app_class(move || Some(SharedString::from(dialog_title_classes(&control_defaults()))))
        .child(props.children)
}

/// Props of [`DialogDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogDescriptionProps {
    /// Description text rendered in muted body style and wired synchronously to [`DialogCtx`].
    pub text: Prop<Option<SharedString>>,
    /// Fallback or inline child nodes when `text` is not set.
    pub children: Prop<Children>,
}

/// Muted description beneath [`DialogTitle`] that also populates the enclosing [`Dialog`]'s
/// `accessibility_description`.
#[component]
pub fn DialogDescription(props: DialogDescriptionProps) -> impl IntoElement {
    let desc_ref = element_ref();

    if let Some(dialog_ctx) = use_dialog_ctx() {
        effect(move || {
            if let Some(desc) = props.text.get() {
                dialog_ctx.set_description((!desc.is_empty()).then_some(desc));
            }
        });
        if props.text.get_untracked().is_none() {
            let answer = desc_ref.text_content();
            spawn(async move {
                let resolved = answer.await;
                if !resolved.is_empty() && props.text.get_untracked().is_none() {
                    dialog_ctx.set_description(Some(SharedString::from(resolved)));
                }
            });
        }
        cleanup(move || {
            dialog_ctx.set_description(None);
        });
    }

    text(move || props.text.get().unwrap_or_default())
        .element_ref(&desc_ref)
        .app_class(DIALOG_DESCRIPTION_CLASS)
        .child(props.children)
}

/// Props of [`DialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogFooterProps {
    /// Footer action buttons (cancel first, primary/commit last).
    pub children: Prop<Children>,
}

/// Horizontal action footer (`flex-row items-center justify-end gap-2`) at the end of a [`Dialog`].
#[component]
pub fn DialogFooter(props: DialogFooterProps) -> impl IntoElement {
    view().app_class(DIALOG_FOOTER_CLASS).child(props.children)
}

/// Props of [`DialogBody`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogBodyProps {
    /// Body text or rich child content.
    pub children: Prop<Children>,
}

/// Dialog body region (`gap-3`) styling plain text children as muted `text-sm`.
#[component]
pub fn DialogBody(props: DialogBodyProps) -> impl IntoElement {
    view()
        .app_class(DIALOG_BODY_CLASS)
        .children_each(props.children, |child, _| {
            if child.is_text() {
                text("")
                    .app_class(DIALOG_BODY_TEXT_CLASS)
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

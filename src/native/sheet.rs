//! Native Rust `Sheet` family (`Sheet`, `SheetHeader`, `SheetTitle`, `SheetDescription`,
//! `SheetContent`, `SheetFooter`) built on [`crate::native::ModalLayer`] with the `byok-sdk#2516`
//! hidden non-focusable scrim, phone safe-area insets, close button `hit_slop`, live `UiStrings`,
//! and focus entry/restoration.

use nsh_core::prelude::*;

use crate::native::button::button;
use crate::native::icon::icon;
use crate::native::modal::{InitialFocus, ReturnFocus, modal_layer};
use crate::recipes::{
    ButtonSize, ButtonVariant, SHEET_CLOSE_ICON_SIZE, SHEET_CONTENT_CLASS, SHEET_DESCRIPTION_CLASS,
    SHEET_FOOTER_CLASS, SHEET_HEADER_CLASS, SheetSide, sheet_close_wrapper_classes,
    sheet_layer_classes, sheet_panel_classes, sheet_title_classes,
};
use crate::runtime::{control_defaults, ui_strings};
use crate::touch::{current_touch_slop, is_desktop_runtime};

/// Reactive fallback title and description context provided by [`Sheet`] and optionally populated
/// by [`SheetTitle`] and [`SheetDescription`].
#[derive(Clone, Copy)]
pub struct SheetCtx {
    title: Signal<SharedString>,
    description: Signal<Option<SharedString>>,
}

impl SheetCtx {
    /// Updates the enclosing sheet's fallback accessible name.
    pub fn set_title(self, title: impl Into<SharedString>) {
        self.title.try_set(title.into());
    }

    /// Updates the enclosing sheet's fallback accessible description.
    pub fn set_description(self, description: Option<SharedString>) {
        self.description.try_set(description);
    }

    /// Reads the current fallback title reactively.
    pub fn title(self) -> SharedString {
        self.title.get()
    }

    /// Reads the current fallback description reactively.
    pub fn description(self) -> Option<SharedString> {
        self.description.get()
    }
}

/// Reads the nearest ancestor [`Sheet`]'s [`SheetCtx`], if mounted inside one.
pub fn use_sheet_ctx() -> Option<SheetCtx> {
    use_context::<SheetCtx>()
}

/// Imperative methods exposed on a [`Sheet`] ref (`focusClose`).
pub struct SheetApi {
    close_button: ElementRef,
}

#[methods]
impl SheetApi {
    /// Focuses the sheet's built-in close button (used as fallback when a TSX `initialFocusRef`
    /// callback returns `undefined`).
    pub fn focus_close(&self) {
        self.close_button.focus();
    }
}

/// Props of [`Sheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetProps {
    /// Whether the sheet is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Screen edge the sheet anchors against (`"right"`, `"left"`, `"bottom"`, or `"top"`).
    /// Defaults to `"right"`.
    #[prop(default)]
    pub side: Prop<SheetSide>,
    /// Accessible name announced by screen readers when focus enters the sheet (its title).
    /// Falls back to [`SheetTitle`] context if left empty.
    #[prop(default)]
    pub accessibility_label: Prop<SharedString>,
    /// Optional accessible description announced alongside the sheet's title. Falls back to
    /// [`SheetDescription`] context if omitted.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// Whether Escape, the close button, and (unless `close_on_backdrop_press` is `false`) the
    /// scrim backdrop can dismiss the sheet. Defaults to `true`.
    #[prop(default = true)]
    pub dismissible: Prop<bool>,
    /// Whether pressing the scrim backdrop closes the sheet while `dismissible` is `true`.
    /// Defaults to `true`.
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Test ID applied directly to the presented sheet modal (with `<id>-backdrop` on the
    /// screen-reader-hidden scrim and `<id>-close` on the close button).
    pub sheet_test_id: Prop<Option<SharedString>>,
    /// Optional class overrides appended to the sheet panel (e.g. `"w-96"`).
    pub panel_class: Prop<Option<SharedString>>,
    /// Initial keyboard focus policy on open (defaults to the close button, or a Rust
    /// [`ElementRef`], or `"defer"` when TSX supplies `initialFocusRef`).
    #[prop(default)]
    pub initial_focus: Prop<InitialFocus>,
    /// Optional Rust [`ElementRef`] restored to keyboard focus when `open` transitions from
    /// `true` to `false` (safe no-op if the opener has since unmounted).
    #[prop(default)]
    pub return_focus: Prop<ReturnFocus>,
    /// Sheet content (`SheetHeader`, `SheetContent`, `SheetFooter`), lazily mounted while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Sheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SheetEvent {
    /// Emitted when user dismissal requests changing `open` (always `false` on Escape, backdrop
    /// press, or close button press while `dismissible` is `true`).
    #[args(open)]
    OpenChange(bool),
    /// Emitted once the sheet modal layer finishes appearing.
    Open,
    /// Emitted once when `open` transitions from `true` to `false` so callers can restore focus
    /// to the opener.
    ReturnFocus,
}

/// Edge-anchored panel built on [`crate::native::ModalLayer`] (`byok-sdk#2516` hidden
/// non-focusable scrim, single-owner `overlay_open()`, per-edge phone safe-area insets,
/// close button `hit_slop`, live `UiStrings`, and focus entry/restoration).
#[component(methods = SheetApi)]
pub fn Sheet(props: SheetProps, cx: Scope<SheetEvent>) -> impl IntoElement {
    let ctx_title = signal(SharedString::default());
    let ctx_description = signal(None::<SharedString>);
    provide_context(SheetCtx {
        title: ctx_title,
        description: ctx_description,
    });

    let close_button_ref = element_ref();
    cx.methods(SheetApi {
        close_button: close_button_ref,
    });

    let request_close = move || {
        if props.dismissible.get_untracked() {
            cx.emit(SheetEvent::OpenChange(false));
        }
    };

    modal_layer()
        .open(props.open)
        .modal_test_id(props.sheet_test_id)
        .close_on_escape(props.dismissible)
        .accessibility_label(move || {
            let explicit = props.accessibility_label.get();
            if explicit.is_empty() {
                ctx_title.get()
            } else {
                explicit
            }
        })
        .accessibility_description(move || {
            props
                .accessibility_description
                .get()
                .filter(|desc| !desc.is_empty())
                .or_else(|| ctx_description.get().filter(|desc| !desc.is_empty()))
        })
        .layer_class(move || Some(SharedString::from(sheet_layer_classes(props.side.get()))))
        .return_focus(props.return_focus)
        .on_open(move |_: &()| {
            match props.initial_focus.get_untracked() {
                InitialFocus::Ref(target) => {
                    if target.node().is_some() {
                        target.focus();
                    } else {
                        close_button_ref.focus();
                    }
                }
                InitialFocus::Default => {
                    close_button_ref.focus();
                }
                InitialFocus::Defer => {}
            }
            cx.emit(SheetEvent::Open);
        })
        .on_dismiss(move |_: &()| request_close())
        .on_backdrop_press(move |_: &()| {
            if props.close_on_backdrop_press.get_untracked() {
                request_close();
            }
        })
        .on_return_focus(move |_: &()| cx.emit(SheetEvent::ReturnFocus))
        .child(
            view()
                .app_class(move || {
                    Some(SharedString::from(sheet_panel_classes(
                        props.side.get(),
                        is_desktop_runtime(),
                        props.panel_class.get().as_deref(),
                    )))
                })
                // The ✕ comes first in the focus order, before the content, over the top-right.
                .child({
                    let close_id = props
                        .sheet_test_id
                        .get_untracked()
                        .filter(|id| !id.is_empty())
                        .map(|id| format!("{id}-close"));
                    view()
                        .app_class(move || {
                            Some(SharedString::from(sheet_close_wrapper_classes(
                                props.side.get(),
                                is_desktop_runtime(),
                            )))
                        })
                        .child(
                            button()
                                .when_some(close_id, |b, id| b.test_id(&id))
                                .element_ref(&close_button_ref)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .hit_slop(move || current_touch_slop(SHEET_CLOSE_ICON_SIZE))
                                .disabled(move || !props.dismissible.get())
                                .accessibility_label(move || Some(ui_strings().close))
                                .on_press(move |_: &()| request_close())
                                .child(icon().name("x").icon_class(Some(SharedString::from(
                                    "text-muted-foreground",
                                )))),
                        )
                })
                .child(props.children),
        )
}

/// Props of [`SheetHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetHeaderProps {
    /// Header children (`SheetTitle`, optional `SheetDescription`).
    pub children: Prop<Children>,
}

/// Header container (`gap-1.5 p-4 pr-12`, leaving room for the top-right close button).
#[component]
pub fn SheetHeader(props: SheetHeaderProps) -> impl IntoElement {
    view().app_class(SHEET_HEADER_CLASS).child(props.children)
}

/// Props of [`SheetTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTitleProps {
    /// Title text rendered as a level-2 header and wired as fallback title to [`SheetCtx`].
    pub text: Prop<Option<SharedString>>,
    /// Fallback or inline child nodes when `text` is not set.
    pub children: Prop<Children>,
}

/// Sheet heading (`role="header"`, `accessibilityLevel=2`, honoring `ControlDefaults::title_font`).
#[component]
pub fn SheetTitle(props: SheetTitleProps) -> impl IntoElement {
    let title_ref = element_ref();

    if let Some(sheet_ctx) = use_sheet_ctx() {
        effect(move || {
            if let Some(title) = props.text.get() {
                untracked(|| sheet_ctx.set_title(title));
            }
        });
        if props.text.get_untracked().is_none() {
            let answer = title_ref.text_content();
            spawn(async move {
                let resolved = answer.await;
                if !resolved.is_empty() && props.text.get_untracked().is_none() {
                    sheet_ctx.set_title(resolved);
                }
            });
        }
        cleanup(move || {
            sheet_ctx.set_title(SharedString::default());
        });
    }

    text(move || props.text.get().unwrap_or_default())
        .element_ref(&title_ref)
        .role(AccessibilityRole::Header)
        .accessibility_level(2)
        .app_class(move || Some(SharedString::from(sheet_title_classes(&control_defaults()))))
        .child(props.children)
}

/// Props of [`SheetDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetDescriptionProps {
    /// Description text rendered in muted body style and wired as fallback description to
    /// [`SheetCtx`].
    pub text: Prop<Option<SharedString>>,
    /// Fallback or inline child nodes when `text` is not set.
    pub children: Prop<Children>,
}

/// Muted description beneath [`SheetTitle`].
#[component]
pub fn SheetDescription(props: SheetDescriptionProps) -> impl IntoElement {
    let desc_ref = element_ref();

    if let Some(sheet_ctx) = use_sheet_ctx() {
        effect(move || {
            if let Some(desc) = props.text.get() {
                untracked(|| sheet_ctx.set_description((!desc.is_empty()).then_some(desc)));
            }
        });
        if props.text.get_untracked().is_none() {
            let answer = desc_ref.text_content();
            spawn(async move {
                let resolved = answer.await;
                if !resolved.is_empty() && props.text.get_untracked().is_none() {
                    sheet_ctx.set_description(Some(SharedString::from(resolved)));
                }
            });
        }
        cleanup(move || {
            sheet_ctx.set_description(None);
        });
    }

    text(move || props.text.get().unwrap_or_default())
        .element_ref(&desc_ref)
        .app_class(SHEET_DESCRIPTION_CLASS)
        .child(props.children)
}

/// Props of [`SheetContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetContentProps {
    /// Body content filling the sheet panel between header and footer.
    pub children: Prop<Children>,
}

/// Expanding body container (`flex-1 gap-3 px-4`) between [`SheetHeader`] and [`SheetFooter`].
#[component]
pub fn SheetContent(props: SheetContentProps) -> impl IntoElement {
    view().app_class(SHEET_CONTENT_CLASS).child(props.children)
}

/// Props of [`SheetFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetFooterProps {
    /// Footer actions stacked with `gap-2 p-4`.
    pub children: Prop<Children>,
}

/// Footer region (`gap-2 p-4`) at the end of a [`Sheet`].
#[component]
pub fn SheetFooter(props: SheetFooterProps) -> impl IntoElement {
    view().app_class(SHEET_FOOTER_CLASS).child(props.children)
}

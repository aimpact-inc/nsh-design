//! Native Rust `ModalLayer` built on `nsh_base::dialog()` with the `byok-sdk#2516`
//! screen-reader-hidden, non-focusable scrim invariant, single-owner `overlay_open()` bookkeeping,
//! reduced-motion awareness, and focus entry/restoration hooks.

use std::cell::Cell;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::prelude::*;

use crate::native::overlay::track_overlay;
use crate::recipes::{
    ModalRole, active_modal_scrim_classes, dialog_animation, modal_layer_classes,
};

/// Initial keyboard focus policy when a modal overlay ([`ModalLayer`], [`crate::native::Dialog`],
/// or [`crate::native::Sheet`]) opens.
///
/// In Rust, convert an [`ElementRef`] via `.into()` (or `Some(ref_handle).into()`) to focus that
/// specific control on open, falling back to the modal's default close button if the control is
/// not mounted. From TSX, thin adapters pass `"defer"` when `initialFocusRef` is supplied so the
/// close button is focused only if `initialFocusRef()` returns `undefined`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum InitialFocus {
    /// Focus the modal's default target on open (the built-in close button for `Dialog`/`Sheet`).
    #[default]
    Default,
    /// Focus a specific Rust [`ElementRef`] on open (falling back to the close button if the
    /// element is not mounted).
    Ref(ElementRef),
    /// Defer initial focus to the caller's `onOpen` handler (used by TSX adapters when
    /// `initialFocusRef` is provided).
    Defer,
}

impl From<ElementRef> for InitialFocus {
    fn from(target: ElementRef) -> Self {
        Self::Ref(target)
    }
}

impl From<Option<ElementRef>> for InitialFocus {
    fn from(target: Option<ElementRef>) -> Self {
        match target {
            Some(target) => Self::Ref(target),
            None => Self::Default,
        }
    }
}

impl JsValue for InitialFocus {
    fn ts_type(_types: &mut TsTypes) -> String {
        "\"default\" | \"defer\"".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::Default),
            _ => match value.as_string().as_deref() {
                Some("default") => Ok(Self::Default),
                Some("defer") => Ok(Self::Defer),
                _ => Err(value.expected("\"default\" or \"defer\"")),
            },
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let s = match self {
            Self::Defer => "defer",
            Self::Default | Self::Ref(_) => "default",
        };
        SharedString::from(s).to_js(host)
    }
}

/// Optional Rust [`ElementRef`] that receives keyboard focus when a modal overlay transitions from
/// open to closed (a safe no-op if the opener has since unmounted).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReturnFocus(pub Option<ElementRef>);

impl ReturnFocus {
    /// Focuses the referenced element if present and still mounted (no-op if gone).
    pub fn focus(self) {
        if let Some(target) = self.0 {
            target.focus();
        }
    }
}

impl From<ElementRef> for ReturnFocus {
    fn from(target: ElementRef) -> Self {
        Self(Some(target))
    }
}

impl From<Option<ElementRef>> for ReturnFocus {
    fn from(target: Option<ElementRef>) -> Self {
        Self(target)
    }
}

impl JsValue for ReturnFocus {
    fn ts_type(_types: &mut TsTypes) -> String {
        "null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self(None)),
            _ => Err(value.expected("null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.null()))
    }
}

/// Props of [`ModalLayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModalLayerProps {
    /// Whether the modal layer is presented. Deduplicated internally with `computed` so unrelated
    /// reactive state changes do not tear down or steal focus from the mounted modal.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Test ID applied directly to the presented `nsh_base::dialog()` element (with
    /// `<id>-backdrop` on its screen-reader-hidden scrim).
    pub modal_test_id: Prop<Option<SharedString>>,
    /// Accessibility role (`"dialog"` or `"alertdialog"`).
    #[prop(default)]
    pub role: Prop<ModalRole>,
    /// Screen-reader name announced when focus enters the modal (its title).
    #[prop(default)]
    pub accessibility_label: Prop<SharedString>,
    /// Optional screen-reader description announced alongside the modal's title.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// Whether Escape (and Android back) dismisses this modal layer. Defaults to `true`.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Layout classes for positioning the modal panel within the layer (e.g.
    /// `"items-center justify-center"` for a centered `Dialog`, or an edge alignment for a
    /// `Sheet`), merged after `"absolute inset-0"`.
    pub layer_class: Prop<Option<SharedString>>,
    /// Initial keyboard focus target when `ModalLayer` opens directly.
    #[prop(default)]
    pub initial_focus: Prop<InitialFocus>,
    /// Optional Rust [`ElementRef`] restored to keyboard focus when `open` transitions from
    /// `true` to `false`.
    #[prop(default)]
    pub return_focus: Prop<ReturnFocus>,
    /// The modal panel, lazily mounted only while `open` is `true`.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`ModalLayer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModalLayerEvent {
    /// Escape (or platform back) requested dismissal while `close_on_escape` is `true`.
    Dismiss,
    /// A pointer press landed on the hidden scrim backdrop behind the panel.
    BackdropPress,
    /// The modal finished appearing.
    Open,
    /// `open` transitioned from `true` to `false`; callers restore focus to the opener here.
    ReturnFocus,
}

/// Shared modal layer beneath [`crate::native::Dialog`] and [`crate::native::Sheet`]:
/// `nsh_base::dialog()` owns the native window layer, focus trap, Escape/back routing, and screen
/// reader role/name, while the kit renders its own pointer-only scrim backdrop.
///
/// The scrim is explicitly `accessibility_elements_hidden(true)` and `focusable(false)` so Windows
/// UI Automation / Narrator never see an unnamed focusable Button covering the window
/// (`byok-sdk#2516`). Overlay open/close state is tracked once via [`track_overlay`] so Rust and
/// TSX overlays never double-count and unmount/close/cancel never leak stale registrations.
#[component]
pub fn ModalLayer(props: ModalLayerProps, cx: Scope<ModalLayerEvent>) -> impl IntoElement {
    // Deduplicate `open` so derived conditions (e.g. active tab switching while open) never tear
    // down the presented modal or steal focus from controls inside it.
    let open = computed(move || props.open.get());

    // Single-owner per-runtime overlay bookkeeping (`overlay_open()` / `overlay_count()`).
    track_overlay(move || open.get());

    // Fire focus restoration exactly once on every `true -> false` transition of `open`.
    let was_open = Cell::new(false);
    effect(move || {
        let is_open = open.get();
        if was_open.get() && !is_open {
            untracked(|| {
                props.return_focus.get_untracked().focus();
                cx.emit(ModalLayerEvent::ReturnFocus);
            });
        }
        was_open.set(is_open);
    });

    // Out-of-flow `BoxNone` anchor host ensures closed modals add zero flex gap to parent layouts
    // while keeping presented modal children fully accessible and interactive.
    view()
        .app_class("absolute")
        .pointer_events(PointerEvents::BoxNone)
        .child(when(move || open.get(), move || {
            let modal_id = props
                .modal_test_id
                .get_untracked()
                .filter(|id| !id.is_empty());
            let backdrop_id = modal_id.as_ref().map(|id| format!("{id}-backdrop"));

            nsh_base::dialog()
                .when_some(modal_id, |d, id| d.test_id(&id))
                .role(move || props.role.get().accessibility_role())
                .animation(dialog_animation)
                .close_on_escape(props.close_on_escape)
                .close_on_backdrop_press(false)
                .optional_label(move || {
                    let label = props.accessibility_label.get();
                    (!label.is_empty()).then_some(label)
                })
                .optional_accessibility_description(move || {
                    props
                        .accessibility_description
                        .get()
                        .filter(|desc| !desc.is_empty())
                })
                .app_class(move || {
                    Some(SharedString::from(modal_layer_classes(
                        props.layer_class.get().as_deref(),
                    )))
                })
                .on_open(move |_: &()| {
                    if let InitialFocus::Ref(target) = props.initial_focus.get_untracked() {
                        target.focus();
                    }
                    cx.emit(ModalLayerEvent::Open);
                })
                .on_cancel(move |_: &()| {
                    if props.close_on_escape.get_untracked() {
                        cx.emit(ModalLayerEvent::Dismiss);
                    }
                })
                .child(
                    view()
                        .when_some(backdrop_id, |v, id| v.test_id(&id))
                        .accessibility_elements_hidden(true)
                        .focusable(false)
                        .app_class(move || Some(SharedString::from(active_modal_scrim_classes())))
                        .on_press(move |_: &()| cx.emit(ModalLayerEvent::BackdropPress)),
                )
                .child(props.children)
        }))
}

//! Native Rust `Collapsible` and `CollapsibleTrigger` components built on `nsh_base::collapsible()`
//! and `crate::native::button::button()` / `nsh_base::button()`.

use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::prelude::*;

use crate::native::button::button;
use crate::native::icon::icon;
use crate::recipes::{
    ButtonSize, ButtonVariant, COLLAPSIBLE_BUTTON_TRIGGER_CLASS, COLLAPSIBLE_HEADING_TEXT_CLASS,
    CollapsibleTriggerLook, collapsible_chevron_classes, collapsible_heading_trigger_classes,
};

/// Controlled or uncontrolled expanded state for [`Collapsible`] and [`CollapsibleTrigger`].
///
/// Omitting `open` (`Uncontrolled` / JS `undefined`) lets [`Collapsible`] own its expanded state
/// from `default_open` (and lets [`CollapsibleTrigger`] inherit from its enclosing
/// [`Collapsible`]). Passing `Controlled(bool)` makes the caller own state without mutating
/// internal state on press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CollapsibleOpen {
    /// Uncontrolled mode: state is owned internally by [`Collapsible`] (or inherited by
    /// [`CollapsibleTrigger`] from its ancestor [`Collapsible`]).
    #[default]
    Uncontrolled,
    /// Controlled mode: caller owns the open boolean.
    Controlled(bool),
}

impl From<bool> for CollapsibleOpen {
    fn from(open: bool) -> Self {
        Self::Controlled(open)
    }
}

impl From<Option<bool>> for CollapsibleOpen {
    fn from(open: Option<bool>) -> Self {
        match open {
            Some(b) => Self::Controlled(b),
            None => Self::Uncontrolled,
        }
    }
}

impl JsValue for CollapsibleOpen {
    fn ts_type(_types: &mut TsTypes) -> String {
        "boolean | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(false)),
            _ => value
                .as_bool()
                .map(Self::Controlled)
                .ok_or_else(|| value.expected("a boolean or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(b) => b.to_js(host),
        }
    }
}

#[derive(Clone)]
struct CollapsibleStateCtx {
    open: Memo<bool>,
    disabled: Prop<bool>,
    set_open: Rc<dyn Fn(bool)>,
}

/// Props of [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleProps {
    /// Controlled open state (`Uncontrolled` / JS `undefined` lets the collapsible manage its own
    /// state from `default_open`).
    #[prop(default)]
    pub open: Prop<CollapsibleOpen>,
    /// Initial expanded state when operating in uncontrolled mode.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Disables context-connected [`CollapsibleTrigger`] toggling while `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Animates height reveal when `true` (default) and `reduce_motion()` is `false`. Always
    /// bypassed immediately under reduced motion.
    #[prop(default = true)]
    pub reveal: Prop<bool>,
    /// Always-shown trigger/summary slot (e.g. a [`CollapsibleTrigger`] and summary text).
    pub trigger: Prop<Option<Slot>>,
    /// Expandable body content shown while `open` is `true`.
    pub children: Prop<Children>,
}

/// Events emitted by [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleEvent {
    /// Emitted once whenever a context-connected [`CollapsibleTrigger`] toggles the collapsible.
    #[args(open)]
    OpenChange(bool),
}

/// Disclosure region built on `nsh_base::collapsible()` with controlled and uncontrolled modes,
/// context-connected [`CollapsibleTrigger`] support, and reduced-motion-aware height reveal.
#[component]
pub fn Collapsible(props: CollapsibleProps, cx: Scope<CollapsibleEvent>) -> impl IntoElement {
    let open_prop = props.open;
    let disabled = props.disabled;
    let internal = signal(props.default_open.get_untracked());

    let is_open = computed(move || match open_prop.get() {
        CollapsibleOpen::Controlled(on) => on,
        CollapsibleOpen::Uncontrolled => internal.get(),
    });

    let set_open: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if disabled.get_untracked() {
            return;
        }
        if matches!(open_prop.get_untracked(), CollapsibleOpen::Uncontrolled) {
            internal.set(next);
        }
        cx.emit(CollapsibleEvent::OpenChange(next));
    });

    provide_context(CollapsibleStateCtx {
        open: is_open,
        disabled,
        set_open,
    });

    nsh_base::collapsible()
        .open(is_open)
        .reveal(move || props.reveal.get() && !reduce_motion())
        .content(view().child(props.children))
        .child(view().child(props.trigger.place(|trigger| trigger)))
}

/// Props of [`CollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleTriggerProps {
    /// Optional explicit controlled open state. Omit (`Uncontrolled`) to follow an enclosing
    /// [`Collapsible`] via context or use standalone `default_open`.
    #[prop(default)]
    pub open: Prop<CollapsibleOpen>,
    /// Initial open state when rendered standalone without an enclosing [`Collapsible`].
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Visual style: `"button"` (ghost `sm` button with leading chevron) or `"heading"` (muted
    /// sidebar group heading with trailing chevron).
    #[prop(default)]
    pub look: Prop<CollapsibleTriggerLook>,
    /// Disables pointer and keyboard activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional visible label string (also used as default screen-reader name when
    /// `accessibility_label` is omitted).
    pub label: Prop<Option<SharedString>>,
    /// Screen-reader name override (defaults to `label` when omitted).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom child content (text or elements); falls back to `label` when empty.
    pub children: Prop<Children>,
}

/// Events emitted by [`CollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleTriggerEvent {
    /// Emitted once per pointer or keyboard activation with the requested next `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Disclosure button (`button` or `heading` look) with a rotating chevron (reduced-motion safe)
/// exposing `accessibilityState.expanded` to screen readers and supporting both pointer click and
/// keyboard Space/Return activation.
#[component]
pub fn CollapsibleTrigger(
    props: CollapsibleTriggerProps,
    cx: Scope<CollapsibleTriggerEvent>,
) -> impl IntoElement {
    let parent = use_context::<CollapsibleStateCtx>();
    let parent_for_open = parent.clone();
    let parent_for_disabled = parent.clone();
    let parent_for_press = parent;

    let open_prop = props.open;
    let internal = signal(props.default_open.get_untracked());

    let is_open = computed(move || match open_prop.get() {
        CollapsibleOpen::Controlled(on) => on,
        CollapsibleOpen::Uncontrolled => {
            if let Some(ref ctx) = parent_for_open {
                ctx.open.get()
            } else {
                internal.get()
            }
        }
    });

    let is_disabled = computed(move || {
        props.disabled.get()
            || parent_for_disabled
                .as_ref()
                .is_some_and(|ctx| ctx.disabled.get())
    });

    let activate = move || {
        if is_disabled.get_untracked() {
            return;
        }
        let next = !is_open.get_untracked();
        match open_prop.get_untracked() {
            CollapsibleOpen::Controlled(_) => {
                cx.emit(CollapsibleTriggerEvent::OpenChange(next));
            }
            CollapsibleOpen::Uncontrolled => {
                if let Some(ref ctx) = parent_for_press {
                    (ctx.set_open)(next);
                } else {
                    internal.set(next);
                }
                cx.emit(CollapsibleTriggerEvent::OpenChange(next));
            }
        }
    };

    let a11y_label = move || {
        props
            .accessibility_label
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| props.label.get().filter(|s| !s.is_empty()))
    };

    let look = props.look.get_untracked();
    if look == CollapsibleTriggerLook::Heading {
        return nsh_base::button()
            .disabled(is_disabled)
            .accessibility_label(a11y_label)
            .expanded(move || Some(is_open.get()))
            .app_class(collapsible_heading_trigger_classes())
            .on_press(move |_: &()| activate())
            .child(when(
                move || props.label.get().is_some_and(|s| !s.is_empty()),
                move || {
                    text(move || props.label.get().unwrap_or_default())
                        .app_class(COLLAPSIBLE_HEADING_TEXT_CLASS)
                },
            ))
            .children_each(props.children, |child, _| {
                if child.is_text() {
                    text("")
                        .app_class(COLLAPSIBLE_HEADING_TEXT_CLASS)
                        .child(child)
                        .into_element()
                } else {
                    child.into_element()
                }
            })
            .child(
                icon()
                    .name("chevron-down")
                    .icon_class(move || {
                        Some(SharedString::from(collapsible_chevron_classes(
                            CollapsibleTriggerLook::Heading,
                            is_open.get(),
                        )))
                    }),
            )
            .into_element();
    }

    button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .app_class(COLLAPSIBLE_BUTTON_TRIGGER_CLASS)
        .disabled(is_disabled)
        .accessibility_label(a11y_label)
        .expanded(move || Some(is_open.get()))
        .on_press(move |_: &()| activate())
        .child(
            icon()
                .name("chevron-right")
                .icon_class(move || {
                    Some(SharedString::from(collapsible_chevron_classes(
                        CollapsibleTriggerLook::Button,
                        is_open.get(),
                    )))
                }),
        )
        .child(when(
            move || props.label.get().is_some_and(|s| !s.is_empty()),
            move || {
                text(move || props.label.get().unwrap_or_default())
                    .app_class("text-sm font-medium text-foreground")
            },
        ))
        .child(props.children)
        .into_element()
}

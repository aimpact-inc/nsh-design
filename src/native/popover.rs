//! Native Rust `Popover` component built on `nsh_base::popover()`, sharing single-owner
//! `track_overlay()` bookkeeping and `popup_surface()` styling.

use nsh_base::OpenChangeReason;
use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::native::overlay::track_overlay;
use crate::native::popup::popup_surface;
use crate::recipes::{MOTION_POPUP_HIDDEN, cn};

/// Default width, gap, and padding classes for [`Popover`] content (`w-72 gap-2 p-4`).
pub const POPOVER_CONTENT_BASE: &str = "w-72 gap-2 p-4";

/// Default gap (in points) between a [`Popover`] trigger/anchor and its popup surface.
pub const POPOVER_DEFAULT_OFFSET: f32 = 4.0;

/// Computes the popup surface Tailwind classes for [`Popover`], merging [`popup_surface`],
/// [`POPOVER_CONTENT_BASE`], and any caller override classes.
pub fn popover_popup_classes(extra: Option<&str>) -> String {
    let surface = popup_surface();
    cn(&[&surface, POPOVER_CONTENT_BASE, extra.unwrap_or("")])
}

/// Composable typed Rust popover recipe for pure-Rust consumers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PopoverStyle {
    /// Optional additional classes merged after the default `w-72 gap-2 p-4` popup surface.
    pub extra_class: Option<SharedString>,
}

/// Starts a typed [`PopoverStyle`] recipe builder.
pub const fn popover_style() -> PopoverStyle {
    PopoverStyle { extra_class: None }
}

impl PopoverStyle {
    /// Appends caller width/layout classes onto the popover surface recipe.
    pub fn extra_class(mut self, class: impl Into<SharedString>) -> Self {
        self.extra_class = Some(class.into());
        self
    }

    /// Resolves the popup surface Tailwind class string (`popover_popup_classes`).
    pub fn popup_class(&self) -> String {
        popover_popup_classes(self.extra_class.as_deref())
    }

    /// Applies reactive `popup_class`, entrance/exit hidden state classes, and default `4 pt`
    /// offset directly to a host-owned `nsh_base::popover()` without adding a wrapper.
    pub fn apply(self, element: nsh_base::PopoverElement) -> nsh_base::PopoverElement {
        let extra = self.extra_class;
        element
            .offset(px(POPOVER_DEFAULT_OFFSET))
            .popup_class(move || Some(SharedString::from(popover_popup_classes(extra.as_deref()))))
            .popup_starting_class(MOTION_POPUP_HIDDEN)
            .popup_ending_class(MOTION_POPUP_HIDDEN)
    }
}

/// Props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// Controlled open state (`Some(true)` / `Some(false)`). Omit (`None`) for uncontrolled mode.
    pub open: Prop<Option<bool>>,
    /// Initial open state while operating in uncontrolled mode.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Side of the trigger or anchor where the popup opens (default `Placement::Bottom`).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the placement side (default `Align::Center`).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Gap in points between the trigger/anchor and popup surface (default `4 pt`).
    #[prop(default = Points(POPOVER_DEFAULT_OFFSET))]
    pub offset: Prop<Points>,
    /// Minimum distance in points kept from safe-area edges (default `0 pt`).
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Whether Escape and the Android back button close the popover (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether pressing outside the popover closes it (default `true`).
    #[prop(default = true)]
    pub close_on_press_outside: Prop<bool>,
    /// Optional external element target to anchor placement against instead of the trigger.
    #[prop(default)]
    pub anchor: Prop<Option<ElementTarget>>,
    /// Optional width and layout classes merged onto the popup surface (`w-72 gap-2 p-4` default).
    pub popup_class: Prop<Option<SharedString>>,
    /// Trigger element that toggles and anchors the popover.
    pub trigger: Prop<Option<Slot>>,
    /// Popover content rendered lazily while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Popover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// Fired when the popover requests or completes opening/closing, with the triggering reason.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Fired once the popup is mounted and visible.
    Open,
    /// Fired once the popup has closed and finished any exit transition.
    Close,
    /// Fired when the user attempts dismissal via Escape, back button, or outside press.
    Cancel,
    /// Fired when the popup is positioned relative to its trigger or anchor.
    #[args(placement, bounds, available)]
    Position(Placement, Bounds<Points>, Size<Points>),
}

/// Anchored popover surface built on `nsh_base::popover()`: shares single-owner
/// [`track_overlay`] bookkeeping, [`popup_surface`] styling (`w-72 gap-2 p-4`), controlled and
/// uncontrolled open state, Escape and outside-press dismissal, desktop focus restoration, and
/// safe cleanup when its trigger or owner unmounts.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let shown = signal(props.default_open.get_untracked());
    let open_prop = props.open;

    track_overlay(move || open_prop.get().unwrap_or_else(|| shown.get()));

    nsh_base::popover()
        .open(props.open)
        .default_open(props.default_open)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .margin(props.margin)
        .close_on_escape(props.close_on_escape)
        .close_on_press_outside(props.close_on_press_outside)
        .anchor(props.anchor)
        .popup_class(move || {
            let extra = props.popup_class.get();
            Some(SharedString::from(popover_popup_classes(extra.as_deref())))
        })
        .popup_starting_class(MOTION_POPUP_HIDDEN)
        .popup_ending_class(MOTION_POPUP_HIDDEN)
        .trigger(props.trigger.place(|el| el))
        .on_open_change(move |event: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, reason) = *event {
                if open_prop.get_untracked().is_none() {
                    shown.set(next);
                }
                cx.emit(PopoverEvent::OpenChange(next, reason));
            }
        })
        .on_open(move |_: &()| cx.emit(PopoverEvent::Open))
        .on_close(move |_: &()| cx.emit(PopoverEvent::Close))
        .on_cancel(move |_: &()| cx.emit(PopoverEvent::Cancel))
        .on_position(move |event: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::Position(placement, bounds, available) = *event {
                cx.emit(PopoverEvent::Position(placement, bounds, available));
            }
        })
        .child(props.children)
}

//! Native Rust `HoverCard` component built on `nsh_base::hover_card()`, sharing
//! [`popup_surface`] styling with hover/focus delays, reduced-motion handling, and clean unmount.

use nsh_base::OpenChangeReason;
use nsh_core::prelude::*;

use crate::native::popup::popup_surface;
use crate::recipes::{MOTION_POPUP_HIDDEN, cn};

/// Default width, gap, and padding classes for [`HoverCard`] content (`w-64 gap-2 p-4`).
pub const HOVER_CARD_CONTENT_BASE: &str = "w-64 gap-2 p-4";

/// Default gap (in points) between a [`HoverCard`] trigger and its preview popup.
pub const HOVER_CARD_DEFAULT_OFFSET: f32 = 4.0;

/// Default hover open delay in milliseconds (matching `nsh_base::HoverCardProps`).
pub const HOVER_CARD_DEFAULT_OPEN_DELAY_MS: f64 = 600.0;

/// Default hover close delay in milliseconds (matching `nsh_base::HoverCardProps`).
pub const HOVER_CARD_DEFAULT_CLOSE_DELAY_MS: f64 = 300.0;

/// Computes the popup surface Tailwind classes for [`HoverCard`], merging [`popup_surface`],
/// [`HOVER_CARD_CONTENT_BASE`], and any caller override classes.
pub fn hover_card_popup_classes(extra: Option<&str>) -> String {
    let surface = popup_surface();
    cn(&[&surface, HOVER_CARD_CONTENT_BASE, extra.unwrap_or("")])
}

/// Composable typed Rust hover-card recipe for pure-Rust consumers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HoverCardStyle {
    /// Optional additional classes merged after the default `w-64 gap-2 p-4` popup surface.
    pub extra_class: Option<SharedString>,
}

/// Starts a typed [`HoverCardStyle`] recipe builder.
pub const fn hover_card_style() -> HoverCardStyle {
    HoverCardStyle { extra_class: None }
}

impl HoverCardStyle {
    /// Appends caller width/layout classes onto the hover card surface recipe.
    pub fn extra_class(mut self, class: impl Into<SharedString>) -> Self {
        self.extra_class = Some(class.into());
        self
    }

    /// Resolves the hover card popup Tailwind class string (`hover_card_popup_classes`).
    pub fn popup_class(&self) -> String {
        hover_card_popup_classes(self.extra_class.as_deref())
    }

    /// Applies reactive `popup_class`, entrance/exit hidden state classes, and default `4 pt`
    /// offset directly to a host-owned `nsh_base::hover_card()` without adding a wrapper.
    pub fn apply(self, element: nsh_base::HoverCardElement) -> nsh_base::HoverCardElement {
        let extra = self.extra_class;
        element
            .offset(px(HOVER_CARD_DEFAULT_OFFSET))
            .popup_class(move || {
                Some(SharedString::from(hover_card_popup_classes(
                    extra.as_deref(),
                )))
            })
            .popup_starting_class(MOTION_POPUP_HIDDEN)
            .popup_ending_class(MOTION_POPUP_HIDDEN)
    }
}

/// Props of [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardProps {
    /// Controlled open state (`Some(true)` / `Some(false)`). Omit (`None`) for uncontrolled mode.
    pub open: Prop<Option<bool>>,
    /// Initial open state while uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Delay in milliseconds the pointer rests on the trigger before opening (default `600 ms`).
    #[prop(default = HOVER_CARD_DEFAULT_OPEN_DELAY_MS)]
    pub open_delay: Prop<f64>,
    /// Delay in milliseconds after leaving both trigger and card before closing (default `300 ms`).
    #[prop(default = HOVER_CARD_DEFAULT_CLOSE_DELAY_MS)]
    pub close_delay: Prop<f64>,
    /// Side of the trigger where the preview opens (default `Placement::Bottom`).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the placement side (default `Align::Center`).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Gap in points between the trigger and preview card (default `4 pt`).
    #[prop(default = Points(HOVER_CARD_DEFAULT_OFFSET))]
    pub offset: Prop<Points>,
    /// Minimum distance in points kept from safe-area edges (default `0 pt`).
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Optional width and layout classes merged onto the preview surface (`w-64 gap-2 p-4` default).
    pub popup_class: Prop<Option<SharedString>>,
    /// Element being previewed (hovered on desktop, pressed on touch devices, focused in terminal).
    pub trigger: Prop<Option<Slot>>,
    /// Preview card content rendered lazily while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoverCardEvent {
    /// Fired when the card requests or completes opening/closing, with the triggering reason.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Fired once the preview card is shown.
    Open,
    /// Fired once the preview card has closed and finished any exit transition.
    Close,
    /// Fired when the preview card is positioned relative to its trigger.
    #[args(placement, bounds, available)]
    Position(Placement, Bounds<Points>, Size<Points>),
}

/// Passive hover/focus preview card built on `nsh_base::hover_card()` with [`popup_surface`]
/// styling (`w-64 gap-2 p-4`), configurable `open_delay` / `close_delay`, native reduced-motion
/// handling, and clean timer/overlay teardown on unmount. Does not register with `overlay_open()`.
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<HoverCardEvent>) -> impl IntoElement {
    nsh_base::hover_card()
        .open(props.open)
        .default_open(props.default_open)
        .open_delay(props.open_delay)
        .close_delay(props.close_delay)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .margin(props.margin)
        .popup_class(move || {
            let extra = props.popup_class.get();
            Some(SharedString::from(hover_card_popup_classes(
                extra.as_deref(),
            )))
        })
        .popup_starting_class(MOTION_POPUP_HIDDEN)
        .popup_ending_class(MOTION_POPUP_HIDDEN)
        .trigger(props.trigger.place(|el| el))
        .on_open_change(move |event: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::OpenChange(next, reason) = *event {
                cx.emit(HoverCardEvent::OpenChange(next, reason));
            }
        })
        .on_open(move |_: &()| cx.emit(HoverCardEvent::Open))
        .on_close(move |_: &()| cx.emit(HoverCardEvent::Close))
        .on_position(move |event: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::Position(placement, bounds, available) = *event {
                cx.emit(HoverCardEvent::Position(placement, bounds, available));
            }
        })
        .child(props.children)
}

//! Native Rust `Tooltip` component built on `nsh_base::tooltip()` and `Element::tooltip(...)`.

use nsh_base::OpenChangeReason;
use nsh_core::prelude::*;

use crate::recipes::{
    MOTION_POPUP_HIDDEN, TOOLTIP_SHORTCUT_CLASS, TOOLTIP_TEXT_CLASS, tooltip_box,
};

/// Props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Short tip text naming what the trigger control does (`TooltipContent`).
    pub content: Prop<SharedString>,
    /// Optional keyboard shortcut rendered in monospace beside `content`.
    pub shortcut: Prop<Option<SharedString>>,
    /// Side of the trigger where the tooltip opens (`top` by default).
    #[prop(default = Placement::Top)]
    pub placement: Prop<Placement>,
    /// Alignment along the placement edge (`center` by default).
    #[prop(default = Align::Center)]
    pub align: Prop<Align>,
    /// Gap between the trigger and the tooltip bubble (default `4 pt`).
    #[prop(default = Points(4.0))]
    pub offset: Prop<Points>,
    /// Minimum margin kept from the safe-area edges (default `4 pt`).
    #[prop(default = Points(4.0))]
    pub margin: Prop<Points>,
    /// Hover delay in milliseconds before showing (default `500 ms`; keyboard focus shows at once).
    #[prop(default = 500.0)]
    pub delay: Prop<f64>,
    /// Disables the tooltip completely so hover and focus neither show it nor emit open changes.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional controlled open state (`None` for uncontrolled hover/focus ownership).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (`false` by default).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional test ID placed on the tooltip bubble overlay itself.
    pub bubble_test_id: Prop<Option<SharedString>>,
    /// Trigger element described by the tooltip (keeps its own focus stop; wrapper adds none).
    pub children: Prop<Children>,
}

/// Events emitted by [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TooltipEvent {
    /// Emitted when pointer hover or keyboard focus requests opening or closing the tooltip.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Emitted once the tooltip bubble is shown.
    Open,
    /// Emitted once the tooltip bubble has closed (after any exit transition).
    Close,
}

/// Builds a standalone `nsh-design`-styled `nsh_base::TooltipElement` for direct `.tooltip(...)`
/// attachment on any pure-Rust element without introducing a wrapper `view()`.
pub fn tooltip_bubble(
    content: impl IntoReactive<SharedString>,
    shortcut: impl IntoReactive<Option<SharedString>>,
) -> nsh_base::TooltipElement {
    let shortcut = shortcut.into_reactive();
    let shortcut_for_when = shortcut.clone();
    nsh_base::tooltip()
        .placement(Placement::Top)
        .offset(px(4.0))
        .app_class(tooltip_box())
        .starting_class(MOTION_POPUP_HIDDEN)
        .ending_class(MOTION_POPUP_HIDDEN)
        .child(text(content).app_class(TOOLTIP_TEXT_CLASS))
        .child(when(
            move || shortcut_for_when.get().is_some_and(|s| !s.is_empty()),
            move || {
                let shortcut_for_text = shortcut.clone();
                text(move || shortcut_for_text.get().unwrap_or_default())
                    .app_class(TOOLTIP_SHORTCUT_CLASS)
            },
        ))
}

/// Inverted (`bg-foreground`, `text-background`) tooltip shown on pointer hover and keyboard
/// focus, respecting reduced motion (`PopupPresence` skips entrance/exit transitions under
/// `reduce_motion()`) without adding an extra focus stop or registering with `overlay_open()`.
#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<TooltipEvent>) -> impl IntoElement {
    let bubble_tid = props
        .bubble_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());

    let tip = nsh_base::tooltip()
        .when_some(bubble_tid, |el, id| el.test_id(&id))
        .open(props.open)
        .default_open(props.default_open)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .margin(props.margin)
        .delay(props.delay)
        .disabled(props.disabled)
        .app_class(tooltip_box())
        .starting_class(MOTION_POPUP_HIDDEN)
        .ending_class(MOTION_POPUP_HIDDEN)
        .on_open_change(move |event: &nsh_base::TooltipEvent| {
            if let nsh_base::TooltipEvent::OpenChange(open, reason) = *event {
                cx.emit(TooltipEvent::OpenChange(open, reason));
            }
        })
        .on_open(move |_: &()| cx.emit(TooltipEvent::Open))
        .on_close(move |_: &()| cx.emit(TooltipEvent::Close))
        .child(text(props.content).app_class(TOOLTIP_TEXT_CLASS))
        .child(when(
            move || props.shortcut.get().is_some_and(|s| !s.is_empty()),
            move || {
                text(move || props.shortcut.get().unwrap_or_default())
                    .app_class(TOOLTIP_SHORTCUT_CLASS)
            },
        ));

    view().focusable(false).tooltip(tip).child(props.children)
}

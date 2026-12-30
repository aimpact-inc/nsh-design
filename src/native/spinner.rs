//! Native Rust `Spinner` component used standalone and inside `Button(loading = true)`.

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::native::icon_motion::rest_icons;
use crate::runtime::ui_strings;

/// Props of [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// Optional status text shown beside the spinner and announced to screen readers.
    pub label: Prop<Option<SharedString>>,
    /// Screen-reader announcement when `label` is omitted (defaults to `ui_strings().loading`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Size and color classes forwarded to the spinning `loader-circle` icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// Optional inherited foreground class override for TSX `Foreground` bridging.
    pub inherited_class: Prop<Option<SharedString>>,
}

/// Spinning `loader-circle` indicator (still under `reduce_motion()`) announced as one busy
/// `progressbar` element.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    // It already turns.
    rest_icons();
    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(move || {
            Some(
                props
                    .label
                    .get()
                    .or_else(|| props.accessibility_label.get())
                    .unwrap_or_else(|| ui_strings().loading),
            )
        })
        .accessibility_state(AccessibilityState {
            busy: true,
            ..AccessibilityState::default()
        })
        .app_class("flex-row items-center gap-2")
        .child(
            view()
                .app_class(move || {
                    if reduce_motion() {
                        None
                    } else {
                        Some(SharedString::from("animate-spin"))
                    }
                })
                .child(
                    icon()
                        .name("loader-circle")
                        .icon_class(props.icon_class)
                        .inherited_class(props.inherited_class),
                ),
        )
        .child(when(
            move || props.label.get().is_some_and(|text| !text.is_empty()),
            move || {
                text(move || props.label.get().unwrap_or_default())
                    .app_class("text-sm text-muted-foreground")
            },
        ))
}

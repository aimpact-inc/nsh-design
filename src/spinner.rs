//! Busy indicator spinner rendered with Lucide's `loader-circle` icon and
//! optional muted status label.

use nsh_base::theme;
use nsh_core::{AccessibilityRole, AccessibilityState, prelude::*};

use crate::icon::icon_by_name;
use crate::runtime::ui_labels;
use crate::specs::{SPINNER_GAP_PT, SPINNER_ICON};

/// Props for the native [`Spinner`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// Optional status text shown beside the spinner and read by screen readers.
    pub label: Prop<Option<SharedString>>,
    /// Screen reader label when `label` is omitted (defaults to per-engine `UiLabels::loading`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional Tailwind classes applied to the inner icon (e.g. size or tint override).
    pub icon_class: Prop<Option<SharedString>>,
}

/// Turning `loader-circle` busy indicator (still under reduced motion) with an
/// optional muted label beside it, read as one `progressbar` element.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let label = props.label;
    let a11y_label = props.accessibility_label;
    let icon_class = props.icon_class;

    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .label(move || {
            label
                .get()
                .filter(|s| !s.is_empty())
                .or_else(|| a11y_label.get().filter(|s| !s.is_empty()))
                .unwrap_or_else(|| ui_labels().loading)
        })
        .accessibility_state(AccessibilityState {
            busy: true,
            ..AccessibilityState::default()
        })
        .flex_row()
        .items_center()
        .gap(px(SPINNER_GAP_PT))
        .child(
            view()
                .style_when(move || !reduce_motion(), |s| s.animate_spin())
                .child(icon_by_name(SPINNER_ICON).app_class(icon_class)),
        )
        .child(dynamic(move || {
            label
                .get()
                .filter(|s| !s.is_empty())
                .map(|copy| text(copy).text_sm().text_color(move || theme().muted_foreground))
        }))
}

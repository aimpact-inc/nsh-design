//! Native Rust `Separator` component (`h-px w-full` or `h-full w-px`, decorative by default).

use nsh_core::prelude::*;

use crate::recipes::{SeparatorOrientation, separator_classes};

/// Props of [`Separator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SeparatorProps {
    /// Orientation of the 1 pt `bg-border` hairline (`"horizontal"` or `"vertical"`).
    #[prop(default)]
    pub orientation: Prop<SeparatorOrientation>,
    /// When `true` (default), hides the divider from assistive technology. Set to `false` to
    /// expose an accessible divider with orientation metadata.
    #[prop(default = true)]
    pub decorative: Prop<bool>,
}

/// A 1 pt `bg-border` hairline divider, horizontal or vertical, decorative by default.
#[component]
pub fn Separator(props: SeparatorProps) -> impl IntoElement {
    let orientation = props.orientation;
    let decorative = props.decorative;

    view()
        .accessibility_elements_hidden(decorative)
        .accessible(move || !decorative.get())
        .accessibility_orientation(move || {
            (!decorative.get()).then(|| orientation.get().to_axis())
        })
        .app_class(move || Some(SharedString::from(separator_classes(orientation.get()))))
}

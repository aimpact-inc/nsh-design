//! Native Rust `Icon` component backed by `nsh_core::prelude::svg` and `currentColor`.

use nsh_core::element::Style;
use nsh_core::prelude::*;
use nsh_core::{StyleDecl, StyleKey};

use crate::native::foreground::use_foreground;
use crate::recipes::icon_classes;
#[cfg(not(feature = "kubai"))]
use crate::runtime::cached_icon_src;

/// Props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// Lucide icon name from the bundled 202-icon catalog (e.g. `"circle-check"`, `"star"`).
    pub name: Prop<SharedString>,
    /// Explicit width and height in points; wins over inherited or class-based dimensions.
    pub size: Prop<Option<f32>>,
    /// Color (`text-*` or `tint-*`) and size classes for the icon glyph.
    pub icon_class: Prop<Option<SharedString>>,
    /// Optional inherited foreground class override (used by thin TSX adapters to bridge JS
    /// `Foreground` context). When omitted, inherits from Rust's `ForegroundCtx`.
    pub inherited_class: Prop<Option<SharedString>>,
    /// Accessible name when the icon carries meaning; omitted icons are hidden from screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn explicit_size_style(size: Option<f32>) -> Style {
    let Some(s) = size.filter(|v| v.is_finite() && *v >= 0.0) else {
        return Style::default();
    };
    let mut decls = Vec::with_capacity(2);
    if let Ok(w) = StyleKey::Width.length_value(px(s).into()) {
        decls.push(StyleDecl::Set(StyleKey::Width, w));
    }
    if let Ok(h) = StyleKey::Height.length_value(px(s).into()) {
        decls.push(StyleDecl::Set(StyleKey::Height, h));
    }
    Style::from_decls(decls)
}

/// Bundled vector icon: Lucide via `nsh_core::prelude::svg` with `stroke="currentColor"`, or the
/// Kubai line drawing of the same name with the `kubai` feature.
///
/// Untinted icons inherit their parent control's foreground color and icon size reactively.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let classes = move || {
        icon_classes(
            &props.icon_class.get().unwrap_or_default(),
            &props.inherited_class.get().unwrap_or_else(use_foreground),
            props.size.get().is_some(),
        )
    };
    #[cfg(not(feature = "kubai"))]
    let drawn = svg(move || cached_icon_src(&props.name.get()));
    // Kubai draws on canvases of a given width, so the size a class sets has to be read first.
    #[cfg(feature = "kubai")]
    let drawn = view()
        .role(AccessibilityRole::Image)
        .child(crate::native::kubai::drawing(
            move || props.name.get(),
            move || {
                props
                    .size
                    .get()
                    .unwrap_or_else(|| crate::recipes::icon_points(&classes()))
            },
        ));
    drawn
        .pointer_events(PointerEvents::None)
        .accessible(move || {
            props
                .accessibility_label
                .get()
                .is_some_and(|label| !label.is_empty())
        })
        .optional_label(props.accessibility_label)
        .accessibility_elements_hidden(move || {
            !props
                .accessibility_label
                .get()
                .is_some_and(|label| !label.is_empty())
        })
        .app_class(move || Some(SharedString::from(classes())))
        .inline_style(move || explicit_size_style(props.size.get()))
}

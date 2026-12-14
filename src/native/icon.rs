//! Native Rust `Icon` component backed by `nsh_core::prelude::svg` and `currentColor`.

use nsh_core::element::Style;
use nsh_core::prelude::*;
use nsh_core::{StyleDecl, StyleKey};

use crate::native::foreground::use_foreground;
use crate::recipes::icon_classes;
use crate::runtime::cached_icon_src;

/// Props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// Lucide icon name from the bundled 197-icon catalog (e.g. `"circle-check"`, `"star"`).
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

/// Bundled Lucide vector icon rendered via `nsh_core::prelude::svg` with `stroke="currentColor"`.
///
/// Untinted icons inherit their parent control's foreground color and icon size reactively.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    svg(move || cached_icon_src(&props.name.get()))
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
        .app_class(move || {
            let own = props.icon_class.get().unwrap_or_default();
            let inherited = props
                .inherited_class
                .get()
                .unwrap_or_else(use_foreground);
            let has_explicit_size = props.size.get().is_some();
            Some(SharedString::from(icon_classes(
                &own,
                &inherited,
                has_explicit_size,
            )))
        })
        .inline_style(move || explicit_size_style(props.size.get()))
}

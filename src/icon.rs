//! Bundled Lucide vector icons rendered natively via `nsh_core::prelude::svg`
//! with `currentColor` inheritance.

use nsh_core::{
    PointerEvents,
    element::{ImageSrc, Style, StyleRefinement},
    prelude::*,
};

use crate::assets::icon_svg;
use crate::specs::ICON_SPEC;

/// Props for the native [`Icon`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// Bundled Lucide icon name (kebab-case, e.g. `"check"`, `"cloud-upload"`).
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Explicit square icon size in points. Overrides default `16 pt` and class sizing when set.
    pub size: Prop<Option<f32>>,
    /// Accessible name for standalone informative icons; when unset, the icon is decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn markup_for(name: &str) -> ImageSrc {
    let svg_doc = icon_svg(name).unwrap_or_else(|| {
        let vb = ICON_SPEC.view_box;
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{vb}" height="{vb}" viewBox="0 0 {vb} {vb}"></svg>"#)
    });
    ImageSrc::svg_markup(&svg_doc)
}

/// Renders a bundled Lucide icon tinted via `currentColor` (`text_color` inheritance).
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let name = props.name;
    let explicit_size = props.size;
    let label = props.accessibility_label;

    svg(move || markup_for(&name.get()))
        .flex_shrink_0()
        .pointer_events(PointerEvents::None)
        .size(px(ICON_SPEC.default_size_pt))
        // Explicit numeric `size` takes precedence over class-based size utilities.
        .state_inline_style(move || match explicit_size.get() {
            Some(pt) if pt.is_finite() && pt > 0.0 => {
                Style::from(StyleRefinement::default().size(px(pt)))
            }
            _ => Style::default(),
        })
        .accessible(move || label.get().is_some())
        .accessibility_elements_hidden(move || label.get().is_none())
        .optional_label(label)
}

/// Ergonomic Rust constructor for a bundled Lucide [`Icon`] by name.
pub fn icon_by_name(name: impl Into<SharedString>) -> IconElement {
    icon().name(name.into())
}

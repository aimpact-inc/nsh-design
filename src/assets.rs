//! Offline bundled variable font bytes, Lucide SVG shapes, and license notices.

pub use crate::generated::assets::{
    INTER_VERSION, INTER_WOFF2, JETBRAINS_MONO_VERSION, JETBRAINS_MONO_WOFF2, LICENSE_INTER,
    LICENSE_JETBRAINS_MONO, LICENSE_LUCIDE, LUCIDE_ICONS, LUCIDE_VERSION, icon_shape,
};

use crate::generated::controls::ICON_SPEC;

/// Iterates over all bundled Lucide icon names in sorted order.
pub fn icon_names() -> impl ExactSizeIterator<Item = &'static str> {
    LUCIDE_ICONS.iter().map(|&(name, _)| name)
}

/// Wraps a bundled Lucide icon's inner paths in a complete `currentColor` SVG document
/// using the shared [`ICON_SPEC`] geometry.
pub fn icon_svg(name: &str) -> Option<String> {
    let body = icon_shape(name)?;
    let vb = ICON_SPEC.view_box;
    let sw = ICON_SPEC.stroke_width;
    let cap = ICON_SPEC.stroke_linecap;
    let join = ICON_SPEC.stroke_linejoin;
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{vb}" height="{vb}" viewBox="0 0 {vb} {vb}" fill="none" stroke="currentColor" stroke-width="{sw}" stroke-linecap="{cap}" stroke-linejoin="{join}">{body}</svg>"#
    ))
}

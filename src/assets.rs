//! Shared offline font and Lucide icon asset metadata, bytes, and license notices.

use crate::generated::{fonts, icons};

/// Metadata, license notice, and embedded WOFF2 bytes for one bundled font asset.
pub type FontAsset = fonts::FontAssetData;

/// Bundled font assets generated from `data/assets.json` (Inter and JetBrains Mono).
pub const FONTS: &[FontAsset] = fonts::FONTS;

/// Metadata and license notice for the bundled Lucide icon selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconCatalogInfo {
    pub package: &'static str,
    pub version: &'static str,
    pub license_file: &'static str,
    pub license_text: &'static str,
    pub view_box: &'static str,
    pub stroke_width: &'static str,
    pub count: usize,
}

/// Pinned Lucide icon catalog metadata generated from `data/assets.json`.
pub const ICON_CATALOG: IconCatalogInfo = IconCatalogInfo {
    package: icons::PACKAGE,
    version: icons::VERSION,
    license_file: icons::LICENSE_FILE,
    license_text: icons::LICENSE_TEXT,
    view_box: icons::VIEW_BOX,
    stroke_width: icons::STROKE_WIDTH,
    count: icons::ICONS.len(),
};

/// Looks up a bundled font asset by slot id (`"sans"` or `"mono"`).
pub fn font_by_id(id: &str) -> Option<&'static FontAsset> {
    FONTS.iter().find(|font| font.id == id)
}

/// Looks up a bundled font asset by its registered family name (`"Inter"` or `"JetBrains Mono"`).
pub fn font_by_family(family: &str) -> Option<&'static FontAsset> {
    FONTS.iter().find(|font| font.family == family)
}

/// Iterates over all bundled Lucide icon names in sorted order.
pub fn icon_names() -> impl ExactSizeIterator<Item = &'static str> {
    icons::ICONS.iter().map(|(name, _)| *name)
}

/// Returns the inner SVG element markup for a bundled Lucide icon name.
pub fn icon_body(name: &str) -> Option<&'static str> {
    icons::icon_body(name)
}

/// Builds the full standalone SVG markup for a bundled Lucide icon name, matching `src/icon.tsx`.
pub fn icon_svg(name: &str) -> Option<String> {
    let body = icon_body(name)?;
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"none\" stroke=\"#000\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
        icons::VIEW_BOX,
        icons::STROKE_WIDTH,
        body
    ))
}

/// Builds standalone SVG markup for a bundled Lucide icon using `stroke="currentColor"` so
/// `nsh_core::prelude::svg` inherits the active `text-*` foreground color natively.
pub fn icon_svg_current_color(name: &str) -> Option<String> {
    let body = icon_body(name)?;
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
        icons::VIEW_BOX,
        icons::STROKE_WIDTH,
        body
    ))
}

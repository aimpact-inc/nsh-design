//! Shared offline font and Lucide icon asset metadata, bytes, and license notices.

/// Metadata, license notice, and embedded WOFF2 bytes for one bundled font asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontAsset {
    pub id: &'static str,
    pub family: &'static str,
    pub package: &'static str,
    pub version: &'static str,
    pub license_file: &'static str,
    pub license_text: &'static str,
    pub woff2: &'static [u8],
}

/// Bundled font assets generated from `data/assets.json` (Inter and JetBrains Mono).
/// Empty when the `fonts` Cargo feature is disabled.
#[cfg(feature = "fonts")]
pub const FONTS: &[FontAsset] = crate::generated::fonts::FONTS;

/// Bundled font assets generated from `data/assets.json` (empty when `fonts` feature is disabled).
#[cfg(not(feature = "fonts"))]
pub const FONTS: &[FontAsset] = &[];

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
#[cfg(feature = "icons")]
pub const ICON_CATALOG: IconCatalogInfo = IconCatalogInfo {
    package: crate::generated::icons::PACKAGE,
    version: crate::generated::icons::VERSION,
    license_file: crate::generated::icons::LICENSE_FILE,
    license_text: crate::generated::icons::LICENSE_TEXT,
    view_box: crate::generated::icons::VIEW_BOX,
    stroke_width: crate::generated::icons::STROKE_WIDTH,
    count: crate::generated::icons::ICONS.len(),
};

/// Empty icon catalog metadata when the `icons` Cargo feature is disabled.
#[cfg(not(feature = "icons"))]
pub const ICON_CATALOG: IconCatalogInfo = IconCatalogInfo {
    package: "",
    version: "",
    license_file: "",
    license_text: "",
    view_box: "",
    stroke_width: "",
    count: 0,
};

/// Looks up a bundled font asset by slot id (`"sans"` or `"mono"`).
/// Always returns `None` when the `fonts` Cargo feature is disabled.
pub fn font_by_id(id: &str) -> Option<&'static FontAsset> {
    FONTS.iter().find(|font| font.id == id)
}

/// Looks up a bundled font asset by its registered family name (`"Inter"` or `"JetBrains Mono"`).
/// Always returns `None` when the `fonts` Cargo feature is disabled.
pub fn font_by_family(family: &str) -> Option<&'static FontAsset> {
    FONTS.iter().find(|font| font.family == family)
}

/// Iterates over all bundled Lucide icon names in sorted order.
/// Returns an empty iterator when the `icons` Cargo feature is disabled.
#[cfg(feature = "icons")]
pub fn icon_names() -> impl ExactSizeIterator<Item = &'static str> {
    crate::generated::icons::ICONS
        .iter()
        .map(|(name, _)| *name)
}

/// Iterates over all bundled Lucide icon names in sorted order.
/// Returns an empty iterator when the `icons` Cargo feature is disabled.
#[cfg(not(feature = "icons"))]
pub fn icon_names() -> impl ExactSizeIterator<Item = &'static str> {
    std::iter::empty()
}

/// Returns the inner SVG element markup for a bundled Lucide icon name.
/// Always returns `None` when the `icons` Cargo feature is disabled.
pub fn icon_body(name: &str) -> Option<&'static str> {
    #[cfg(feature = "icons")]
    {
        crate::generated::icons::icon_body(name)
    }
    #[cfg(not(feature = "icons"))]
    {
        let _ = name;
        None
    }
}

/// Builds the full standalone SVG markup for a bundled Lucide icon name, matching `src/icon.tsx`.
/// Always returns `None` when the `icons` Cargo feature is disabled.
pub fn icon_svg(name: &str) -> Option<String> {
    #[cfg(feature = "icons")]
    {
        let body = icon_body(name)?;
        Some(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"none\" stroke=\"#000\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            crate::generated::icons::VIEW_BOX,
            crate::generated::icons::STROKE_WIDTH,
            body
        ))
    }
    #[cfg(not(feature = "icons"))]
    {
        let _ = name;
        None
    }
}

/// Builds standalone SVG markup for a bundled Lucide icon using `stroke="currentColor"` so
/// `nsh_core::prelude::svg` inherits the active `text-*` foreground color natively.
/// Always returns `None` when the `icons` Cargo feature is disabled.
pub fn icon_svg_current_color(name: &str) -> Option<String> {
    #[cfg(feature = "icons")]
    {
        let body = icon_body(name)?;
        Some(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            crate::generated::icons::VIEW_BOX,
            crate::generated::icons::STROKE_WIDTH,
            body
        ))
    }
    #[cfg(not(feature = "icons"))]
    {
        let _ = name;
        None
    }
}

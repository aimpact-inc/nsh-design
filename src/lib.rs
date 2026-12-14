#![doc = include_str!("../README.md")]

mod generated;

pub mod assets;
pub mod controls;
pub mod families;
pub mod themes;
pub mod tokens;

pub use assets::{FontAsset, ICON_CATALOG, IconCatalogInfo, FONTS, font_by_family, font_by_id, icon_body, icon_names, icon_svg};
pub use controls::{
    CardRadius, ControlDefaults, DarkSelection, FontStacks, ProgressColor, RadioIndicator,
    RuntimeSettings, StatusColors, StatusTextClasses,
};
pub use families::{FontKind, primary_family, resolve_font_family};
pub use themes::{
    ColorScheme, DesignStyle, DesignTokens, Theme, design_theme, glass_tokens, merge_tokens,
    preset_tokens,
};
pub use tokens::{
    ColorProperty, DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS, DESTRUCTIVE_FOREGROUND_TOKEN, TokenMap,
    TokenValue, color_class, color_token, destructive_text, resolve_var,
};

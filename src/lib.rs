#![doc = include_str!("../README.md")]

// D0 keeps this crate free of native module registration so NSH 0.9.0
// continues to treat nsh-design as a pure TSX nshm during the foundation phase.

pub mod assets;
pub mod defaults;
pub mod generated;
pub mod specs;
pub mod theme;

pub use crate::assets::{
    INTER_VERSION, INTER_WOFF2, JETBRAINS_MONO_VERSION, JETBRAINS_MONO_WOFF2, LICENSE_INTER,
    LICENSE_JETBRAINS_MONO, LICENSE_LUCIDE, LUCIDE_VERSION, icon_names, icon_shape, icon_svg,
};
pub use crate::defaults::{
    CardRadius, ControlDefaults, DarkSelection, FontKind, FontStacks, ProgressColor,
    RadioIndicator, StatusColors, apply_design_theme, apply_tokens, control_defaults,
    current_font_family, has_theme_snapshot, reset_control_defaults, reset_theme,
    resolve_font_family, set_control_defaults, set_theme, snapshot_initial_theme,
};
pub use crate::theme::{
    DesignStyle, DesignTokens, GlassMaterial, GlassTarget, TokenValue, color_token,
    current_color_token, design_theme, design_tokens, glass_material, glass_tokens,
    liquid_glass_tokens, merge_tokens, resolved_color_hex, theme_from_tokens,
};

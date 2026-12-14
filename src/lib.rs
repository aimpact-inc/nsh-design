#![doc = include_str!("../README.md")]

pub mod assets;
pub mod badge;
pub mod button;
pub mod card;
pub mod defaults;
pub mod generated;
pub mod icon;
pub mod runtime;
pub mod specs;
pub mod spinner;
pub mod style_helpers;
pub mod theme;
pub mod typography;

use nsh_core::prelude::*;

pub use crate::assets::{
    INTER_VERSION, INTER_WOFF2, JETBRAINS_MONO_VERSION, JETBRAINS_MONO_WOFF2, LICENSE_INTER,
    LICENSE_JETBRAINS_MONO, LICENSE_LUCIDE, LUCIDE_VERSION, icon_names, icon_shape, icon_svg,
};
pub use crate::badge::{
    Badge, BadgeElement, BadgeProps, BadgeVariant, StatusIcon, StatusIconElement, StatusIconProps,
    StatusTone, apply_badge_style, badge, badge_style, badge_text_color, status_icon,
    status_icon_color, status_icon_name,
};
pub use crate::button::{
    Button, ButtonElement, ButtonEvent, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
    apply_base_button_style, apply_button_style, button, button_foreground, button_style,
};
pub use crate::card::{
    Card, CardElement, CardProps, CardSize, CardVariant, apply_card_style, card, card_action,
    card_content, card_description, card_footer, card_header, card_header_body, card_size_context,
    card_style, card_title,
};
pub use crate::defaults::{
    CardRadius, ControlDefaults, DarkSelection, FontKind, FontStacks, ProgressColor,
    RadioIndicator, StatusColors, apply_design_theme, apply_tokens, control_defaults,
    current_font_family, has_theme_snapshot, reset_control_defaults, reset_theme,
    resolve_font_family, set_control_defaults, set_theme, snapshot_initial_theme,
};
pub use crate::icon::{Icon, IconElement, IconProps, icon, icon_by_name};
pub use crate::runtime::{
    DesignRuntime, JsControlDefaults, JsFontStacks, JsUiLabels, UiLabels, reset_ui_labels,
    set_ui_labels, ui_labels,
};
pub use crate::spinner::{Spinner, SpinnerElement, SpinnerProps, spinner};
pub use crate::theme::{
    DesignStyle, DesignTokens, GlassMaterial, GlassTarget, TokenValue, color_token,
    current_color_token, design_theme, design_tokens, glass_material, glass_tokens,
    liquid_glass_tokens, merge_tokens, resolved_color_hex, theme_from_tokens,
};
pub use crate::typography::{
    Text, TextElement, TextProps, ensure_fonts, load_fonts, text as design_text,
};

/// Registers the D1 native components and runtime module under `"nsh-design/native"`.
///
/// Every `registry.register::<...>()` call stays flat and top-level so
/// `nsh package --target web` splits unused components automatically.
#[native_module("nsh-design/native")]
fn native(registry: &mut Registry) {
    registry.register::<Card>();
    registry.register::<Badge>();
    registry.register::<StatusIcon>();
    registry.register::<Button>();
    registry.register::<Icon>();
    registry.register::<Spinner>();
    registry.register::<Text>();
    registry.module::<DesignRuntime>();
}

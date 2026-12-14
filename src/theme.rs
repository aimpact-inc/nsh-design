//! Theme presets, token layer merging, CSS token resolution via `nsh-base`,
//! and floating glass material policy.

use std::collections::BTreeMap;

use nsh_base::{Theme, ThemeError};
use nsh_core::{
    Color,
    element::{AdaptiveColor, Tokens, tokens as current_tokens},
};
use serde_json::{Map, Value};

use crate::generated::themes::{
    BASE_TOKENS, BODY_TRACKING_PT, DEFAULT_DARK_TOKENS, DEFAULT_LIGHT_TOKENS, FONT_MONO_STACK,
    FONT_SANS_STACK, GLASS_DARK_TOKENS, GLASS_THEME_TOKENS, LIQUID_GLASS_EXTRA_THEME_TOKENS,
    PRESET_BLUEPRINT, PRESET_LIME, PRESET_SOFT, PRESET_STUDIO, PresetData, RawTokenValue,
};

/// Built-in NSH Design theme presets, shared with `nsh-design/themes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DesignStyle {
    /// Neutral light/dark surfaces with 12 pt radius (the default preset).
    #[default]
    Soft,
    /// Cool slate-blue surfaces with 5 pt radius.
    Blueprint,
    /// Warm paper/charcoal surfaces with 16 pt radius.
    Studio,
    /// High-contrast monochrome/indigo/lime palette with 8 pt radius.
    Lime,
}

impl DesignStyle {
    /// All four built-in presets in canonical order.
    pub const ALL: [DesignStyle; 4] = [
        DesignStyle::Soft,
        DesignStyle::Blueprint,
        DesignStyle::Studio,
        DesignStyle::Lime,
    ];

    /// The preset's kebab/lowercase identifier matching TSX `DesignStyle`.
    pub const fn as_str(self) -> &'static str {
        self.preset_data().name
    }

    /// Parses a preset name (`"soft"`, `"blueprint"`, `"studio"`, `"lime"`).
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "soft" => Some(Self::Soft),
            "blueprint" => Some(Self::Blueprint),
            "studio" => Some(Self::Studio),
            "lime" => Some(Self::Lime),
            _ => None,
        }
    }

    /// Default corner radius in points (`--radius`) for this preset.
    pub const fn radius_pt(self) -> f64 {
        self.preset_data().radius_pt
    }

    pub(crate) const fn preset_data(self) -> &'static PresetData {
        match self {
            Self::Soft => &PRESET_SOFT,
            Self::Blueprint => &PRESET_BLUEPRINT,
            Self::Studio => &PRESET_STUDIO,
            Self::Lime => &PRESET_LIME,
        }
    }
}

/// A CSS custom-property token value matching TSX `string | number`.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenValue {
    /// CSS string token (`#ffffff`, `12px`, `var(--primary)`, `color-mix(...)`, font stack).
    Str(String),
    /// Numeric token (`0`, `1.48`, `0.88`).
    Number(f64),
}

impl TokenValue {
    /// Converts this token value to a `serde_json::Value` for `nsh-base::Theme` parsing.
    pub fn to_json_value(&self) -> Value {
        match self {
            Self::Str(s) => Value::String(s.clone()),
            Self::Number(n) => {
                if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                    Value::from(*n as i64)
                } else {
                    serde_json::Number::from_f64(*n)
                        .map(Value::Number)
                        .unwrap_or_else(|| Value::String(n.to_string()))
                }
            }
        }
    }

    /// Parses a JSON string or number into a [`TokenValue`].
    pub fn from_json_value(value: &Value) -> Option<Self> {
        match value {
            Value::String(s) => Some(Self::Str(s.clone())),
            Value::Number(n) => n.as_f64().map(Self::Number),
            _ => None,
        }
    }
}

impl From<&str> for TokenValue {
    fn from(value: &str) -> Self {
        Self::Str(value.to_owned())
    }
}

impl From<String> for TokenValue {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}

impl From<f64> for TokenValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<f32> for TokenValue {
    fn from(value: f32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<i32> for TokenValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<RawTokenValue> for TokenValue {
    fn from(value: RawTokenValue) -> Self {
        match value {
            RawTokenValue::Str(s) => Self::Str(s.to_owned()),
            RawTokenValue::Number(n) => Self::Number(n),
        }
    }
}

/// Token maps matching `nsh.json`'s `theme.cssVars` and TSX `DesignTokens`.
///
/// Applications may include their own semantic tokens alongside NSH Design tokens.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DesignTokens {
    /// Appearance-independent tokens (`font-sans`, `radius`, shared colors).
    pub theme: BTreeMap<String, TokenValue>,
    /// Light-appearance overrides.
    pub light: BTreeMap<String, TokenValue>,
    /// Dark-appearance overrides.
    pub dark: BTreeMap<String, TokenValue>,
}

impl DesignTokens {
    /// Creates an empty token layer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts an appearance-independent token into `theme`.
    pub fn with_theme(mut self, name: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.theme.insert(name.into(), value.into());
        self
    }

    /// Inserts a light-appearance token into `light`.
    pub fn with_light(mut self, name: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.light.insert(name.into(), value.into());
        self
    }

    /// Inserts a dark-appearance token into `dark`.
    pub fn with_dark(mut self, name: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.dark.insert(name.into(), value.into());
        self
    }

    /// Reads a `cssVars`-shaped JSON object (`{ theme?, light?, dark? }`).
    pub fn from_json_value(value: &Value) -> Result<Self, ThemeError> {
        let Some(obj) = value.as_object() else {
            return Err(ThemeError("DesignTokens: expected a JSON object".into()));
        };
        let mut out = Self::new();
        for (section_name, target) in [
            ("theme", &mut out.theme),
            ("light", &mut out.light),
            ("dark", &mut out.dark),
        ] {
            let Some(section) = obj.get(section_name) else {
                continue;
            };
            if section.is_null() {
                continue;
            }
            let Some(entries) = section.as_object() else {
                return Err(ThemeError(format!(
                    "DesignTokens.{section_name}: expected an object"
                )));
            };
            for (key, val) in entries {
                if val.is_null() {
                    continue;
                }
                let Some(parsed) = TokenValue::from_json_value(val) else {
                    return Err(ThemeError(format!(
                        "DesignTokens.{section_name}.{key}: expected string or number, got {val}"
                    )));
                };
                target.insert(key.clone(), parsed);
            }
        }
        Ok(out)
    }

    /// Serializes these maps as `{ "theme": ..., "light": ..., "dark": ... }`.
    pub fn to_css_vars_json(&self) -> Value {
        let map_of = |entries: &BTreeMap<String, TokenValue>| {
            let mut m = Map::with_capacity(entries.len());
            for (k, v) in entries {
                m.insert(k.clone(), v.to_json_value());
            }
            Value::Object(m)
        };
        let mut css_vars = Map::with_capacity(3);
        css_vars.insert("theme".into(), map_of(&self.theme));
        css_vars.insert("light".into(), map_of(&self.light));
        css_vars.insert("dark".into(), map_of(&self.dark));
        Value::Object(css_vars)
    }

    /// Serializes these maps as an NSH theme JSON document (`{ "cssVars": { ... } }`).
    pub fn to_theme_json(&self) -> String {
        let mut root = Map::with_capacity(1);
        root.insert("cssVars".into(), self.to_css_vars_json());
        Value::Object(root).to_string()
    }
}

fn insert_raw(target: &mut BTreeMap<String, TokenValue>, entries: &[(&str, RawTokenValue)]) {
    for &(key, value) in entries {
        target.insert(key.to_owned(), value.into());
    }
}

fn format_px(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}px", value as i64)
    } else {
        format!("{value}px")
    }
}

/// Merges native NSH token maps from left to right without mutating any input.
///
/// Matches TSX `mergeTokens` layer precedence exactly:
/// - A key present in a later layer's `theme` clears earlier `light` and `dark`
///   overrides for that key.
/// - An appearance-specific `light` or `dark` entry in that same later layer
///   is more specific and wins over that layer's `theme`.
pub fn merge_tokens<'a>(layers: impl IntoIterator<Item = &'a DesignTokens>) -> DesignTokens {
    let mut out = DesignTokens::new();
    for layer in layers {
        for name in layer.theme.keys() {
            out.light.remove(name);
            out.dark.remove(name);
        }
        for (k, v) in &layer.theme {
            out.theme.insert(k.clone(), v.clone());
        }
        for (k, v) in &layer.light {
            out.light.insert(k.clone(), v.clone());
        }
        for (k, v) in &layer.dark {
            out.dark.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Composes raw `DesignTokens` for a built-in preset plus optional host override layers.
pub fn design_tokens(style: DesignStyle, layers: &[DesignTokens]) -> DesignTokens {
    let preset = style.preset_data();
    let mut base_layer = DesignTokens::new();
    base_layer
        .theme
        .insert("font-sans".into(), TokenValue::Str(FONT_SANS_STACK.into()));
    base_layer
        .theme
        .insert("font-mono".into(), TokenValue::Str(FONT_MONO_STACK.into()));
    base_layer.theme.insert(
        "tracking-body".into(),
        TokenValue::Str(format_px(BODY_TRACKING_PT)),
    );
    base_layer.theme.insert(
        "radius".into(),
        TokenValue::Str(format_px(preset.radius_pt)),
    );

    insert_raw(&mut base_layer.light, BASE_TOKENS);
    insert_raw(&mut base_layer.light, DEFAULT_LIGHT_TOKENS);
    insert_raw(&mut base_layer.light, preset.light);

    insert_raw(&mut base_layer.dark, BASE_TOKENS);
    insert_raw(&mut base_layer.dark, DEFAULT_DARK_TOKENS);
    insert_raw(&mut base_layer.dark, preset.dark);

    merge_tokens(std::iter::once(&base_layer).chain(layers.iter()))
}

/// Parses merged [`DesignTokens`] into an [`nsh_base::Theme`], reusing
/// `nsh_base::theme`'s parser for `var(--...)`, `color-mix(...)`, `calc(...)`,
/// lengths, and font families.
///
/// Rejects unreadable values just like TSX `setTheme(...)`.
pub fn theme_from_tokens(tokens: &DesignTokens) -> Result<Theme, ThemeError> {
    let json = tokens.to_theme_json();
    let (theme, ignored) = Theme::from_json_lenient(&json)?;
    if !ignored.is_empty() {
        return Err(ThemeError(ignored.join("; ")));
    }
    Ok(theme)
}

/// Composes and resolves a built-in NSH Design preset plus optional host override layers.
///
/// Calling this function does not mutate runtime state; pass the resulting theme
/// to [`crate::set_theme`] (or `nsh_core::element::set_tokens`) to install it.
pub fn design_theme(style: DesignStyle, layers: &[DesignTokens]) -> Result<Theme, ThemeError> {
    theme_from_tokens(&design_tokens(style, layers))
}

/// Opt-in floating glass surface tokens matching `glassTokens` in `nsh-design/themes`.
pub fn glass_tokens() -> DesignTokens {
    let mut out = DesignTokens::new();
    insert_raw(&mut out.theme, GLASS_THEME_TOKENS);
    insert_raw(&mut out.dark, GLASS_DARK_TOKENS);
    out
}

/// Opt-in liquid glass refraction tokens matching `liquidGlassTokens` in `nsh-design/liquid`.
pub fn liquid_glass_tokens() -> DesignTokens {
    let mut out = glass_tokens();
    insert_raw(&mut out.theme, LIQUID_GLASS_EXTRA_THEME_TOKENS);
    out
}

/// Reads an optional host color token from `tokens`, falling back to `fallback` when absent.
pub fn color_token(tokens: &Tokens, name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    tokens.color(name).unwrap_or(fallback)
}

/// Reactively reads an optional host color token from the current engine's active tokens.
pub fn current_color_token(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    color_token(&current_tokens(), name, fallback)
}

/// Formats a resolved color token as lowercase `#rrggbbaa`, matching NSH JS `token()`.
pub fn resolved_color_hex(tokens: &Tokens, name: &str, dark: bool) -> Option<String> {
    tokens.color(name).map(|c| {
        let color = Color::from(if dark { c.dark } else { c.light });
        format!("#{:08x}", color.0)
    })
}

/// Target platform fields evaluated by [`glass_material`], matching TSX `Target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlassTarget<'a> {
    /// Platform name (`"ios"`, `"macos"`, `"android"`, `"web"`, `"windows"`, `"linux"`, ...).
    pub name: &'a str,
    /// Platform version string (major version or Android API level).
    pub version: &'a str,
    /// Device idiom (`"phone"`, `"pad"`, `"desktop"`, `"terminal"`).
    pub idiom: &'a str,
}

/// Native material selected for floating surfaces, matching TSX `glassMaterial()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassMaterial {
    /// Opaque card surface (no backdrop effect).
    Solid,
    /// Translucent backdrop blur surface.
    Blur,
    /// Apple system regular glass (iOS 26+ / macOS 26+).
    Native,
}

impl GlassMaterial {
    /// Lowercase identifier matching TSX `glassMaterial()` return value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Blur => "blur",
            Self::Native => "native",
        }
    }
}

fn parse_leading_int(version: &str) -> Option<i32> {
    let digits: String = version
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}

/// Selects the floating surface material for `target` and `glass-blur` value,
/// matching `glassMaterial()` in `src/material.ts`.
pub fn glass_material(target: GlassTarget<'_>, blur: Option<f32>) -> GlassMaterial {
    let Some(blur) = blur else {
        return GlassMaterial::Solid;
    };
    if !blur.is_finite() || blur <= 0.0 || target.idiom == "terminal" {
        return GlassMaterial::Solid;
    }
    let version = parse_leading_int(target.version).unwrap_or(-1);
    match target.name {
        "ios" | "macos" => {
            if version >= 26 {
                GlassMaterial::Native
            } else {
                GlassMaterial::Blur
            }
        }
        "android" => {
            if version >= 31 {
                GlassMaterial::Blur
            } else {
                GlassMaterial::Solid
            }
        }
        "web" | "windows" => GlassMaterial::Blur,
        _ => GlassMaterial::Solid,
    }
}

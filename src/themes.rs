//! Shared theme presets (`Soft`, `Blueprint`, `Studio`, `Lime`), token layering, and glass defaults.

use std::fmt;

use crate::families::{FONT_MONO, FONT_SANS, TRACKING_BODY_PX};
use crate::generated::design::{self, PresetData};
use crate::tokens::{TokenMap, TokenValue, write_json_map};

/// Active appearance scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}

impl ColorScheme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

impl fmt::Display for ColorScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Built-in NSH Design theme presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DesignStyle {
    Soft,
    Blueprint,
    Studio,
    Lime,
}

impl Default for DesignStyle {
    fn default() -> Self {
        Self::parse(design::DEFAULT_DESIGN_STYLE).unwrap_or(Self::Soft)
    }
}

impl DesignStyle {
    /// All four built-in presets in canonical order.
    pub const ALL: [Self; 4] = [Self::Soft, Self::Blueprint, Self::Studio, Self::Lime];

    const fn data(self) -> &'static PresetData {
        match self {
            Self::Soft => &design::PRESET_SOFT,
            Self::Blueprint => &design::PRESET_BLUEPRINT,
            Self::Studio => &design::PRESET_STUDIO,
            Self::Lime => &design::PRESET_LIME,
        }
    }

    pub const fn as_str(self) -> &'static str {
        self.data().name
    }

    pub const fn radius(self) -> u32 {
        self.data().radius
    }

    /// Composes a fresh [`Theme`] for this preset with no override layers.
    pub fn theme(self) -> Theme {
        design_theme(self, std::iter::empty::<DesignTokens>())
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "soft" => Some(Self::Soft),
            "blueprint" => Some(Self::Blueprint),
            "studio" => Some(Self::Studio),
            "lime" => Some(Self::Lime),
            _ => None,
        }
    }
}

impl fmt::Display for DesignStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// NSH `Theme["cssVars"]` token layers (`theme`, `light`, `dark`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DesignTokens {
    pub theme: TokenMap,
    pub light: TokenMap,
    pub dark: TokenMap,
}

impl DesignTokens {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.theme.is_empty() && self.light.is_empty() && self.dark.is_empty()
    }

    pub fn with_theme(mut self, key: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.theme.insert(key.into(), value.into());
        self
    }

    pub fn with_light(mut self, key: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.light.insert(key.into(), value.into());
        self
    }

    pub fn with_dark(mut self, key: impl Into<String>, value: impl Into<TokenValue>) -> Self {
        self.dark.insert(key.into(), value.into());
        self
    }

    /// Flattens `theme` and the active scheme (`light` or `dark`) into one resolved token map.
    pub fn resolve(&self, scheme: ColorScheme) -> TokenMap {
        let mut resolved = self.theme.clone();
        let scheme_map = match scheme {
            ColorScheme::Light => &self.light,
            ColorScheme::Dark => &self.dark,
        };
        for (key, value) in scheme_map {
            resolved.insert(key.clone(), value.clone());
        }
        resolved
    }

    /// Looks up a single token in the given `scheme` (scheme override wins over `theme`).
    pub fn resolve_token(&self, scheme: ColorScheme, name: &str) -> Option<&TokenValue> {
        let scheme_map = match scheme {
            ColorScheme::Light => &self.light,
            ColorScheme::Dark => &self.dark,
        };
        scheme_map.get(name).or_else(|| self.theme.get(name))
    }

    /// Serializes `{ "theme": {...}, "light": {...}, "dark": {...} }` JSON.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out);
        out
    }

    pub(crate) fn write_json(&self, out: &mut String) {
        out.push_str("{\"theme\":");
        write_json_map(&self.theme, out);
        out.push_str(",\"light\":");
        write_json_map(&self.light, out);
        out.push_str(",\"dark\":");
        write_json_map(&self.dark, out);
        out.push('}');
    }
}

/// Composed NSH theme matching `{ cssVars: { theme, light, dark } }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Theme {
    pub css_vars: DesignTokens,
}

impl Theme {
    pub fn new(css_vars: DesignTokens) -> Self {
        Self { css_vars }
    }

    /// Resolves all tokens for `scheme`.
    pub fn resolve(&self, scheme: ColorScheme) -> TokenMap {
        self.css_vars.resolve(scheme)
    }

    /// Looks up one token for `scheme`.
    pub fn resolve_token(&self, scheme: ColorScheme, name: &str) -> Option<&TokenValue> {
        self.css_vars.resolve_token(scheme, name)
    }

    /// Serializes `{ "cssVars": { "theme": {...}, "light": {...}, "dark": {...} } }` JSON
    /// compatible with NSH's `Theme::from_json`.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"cssVars\":");
        self.css_vars.write_json(&mut out);
        out.push('}');
        out
    }
}

fn extend_pairs(target: &mut TokenMap, pairs: &[(&str, &str)]) {
    for &(key, value) in pairs {
        target.insert(key.to_owned(), TokenValue::String(value.to_owned()));
    }
}

fn apply_layer(target: &mut DesignTokens, layer: &DesignTokens) {
    for name in layer.theme.keys() {
        target.light.remove(name);
        target.dark.remove(name);
    }
    for (name, value) in &layer.theme {
        target.theme.insert(name.clone(), value.clone());
    }
    for (name, value) in &layer.light {
        target.light.insert(name.clone(), value.clone());
    }
    for (name, value) in &layer.dark {
        target.dark.insert(name.clone(), value.clone());
    }
}

/// Merges NSH token maps from left to right without implying any preset.
///
/// Exact precedence contract matching `mergeTokens` in `src/themes.ts`:
/// - For each layer, any key present in `layer.theme` clears earlier `light` and `dark` overrides
///   for that key.
/// - Keys in that same layer's `light` or `dark` maps are then applied and win over `layer.theme`
///   for their respective appearance.
pub fn merge_tokens<I, T>(layers: I) -> DesignTokens
where
    I: IntoIterator<Item = T>,
    T: std::borrow::Borrow<DesignTokens>,
{
    let mut merged = DesignTokens::new();
    for layer in layers {
        apply_layer(&mut merged, layer.borrow());
    }
    merged
}

/// Builds the base [`DesignTokens`] for a built-in [`DesignStyle`] preset.
pub fn preset_tokens(style: DesignStyle) -> DesignTokens {
    let preset = style.data();

    let mut theme = TokenMap::new();
    theme.insert("font-sans".to_owned(), TokenValue::from(FONT_SANS));
    theme.insert("font-mono".to_owned(), TokenValue::from(FONT_MONO));
    theme.insert("tracking-body".to_owned(), TokenValue::from(TRACKING_BODY_PX));
    theme.insert(
        "radius".to_owned(),
        TokenValue::String(format!("{}px", preset.radius)),
    );

    let mut light = TokenMap::new();
    extend_pairs(&mut light, design::BASE_TOKENS);
    extend_pairs(&mut light, design::LIGHT_DEFAULTS);
    extend_pairs(&mut light, preset.light);

    let mut dark = TokenMap::new();
    extend_pairs(&mut dark, design::BASE_TOKENS);
    extend_pairs(&mut dark, design::DARK_DEFAULTS);
    extend_pairs(&mut dark, preset.dark);

    DesignTokens { theme, light, dark }
}

/// Composes a fresh [`Theme`] from a built-in [`DesignStyle`] and optional host override layers.
///
/// Mirrors `designTheme(style, ...layers)` in `src/themes.ts`.
pub fn design_theme<I, T>(style: DesignStyle, layers: I) -> Theme
where
    I: IntoIterator<Item = T>,
    T: std::borrow::Borrow<DesignTokens>,
{
    let mut merged = DesignTokens::new();
    let base = preset_tokens(style);
    apply_layer(&mut merged, &base);
    for layer in layers {
        apply_layer(&mut merged, layer.borrow());
    }
    Theme { css_vars: merged }
}

/// Opt-in floating glass token layer mirrored from `glassTokens` in `src/material.ts`.
///
/// Contains only the platform material tokens (no liquid/lens shader parameters).
pub fn glass_tokens() -> DesignTokens {
    let mut theme = TokenMap::new();
    let mut dark = TokenMap::new();
    extend_pairs(&mut theme, design::GLASS_THEME_TOKENS);
    extend_pairs(&mut dark, design::GLASS_DARK_TOKENS);
    DesignTokens {
        theme,
        light: TokenMap::new(),
        dark,
    }
}

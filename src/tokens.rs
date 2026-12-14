//! Shared semantic token types, `var(--...)` resolution, and color token helpers.

use std::collections::BTreeMap;
use std::fmt;

use crate::generated::design;

/// Token key-value map matching NSH `cssVars` sections (`theme`, `light`, `dark`).
pub type TokenMap = BTreeMap<String, TokenValue>;

/// Token name checked by [`destructive_text`].
pub const DESTRUCTIVE_FOREGROUND_TOKEN: &str = design::DESTRUCTIVE_FOREGROUND_TOKEN;

/// Fallback class returned by [`destructive_text`] when no hex color is present.
pub const DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS: &str = design::DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS;

/// A single CSS-variable token value (`string | number` in NSH `Theme["cssVars"]`).
#[derive(Debug, Clone, PartialEq)]
pub enum TokenValue {
    String(String),
    Number(f64),
}

impl TokenValue {
    /// Returns the underlying string if this value is a [`TokenValue::String`].
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value.as_str()),
            Self::Number(_) => None,
        }
    }

    /// Returns the underlying number if this value is a [`TokenValue::Number`].
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::String(_) => None,
            Self::Number(value) => Some(*value),
        }
    }

    /// Returns `true` when this value is a `#...` hex color string.
    pub fn is_hex_color(&self) -> bool {
        matches!(self, Self::String(value) if value.starts_with('#'))
    }

    pub(crate) fn write_json(&self, out: &mut String) {
        match self {
            Self::String(value) => write_json_string(value, out),
            Self::Number(value) => {
                if !value.is_finite() {
                    out.push_str("null");
                } else if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
                    out.push_str(&format!("{}", *value as i64));
                } else {
                    out.push_str(&format!("{value}"));
                }
            }
        }
    }
}

impl From<&str> for TokenValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for TokenValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<f64> for TokenValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for TokenValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<u32> for TokenValue {
    fn from(value: u32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl fmt::Display for TokenValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => f.write_str(value),
            Self::Number(value) => {
                if value.is_finite()
                    && value.fract() == 0.0
                    && value.abs() < 9_007_199_254_740_992.0
                {
                    write!(f, "{}", *value as i64)
                } else {
                    write!(f, "{value}")
                }
            }
        }
    }
}

/// Utility class property prefix mirrored from `src/tokens.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorProperty {
    Bg,
    Text,
    Border,
}

impl ColorProperty {
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Bg => "bg",
            Self::Text => "text",
            Self::Border => "border",
        }
    }
}

/// Resolves a token key in `tokens`, following `var(--other)` references with cycle protection.
pub fn resolve_var<'a>(tokens: &'a TokenMap, name: &str) -> Option<&'a TokenValue> {
    let mut current = name;
    for _ in 0..16 {
        let value = tokens.get(current)?;
        match value {
            TokenValue::String(text) => {
                if let Some(target) = parse_var_reference(text) {
                    current = target;
                    continue;
                }
                return Some(value);
            }
            TokenValue::Number(_) => return Some(value),
        }
    }
    None
}

fn parse_var_reference(value: &str) -> Option<&str> {
    let inner = value.trim().strip_prefix("var(")?.strip_suffix(')')?.trim();
    let target = inner.strip_prefix("--")?;
    if target.is_empty() || target.contains([',', ' ', '\t', ')']) {
        return None;
    }
    Some(target)
}

/// Reads a hex color token from `tokens` (following `var(--...)` aliases) or returns `fallback`.
///
/// Mirrors `colorToken(name, fallback)` in `src/tokens.ts`.
pub fn color_token(tokens: &TokenMap, name: &str, fallback: &str) -> String {
    match resolve_var(tokens, name) {
        Some(TokenValue::String(value)) if value.starts_with('#') => value.clone(),
        _ => fallback.to_owned(),
    }
}

/// Resolves a hex color token to an arbitrary-color class (`bg-[#...]`, `text-[#...]`,
/// `border-[#...]`) or falls back to `fallback`.
///
/// Mirrors `colorClass(property, name, fallback)` in `src/tokens.ts`.
pub fn color_class(
    tokens: &TokenMap,
    property: ColorProperty,
    name: &str,
    fallback: &str,
) -> String {
    let color = color_token(tokens, name, "");
    if color.is_empty() {
        fallback.to_owned()
    } else {
        format!("{}-[{}]", property.prefix(), color)
    }
}

/// Resolves the destructive foreground text class from `tokens`.
///
/// Mirrors `destructiveText()` in `src/tokens.ts`.
pub fn destructive_text(tokens: &TokenMap) -> String {
    color_class(
        tokens,
        ColorProperty::Text,
        DESTRUCTIVE_FOREGROUND_TOKEN,
        DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS,
    )
}

pub(crate) fn write_json_string(value: &str, out: &mut String) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub(crate) fn write_json_map(map: &TokenMap, out: &mut String) {
    out.push('{');
    for (idx, (key, value)) in map.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        write_json_string(key, out);
        out.push(':');
        value.write_json(out);
    }
    out.push('}');
}

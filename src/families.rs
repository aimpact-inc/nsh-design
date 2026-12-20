//! Shared typography families, CJK fallback stacks, and body tracking constants.

use crate::generated::design;

/// Ordered CJK fallback families included in the bundled sans and mono font stacks.
pub const CJK_FALLBACK: &[&str] = design::CJK_FALLBACK;

/// Primary bundled sans-serif face name (`Inter`).
pub const FACE_SANS: &str = design::FACE_SANS;

/// Primary bundled monospace face name (`JetBrains Mono`).
pub const FACE_MONO: &str = design::FACE_MONO;

/// System fallback sans-serif family used when no font token is configured.
pub const NATIVE_SANS: &str = design::NATIVE_SANS;

/// System fallback monospace family used when no font token is configured.
pub const NATIVE_MONO: &str = design::NATIVE_MONO;

/// Full bundled sans-serif font stack including CJK fallbacks.
pub const FONT_SANS: &str = design::FONT_SANS;

/// Full bundled monospace font stack including CJK fallbacks.
pub const FONT_MONO: &str = design::FONT_MONO;

/// Default body letter spacing in points.
pub const TRACKING_BODY: f64 = design::TRACKING_BODY;

/// Default body letter spacing formatted as a CSS px token (`"-0.12px"`).
pub const TRACKING_BODY_PX: &str = design::TRACKING_BODY_PX;

/// Typography family slot (`font-sans` or `font-mono`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontKind {
    Sans,
    Mono,
}

impl FontKind {
    /// Returns the NSH CSS variable token name for this font kind.
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Sans => "font-sans",
            Self::Mono => "font-mono",
        }
    }

    /// Returns the bundled primary face name (`Inter` or `JetBrains Mono`).
    pub const fn face(self) -> &'static str {
        match self {
            Self::Sans => FACE_SANS,
            Self::Mono => FACE_MONO,
        }
    }

    /// Returns the system fallback family (`system-ui` or `monospace`).
    pub const fn native(self) -> &'static str {
        match self {
            Self::Sans => NATIVE_SANS,
            Self::Mono => NATIVE_MONO,
        }
    }

    /// Returns the full bundled stack with CJK fallbacks.
    pub const fn bundled_stack(self) -> &'static str {
        match self {
            Self::Sans => FONT_SANS,
            Self::Mono => FONT_MONO,
        }
    }
}

/// Extracts the unquoted primary family name from a comma-separated CSS font stack.
pub fn primary_family(stack: &str) -> &str {
    let first = stack.split(',').next().unwrap_or("").trim();
    if first.len() >= 2 {
        let bytes = first.as_bytes();
        let quote = bytes[0];
        if (quote == b'"' || quote == b'\'') && bytes[bytes.len() - 1] == quote {
            return &first[1..first.len() - 1];
        }
    }
    first
}

/// Resolves the active font stack for `kind`, preserving CJK fallbacks and host `font_stacks`.
///
/// Mirrors `family(kind)` in `src/typography.tsx`:
/// - Uses `host_stack` only while its primary family matches the active token's primary family.
/// - Expands a token whose primary family is the bundled face (`Inter` / `JetBrains Mono`) to its
///   full CJK fallback stack, also when the token is a list.
/// - Falls back to `native` (`system-ui` / `monospace`) when the token is absent or empty.
pub fn resolve_font_family(
    active_token: Option<&str>,
    host_stack: Option<&str>,
    kind: FontKind,
) -> String {
    let name = active_token.map(str::trim).filter(|value| !value.is_empty());
    if let (Some(name), Some(stack)) = (name, host_stack)
        && primary_family(stack) == primary_family(name)
    {
        return stack.to_owned();
    }
    if let Some(name) = name {
        if primary_family(name) == kind.face() {
            return kind.bundled_stack().to_owned();
        }
        return name.to_owned();
    }
    kind.native().to_owned()
}

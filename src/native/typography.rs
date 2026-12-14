//! Native font-aware `Text` component preserving CJK fallback stacks, lazy per-runtime WOFF2
//! registration, antialiased prose smoothing, and body letter spacing.

use nsh_core::element::{Style, TextPartStyle};
use nsh_core::prelude::*;
use nsh_core::{FontFamily, FontSmoothing, PropertyValue, StyleDecl, StyleKey};

use crate::families::FontKind;
use crate::runtime::{active_font_family, active_tracking_body, ensure_fonts};

/// Props of [`Text`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// Selects the monospace font stack (`font-mono`) and omits prose body tracking / smoothing.
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Caller inline text styles applied over the resolved font stack so explicit `fontFamily`,
    /// `letterSpacing`, etc. always win.
    #[prop(default)]
    pub style: Prop<TextPartStyle>,
    /// Follow the system font scale (default `true`).
    #[prop(default = true)]
    pub allow_font_scaling: Prop<bool>,
    /// Upper bound on font scaling multiplier (`0` means uncapped).
    pub max_font_size_multiplier: Prop<Option<f32>>,
    /// Shrink text until it fits within its box / line limit.
    #[prop(default)]
    pub adjusts_font_size_to_fit: Prop<bool>,
    /// Minimum scale factor used when `adjusts_font_size_to_fit` is enabled.
    pub minimum_font_scale: Prop<Option<f32>>,
    /// Text content or nested inline text spans.
    pub children: Prop<Children>,
}

/// Computes the inline base [`Style`] for prose (`mono = false`) or code (`mono = true`),
/// triggering lazy per-runtime bundled font registration when the active family matches the
/// bundled `Inter` or `JetBrains Mono` stack.
pub fn resolve_text_base_style(mono: bool) -> Style {
    let kind = if mono { FontKind::Mono } else { FontKind::Sans };
    let family = active_font_family(kind);
    if family == kind.bundled_stack() {
        ensure_fonts();
    }
    let mut decls = Vec::with_capacity(3);
    decls.push(StyleDecl::Set(
        StyleKey::FontFamily,
        PropertyValue::FontFamily(Some(FontFamily::new(family.trim()))),
    ));
    if !mono {
        decls.push(StyleDecl::Set(
            StyleKey::FontSmoothing,
            PropertyValue::FontSmoothing(Some(FontSmoothing::Antialiased)),
        ));
        if let Some(spacing) = active_tracking_body()
            && let Ok(val) = StyleKey::LetterSpacing.number_value(spacing)
        {
            decls.push(StyleDecl::Set(StyleKey::LetterSpacing, val));
        }
    }
    Style::from_decls(decls)
}

/// Font-aware `Text` component: distinguishes monospace (`mono = true`) from prose (`mono = false`),
/// preserves CJK fallback stacks across live theme changes, lazily registers bundled WOFF2 faces
/// once per runtime, and applies `FontSmoothing::Antialiased` + `tracking-body` for prose.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let el = nsh_core::prelude::text("")
        .allow_font_scaling(props.allow_font_scaling)
        .max_font_size_multiplier(move || props.max_font_size_multiplier.get().unwrap_or(0.0))
        .inline_style(move || {
            let base = resolve_text_base_style(props.mono.get());
            let user = Style::from(props.style.get());
            base.then(&user)
        })
        .child(props.children);

    if props.adjusts_font_size_to_fit.get_untracked() {
        el.shrink_to_fit(move || props.minimum_font_scale.get().unwrap_or(0.0))
    } else {
        el
    }
}

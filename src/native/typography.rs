//! Native font-aware `Text` component preserving CJK fallback stacks, lazy per-runtime WOFF2
//! registration, antialiased prose smoothing, and body letter spacing.

use nsh_core::element::{Style, StyleRefinement, TextPartStyle};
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

/// Computes the typed [`StyleRefinement`] base style for prose (`mono = false`) or code
/// (`mono = true`), used when a Rust caller supplies a typed `.style(|s| ...)` closure so caller
/// typed declarations override the resolved font stack in exact order.
pub(crate) fn resolve_text_base_refinement(mono: bool) -> StyleRefinement {
    let kind = if mono { FontKind::Mono } else { FontKind::Sans };
    let family = active_font_family(kind);
    if family == kind.bundled_stack() {
        ensure_fonts();
    }
    let mut style = StyleRefinement::default().font_family(SharedString::from(family));
    if !mono {
        style = style.font_smoothing(FontSmoothing::Antialiased);
        if let Some(spacing) = active_tracking_body() {
            style = style.letter_spacing(px(spacing));
        }
    }
    style
}

/// Combines the active font-aware base style with a caller's `user` style so both Rust typed
/// `.style(|s| ...)` overrides and TSX inline `style={{...}}` overrides win while preserving CJK
/// fallback stacks over Tailwind `font-mono`.
pub(crate) fn merge_text_base_with_user(mono: bool, user: Style) -> Style {
    if user.is_typed() {
        Style::from(resolve_text_base_refinement(mono)).then(&user)
    } else {
        resolve_text_base_style(mono).then(&user)
    }
}

fn effective_min_font_scale(adjusts: bool, min_scale: Option<f32>) -> f32 {
    if !adjusts {
        return 1.0;
    }
    match min_scale {
        Some(scale) if scale.is_finite() => scale.clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// Font-aware `Text` component: distinguishes monospace (`mono = true`) from prose (`mono = false`),
/// preserves CJK fallback stacks across live theme changes, lazily registers bundled WOFF2 faces
/// once per runtime, and applies `FontSmoothing::Antialiased` + `tracking-body` for prose.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    nsh_core::prelude::text("")
        .allow_font_scaling(props.allow_font_scaling)
        .max_font_size_multiplier(move || props.max_font_size_multiplier.get().unwrap_or(0.0))
        // `nsh_core::element::Text::shrink_to_fit` enables `AdjustsFontSizeToFit(true)` once and
        // binds `MinimumFontScale` reactively. Returning `1.0` while `adjusts_font_size_to_fit` is
        // `false` keeps text at full scale and toggles shrinking reactively without remounting or
        // wrapping the `Tag::Text` root in a `Tag::View` region.
        .shrink_to_fit(move || {
            effective_min_font_scale(
                props.adjusts_font_size_to_fit.get(),
                props.minimum_font_scale.get(),
            )
        })
        .state_inline_style(move || {
            merge_text_base_with_user(props.mono.get(), Style::from(props.style.get()))
        })
        .child(props.children)
}

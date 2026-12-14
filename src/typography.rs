//! Bundled WOFF2 font registration and font-aware [`Text`] component.

use nsh_core::{
    FontSmoothing,
    element::{Style, StyleRefinement, TextPartStyle, register_font, tokens},
    prelude::*,
};

use crate::assets::{INTER_WOFF2, JETBRAINS_MONO_WOFF2};
use crate::defaults::{FontKind, current_font_family};
use crate::generated::themes::{FONT_MONO_STACK, FONT_SANS_STACK};

/// Per-engine font registration state stored on `nsh_core::element::global::<FontLoadState>()`.
#[derive(Clone, Default)]
struct FontLoadState {
    started: bool,
}

/// Registers the bundled Inter and JetBrains Mono variable WOFF2 faces once per engine.
///
/// Safe to call repeatedly; subsequent calls in the same engine are no-ops.
pub fn ensure_fonts() {
    let Some(state) = try_global::<FontLoadState>() else {
        return;
    };
    let already_started = state.with_untracked(|s| s.started);
    if already_started {
        return;
    }
    state.update(|s| s.started = true);
    drop(register_font(INTER_WOFF2.to_vec()));
    drop(register_font(JETBRAINS_MONO_WOFF2.to_vec()));
}

/// Registers both bundled variable WOFF2 faces and awaits their resolved family names.
pub async fn load_fonts() -> Result<(String, String), String> {
    if let Some(state) = try_global::<FontLoadState>() {
        state.update(|s| s.started = true);
    }
    let sans = register_font(INTER_WOFF2.to_vec()).await?;
    let mono = register_font(JETBRAINS_MONO_WOFF2.to_vec()).await?;
    Ok((sans, mono))
}

/// Props for the native font-aware [`Text`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// Use the active monospace stack (`font-mono`) instead of prose sans (`font-sans`).
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Text inline style overriding default font family, spacing, or color.
    #[prop(default)]
    pub style: Prop<TextPartStyle>,
    /// Follow system dynamic font scaling (default true).
    pub allow_font_scaling: Prop<Option<bool>>,
    /// Upper bound of the system font scale multiplier (`0` means unbounded).
    pub max_font_size_multiplier: Prop<Option<f32>>,
    /// Text spans or string children.
    pub children: Prop<Children>,
}

/// Font-aware text following the active theme's `font-sans` / `font-mono` tokens,
/// per-engine `ControlDefaults::font_stacks`, and `tracking-body` prose letter spacing.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let mono = props.mono;
    let inline = props.style;
    let allow_scaling = props.allow_font_scaling;
    let max_mult = props.max_font_size_multiplier;
    let children = props.children;

    nsh_core::element::text("")
        .style_with(move |s: StyleRefinement| {
            let is_mono = mono.get();
            let kind = if is_mono {
                FontKind::Mono
            } else {
                FontKind::Sans
            };
            let family = current_font_family(kind);
            if family == FONT_SANS_STACK || family == FONT_MONO_STACK {
                ensure_fonts();
            }
            let s = s.font_family(SharedString::from(family));
            if is_mono {
                s
            } else {
                let s = s.font_smoothing(FontSmoothing::Antialiased);
                match tokens().number("tracking-body") {
                    Some(spacing) => s.letter_spacing(px(spacing)),
                    None => s,
                }
            }
        })
        .inline_style(move || Style::from(inline.get()))
        .allow_font_scaling(move || allow_scaling.get().unwrap_or(true))
        .max_font_size_multiplier(move || max_mult.get().unwrap_or(0.0))
        .child(children)
}

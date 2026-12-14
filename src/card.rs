//! Native `Card` surface component, typed Rust style recipes (`card_style`,
//! `apply_card_style`), Rust `CardSizeContext`, and composable pure-Rust section
//! builders (`card_header`, `card_title`, `card_description`, `card_action`,
//! `card_content`, `card_footer`).

use nsh_base::{Theme, theme};
use nsh_core::{
    LineHeight,
    element::{AdaptiveColor, FontWeight, StyleRefinement, Styled, View, provide_context, use_context},
    prelude::*,
};

use crate::defaults::{ControlDefaults, control_defaults};
use crate::specs::{CARD_BORDER_WIDTH_PT, card_size, card_variant};
use crate::style_helpers::{card_radius_px, warning_color};

/// Card visual variant (`default`, `muted`, `warning`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardVariant {
    /// Hairline border, card fill, light shadow.
    #[default]
    Default,
    /// Flat muted well without visible border or shadow.
    Muted,
    /// Card surface outlined in translucent `warning`.
    Warning,
}

impl CardVariant {
    /// Lowercase variant key matching `design/controls.json`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Warning => "warning",
        }
    }
}

/// Card density scale (`default`, `sm`, `xs`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardSize {
    /// 24 pt padding and gap; 16 pt title.
    #[default]
    Default,
    /// 16 pt padding and gap; 14 pt title.
    Sm,
    /// 12 pt padding, 8 pt gap; 14 pt title.
    Xs,
}

impl CardSize {
    /// Lowercase size key matching `design/controls.json`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}

/// Applies the shared [`Card`] surface recipe (`variant`, `size`, `defaults`,
/// and `theme`) onto any [`Styled`] element or [`StyleRefinement`].
///
/// Designed for both [`Card`] itself and host-owned Rust surfaces (`gen-ui`,
/// `fin-ui`) that want identical card geometry and token styling without an
/// extra wrapper element.
pub fn apply_card_style<S: Styled>(
    el: S,
    theme: &Theme,
    defaults: &ControlDefaults,
    variant: CardVariant,
    size: CardSize,
) -> S {
    let size_spec = card_size(size.as_str()).expect("card size present in generated specs");
    let variant_spec =
        card_variant(variant.as_str()).expect("card variant present in generated specs");

    let (bg, border) = match variant {
        CardVariant::Default => (theme.card, theme.border),
        CardVariant::Muted => (theme.muted, AdaptiveColor::TRANSPARENT),
        CardVariant::Warning => (
            theme.card,
            warning_color(theme).opacity(variant_spec.border_opacity),
        ),
    };

    let s = el
        .rounded(card_radius_px(defaults))
        .border(px(CARD_BORDER_WIDTH_PT))
        .border_color(border)
        .bg(bg)
        .p(px(size_spec.padding_pt))
        .gap(px(size_spec.gap_pt));

    match variant_spec.shadow {
        "sm" => s.shadow_sm(),
        "xs" => s.shadow_xs(),
        "md" => s.shadow_md(),
        "lg" => s.shadow_lg(),
        _ => s,
    }
}

/// Builds a standalone [`StyleRefinement`] for a [`Card`] surface so pure-Rust
/// consumers can compose or extend card styling directly.
pub fn card_style(
    theme: &Theme,
    defaults: &ControlDefaults,
    variant: CardVariant,
    size: CardSize,
) -> StyleRefinement {
    apply_card_style(StyleRefinement::default(), theme, defaults, variant, size)
}

/// Reads the enclosing Rust [`Card`]'s reactive [`CardSize`] context, defaulting
/// to [`CardSize::Default`] when called outside a [`Card`].
pub fn card_size_context() -> CardSize {
    use_context::<Prop<CardSize>>()
        .map(|s| s.get())
        .unwrap_or_default()
}

/// Props for the native [`Card`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Visual variant (`default`, `muted`, `warning`).
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Density scale (`default`, `sm`, `xs`).
    #[prop(default)]
    pub size: Prop<CardSize>,
    /// Card sections and body content.
    pub children: Prop<Children>,
}

/// Native card container surface reacting to theme tokens and `ControlDefaults::card_radius`.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let variant = props.variant;
    let size = props.size;
    provide_context(size);

    view()
        .style_with(move |s| {
            apply_card_style(s, &theme(), &control_defaults(), variant.get(), size.get())
        })
        .child(props.children)
}

/// Composable Rust builder for a card header row (body on the left, optional action on the right).
pub fn card_header() -> View {
    view().flex_row().items_start().justify_between().gap(px(12.0))
}

/// Composable Rust builder for the title/description column inside [`card_header`].
pub fn card_header_body() -> View {
    view().min_w(px(0.0)).flex_1().gap(px(6.0))
}

/// Props for the pure-Rust [`CardHeading`] component backing [`card_title`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardHeadingProps {
    /// Heading text.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Accessibility heading level (defaults to `2`).
    #[prop(default = 2)]
    pub level: Prop<u32>,
}

/// Pure-Rust card heading inheriting its font size (`16 pt` in `default`,
/// `14 pt` in `sm`/`xs`) from the enclosing [`Card`]'s [`card_size_context`].
#[component]
pub fn CardHeading(props: CardHeadingProps) -> impl IntoElement {
    let inherited = use_context::<Prop<CardSize>>();
    let title = props.title;
    let level = props.level;

    text(move || title.get())
        .role(AccessibilityRole::Header)
        .accessibility_level(level)
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(LineHeight::Multiple(1.375))
        .style_with(move |s| {
            let size = inherited.as_ref().map(|p| p.get()).unwrap_or_default();
            let size_spec = card_size(size.as_str()).expect("card size present in generated specs");
            s.text_size(px(size_spec.title_font_size_pt))
                .text_color(theme().card_foreground)
        })
}

/// Composable Rust builder for a card title inheriting its size (`16 pt` default,
/// `14 pt` in `sm`/`xs`) from the enclosing [`Card`]'s [`card_size_context`].
pub fn card_title(title: impl Into<SharedString>) -> CardHeadingElement {
    card_heading().title(title.into())
}

/// Composable Rust builder for muted card description text.
pub fn card_description(description: impl IntoReactive<SharedString>) -> nsh_core::element::Text {
    text(description)
        .text_sm()
        .text_color(move || theme().muted_foreground)
}

/// Composable Rust builder for the trailing action slot inside [`card_header`].
pub fn card_action() -> View {
    view().flex_shrink_0()
}

/// Composable Rust builder for card body content (`gap-3`).
pub fn card_content() -> View {
    view().gap(px(12.0))
}

/// Composable Rust builder for a right-aligned card footer action row (`gap-2`).
pub fn card_footer() -> View {
    view().flex_row().items_center().justify_end().gap(px(8.0))
}

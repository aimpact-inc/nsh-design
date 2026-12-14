//! Native `Badge` and `StatusIcon` components plus typed Rust style recipes
//! (`badge_style`, `apply_badge_style`, `badge_text_color`, `status_icon_color`).

use nsh_base::{Theme, theme};
use nsh_core::{
    LineHeight,
    element::{AdaptiveColor, FontWeight, StyleRefinement, Styled},
    prelude::*,
};

use crate::defaults::{ControlDefaults, control_defaults};
use crate::icon::icon;
use crate::specs::{BADGE_BASE_SPEC, STATUS_ICON_SIZE_PT, badge_variant, status_icon_tone};
use crate::style_helpers::{
    StatusTextRole, destructive_foreground, info_color, opacity_by_scheme, status_text_color,
    success_color, warning_color,
};

/// Badge visual variant matching `BadgeVariant` in TSX.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BadgeVariant {
    /// Primary filled pill.
    #[default]
    Default,
    /// Secondary filled pill.
    Secondary,
    /// Filled destructive pill (`dark:bg-destructive/60`).
    Destructive,
    /// Bordered transparent pill.
    Outline,
    /// Borderless, padding-free muted status pill.
    Ghost,
    /// Translucent success tint pill.
    Success,
    /// Translucent warning tint pill.
    Warning,
    /// Translucent danger tint pill.
    Danger,
    /// Translucent info tint pill.
    Info,
}

impl BadgeVariant {
    /// Lowercase variant key matching `design/controls.json`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Status tone for [`StatusIcon`], matching `StatusTone` in TSX.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatusTone {
    /// Positive settled state.
    #[default]
    Success,
    /// Caution state.
    Warning,
    /// Error / failure state.
    Destructive,
    /// Informational state.
    Info,
    /// Brand accent attention state.
    Accent,
    /// Idle / muted state.
    Muted,
    /// Unknown / unread state.
    Unknown,
}

impl StatusTone {
    /// Lowercase tone key matching `design/controls.json`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
            Self::Info => "info",
            Self::Accent => "accent",
            Self::Muted => "muted",
            Self::Unknown => "unknown",
        }
    }
}

/// Resolves the foreground ink color for a [`Badge`] variant.
pub fn badge_text_color(
    theme: &Theme,
    defaults: &ControlDefaults,
    variant: BadgeVariant,
) -> AdaptiveColor {
    match variant {
        BadgeVariant::Default => theme.primary_foreground,
        BadgeVariant::Secondary => theme.secondary_foreground,
        BadgeVariant::Destructive => destructive_foreground(theme),
        BadgeVariant::Outline => theme.foreground,
        BadgeVariant::Ghost => theme.muted_foreground,
        BadgeVariant::Success => status_text_color(theme, defaults, StatusTextRole::Success),
        BadgeVariant::Warning => status_text_color(theme, defaults, StatusTextRole::Warning),
        BadgeVariant::Danger => status_text_color(theme, defaults, StatusTextRole::Danger),
        BadgeVariant::Info => status_text_color(theme, defaults, StatusTextRole::Info),
    }
}

/// Applies the shared [`Badge`] pill recipe onto any [`Styled`] element or [`StyleRefinement`].
pub fn apply_badge_style<S: Styled>(
    el: S,
    theme: &Theme,
    defaults: &ControlDefaults,
    variant: BadgeVariant,
) -> S {
    let spec = badge_variant(variant.as_str()).expect("badge variant present in generated specs");
    let padding_x = spec.padding_x_override_pt.unwrap_or(BADGE_BASE_SPEC.padding_x_pt);

    let (bg, border) = match variant {
        BadgeVariant::Default => (theme.primary, AdaptiveColor::TRANSPARENT),
        BadgeVariant::Secondary => (theme.secondary, AdaptiveColor::TRANSPARENT),
        BadgeVariant::Destructive => (
            opacity_by_scheme(theme.destructive, spec.bg_opacity, spec.dark_bg_opacity),
            AdaptiveColor::TRANSPARENT,
        ),
        BadgeVariant::Outline => (AdaptiveColor::TRANSPARENT, theme.border),
        BadgeVariant::Ghost => (AdaptiveColor::TRANSPARENT, AdaptiveColor::TRANSPARENT),
        BadgeVariant::Success => (
            success_color(theme).opacity(spec.bg_opacity),
            AdaptiveColor::TRANSPARENT,
        ),
        BadgeVariant::Warning => (
            warning_color(theme).opacity(spec.bg_opacity),
            AdaptiveColor::TRANSPARENT,
        ),
        BadgeVariant::Danger => (
            theme.destructive.opacity(spec.bg_opacity),
            AdaptiveColor::TRANSPARENT,
        ),
        BadgeVariant::Info => (
            info_color(theme).opacity(spec.bg_opacity),
            AdaptiveColor::TRANSPARENT,
        ),
    };

    let ink = badge_text_color(theme, defaults, variant);

    el.h(px(BADGE_BASE_SPEC.height_pt))
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(BADGE_BASE_SPEC.gap_pt))
        .self_start()
        .rounded_full()
        .border(px(BADGE_BASE_SPEC.border_width_pt))
        .border_color(border)
        .bg(bg)
        .px(px(padding_x))
        .text_color(ink)
}

/// Builds a standalone [`StyleRefinement`] for a [`Badge`] pill.
pub fn badge_style(
    theme: &Theme,
    defaults: &ControlDefaults,
    variant: BadgeVariant,
) -> StyleRefinement {
    apply_badge_style(StyleRefinement::default(), theme, defaults, variant)
}

/// Props for the native [`Badge`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Visual variant.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Screen reader label overriding badge text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Adds an opaque `card` pill underlay when rendered over imagery.
    #[prop(default)]
    pub over_picture: Prop<bool>,
    /// Inner pill `testID` when `over_picture` is true (root receives `<testID>-underlay`).
    #[prop(rename = "pillTestID")]
    pub pill_test_id: Prop<Option<SharedString>>,
    /// Badge text and optional leading icon.
    pub children: Prop<Children>,
}

/// Small status or label pill read as one accessible element.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let variant = props.variant;
    let a11y_label = props.accessibility_label;
    let over_picture = props.over_picture.get_untracked();
    let pill_test_id = props.pill_test_id.get_untracked();

    let mut pill = view()
        .accessible(true)
        .optional_label(a11y_label)
        .style_with(move |s| apply_badge_style(s, &theme(), &control_defaults(), variant.get()))
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                text("")
                    .text_size(px(BADGE_BASE_SPEC.font_size_pt))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(LineHeight::Multiple(1.375))
                    .text_color(move || badge_text_color(&theme(), &control_defaults(), variant.get()))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });

    if over_picture {
        if let Some(id) = pill_test_id {
            pill = pill.test_id(&id);
        }
        view()
            .self_start()
            .rounded_full()
            .bg(move || theme().card)
            .child(pill)
            .into_element()
    } else {
        pill.into_element()
    }
}

/// Returns the bundled Lucide icon name for a [`StatusTone`].
pub fn status_icon_name(tone: StatusTone) -> &'static str {
    status_icon_tone(tone.as_str())
        .expect("status tone present in generated specs")
        .icon
}

/// Resolves the foreground color for a [`StatusTone`] respecting `ControlDefaults::status_colors`.
pub fn status_icon_color(
    theme: &Theme,
    defaults: &ControlDefaults,
    tone: StatusTone,
) -> AdaptiveColor {
    match tone {
        StatusTone::Success => status_text_color(theme, defaults, StatusTextRole::Success),
        StatusTone::Warning => status_text_color(theme, defaults, StatusTextRole::Warning),
        StatusTone::Destructive => status_text_color(theme, defaults, StatusTextRole::Danger),
        StatusTone::Info => status_text_color(theme, defaults, StatusTextRole::Info),
        StatusTone::Accent => status_text_color(theme, defaults, StatusTextRole::Accent),
        StatusTone::Muted | StatusTone::Unknown => theme.muted_foreground,
    }
}

/// Props for the native [`StatusIcon`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusIconProps {
    /// Semantic status tone (`success`, `warning`, `destructive`, `info`, `accent`, `muted`, `unknown`).
    #[prop(default)]
    pub tone: Prop<StatusTone>,
    /// Accessible label when the status icon is read independently.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Status mark pairing a 14 pt Lucide icon with its high-contrast status text color step.
#[component]
pub fn StatusIcon(props: StatusIconProps) -> impl IntoElement {
    let tone = props.tone;
    let a11y_label = props.accessibility_label;

    view()
        .flex_shrink_0()
        .child(
            icon()
                .name(move || SharedString::from(status_icon_name(tone.get())))
                .size(Some(STATUS_ICON_SIZE_PT))
                .accessibility_label(a11y_label)
                .text_color(move || status_icon_color(&theme(), &control_defaults(), tone.get())),
        )
}

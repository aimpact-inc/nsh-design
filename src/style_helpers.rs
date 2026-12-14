//! Shared typed style helpers driven from `crate::specs`, `crate::theme`,
//! `crate::defaults`, and `nsh_base::theme()`.

use nsh_base::Theme;
use nsh_core::{
    EdgeInsets, Edges, Hsla, Points, Rgba,
    element::{
        AdaptiveColor, StyleRefinement, Styled, Tokens, idiom, is_desktop, os_version,
        platform_name, px, reduce_motion,
    },
    platform::Idiom,
};

use crate::defaults::{CardRadius, ControlDefaults, StatusColors};
use crate::specs::{FOCUS_RING_SPEC, MOTION_SPEC, TOUCH_SPEC};
use crate::theme::{GlassMaterial, GlassTarget, glass_material};

/// Semantic status text color roles matching `statusText()` in TSX.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTextRole {
    /// Positive / completed state.
    Success,
    /// Caution / pending approval state.
    Warning,
    /// Error / destructive state.
    Danger,
    /// Slightly softened error / destructive description text (90% opacity).
    DangerMuted,
    /// Informational state.
    Info,
    /// Primary accent callout.
    Accent,
}

/// Corner radius steps matching NSH 0.9.0 Tailwind `rounded-*` defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadiusStep {
    /// `rounded-sm` (4 pt).
    Sm,
    /// `rounded-md` (6 pt).
    Md,
    /// `rounded-lg` (8 pt).
    Lg,
    /// `rounded-xl` (12 pt).
    Xl,
    /// `rounded-full` (9999 pt).
    Full,
}

/// Premultiplied sRGB blend matching CSS `color-mix(in srgb, a <weight_a*100>%, b)`.
pub fn mix_srgb(a: Hsla, weight_a: f32, b: Hsla) -> Hsla {
    let w_a = weight_a.clamp(0.0, 1.0);
    let w_b = 1.0 - w_a;
    let ca = Rgba::from(a);
    let cb = Rgba::from(b);
    let alpha = ca.a * w_a + cb.a * w_b;
    if alpha <= 0.0 {
        return Hsla::from(Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        });
    }
    let pa = (ca.a * w_a) / alpha;
    let pb = (cb.a * w_b) / alpha;
    Hsla::from(Rgba {
        r: (ca.r * pa + cb.r * pb).clamp(0.0, 1.0),
        g: (ca.g * pa + cb.g * pb).clamp(0.0, 1.0),
        b: (ca.b * pa + cb.b * pb).clamp(0.0, 1.0),
        a: alpha.clamp(0.0, 1.0),
    })
}

/// Applies [`mix_srgb`] independently to light and dark appearances of two [`AdaptiveColor`]s.
pub fn mix_adaptive_srgb(
    a: AdaptiveColor,
    weight_a: f32,
    b: AdaptiveColor,
) -> AdaptiveColor {
    AdaptiveColor::new(
        mix_srgb(a.light, weight_a, b.light),
        mix_srgb(a.dark, weight_a, b.dark),
    )
}

/// Scales light and dark alpha channels independently (e.g. `bg-destructive dark:bg-destructive/60`).
pub fn opacity_by_scheme(
    color: AdaptiveColor,
    light_opacity: f32,
    dark_opacity: f32,
) -> AdaptiveColor {
    AdaptiveColor::new(
        color.light.alpha(color.light.a * light_opacity.clamp(0.0, 1.0)),
        color.dark.alpha(color.dark.a * dark_opacity.clamp(0.0, 1.0)),
    )
}

/// Looks up a named color token on `tokens` with fallback.
pub fn token_color(tokens: &Tokens, name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    tokens.color(name).unwrap_or(fallback)
}

/// Looks up an extension color token on `theme` with fallback.
pub fn theme_token_color(theme: &Theme, name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    theme.color(name).unwrap_or(fallback)
}

/// Destructive foreground ink (`destructive-foreground` token, defaulting to `#ffffff`).
pub fn destructive_foreground(theme: &Theme) -> AdaptiveColor {
    theme
        .color("destructive-foreground")
        .unwrap_or_else(|| AdaptiveColor::rgb(0xffffff, 0xffffff))
}

/// Success semantic color (`success` token, falling back to `primary`).
pub fn success_color(theme: &Theme) -> AdaptiveColor {
    theme.color("success").unwrap_or(theme.primary)
}

/// Warning semantic color (`warning` token, falling back to `destructive`).
pub fn warning_color(theme: &Theme) -> AdaptiveColor {
    theme.color("warning").unwrap_or(theme.destructive)
}

/// Info semantic color (`info` token, falling back to `primary`).
pub fn info_color(theme: &Theme) -> AdaptiveColor {
    theme.color("info").unwrap_or(theme.primary)
}

/// Link semantic color (`link` token, falling back to 70/30 sRGB mix of `primary` and `foreground`).
pub fn link_color(theme: &Theme) -> AdaptiveColor {
    theme
        .color("link")
        .unwrap_or_else(|| mix_adaptive_srgb(theme.primary, 0.70, theme.foreground))
}

/// Floating glass tint fill (`glass-tint` token, falling back to `card` at 80% opacity).
pub fn glass_tint_color(theme: &Theme) -> AdaptiveColor {
    theme
        .color("glass-tint")
        .unwrap_or_else(|| theme.card.opacity(0.80))
}

/// Floating glass edge border (`glass-edge` token, falling back to `border`).
pub fn glass_edge_color(theme: &Theme) -> AdaptiveColor {
    theme.color("glass-edge").unwrap_or(theme.border)
}

/// Floating glass foreground ink (`glass-foreground` token, falling back to `card-foreground`).
pub fn glass_foreground_color(theme: &Theme) -> AdaptiveColor {
    theme
        .color("glass-foreground")
        .unwrap_or(theme.card_foreground)
}

/// Optional Apple native glass tint override (`glass-native-tint`).
pub fn glass_native_tint(theme: &Theme) -> Option<AdaptiveColor> {
    theme.color("glass-native-tint")
}

/// Resolves semantic status text color respecting `defaults.status_colors`
/// (`Shared` vs `SeparateText`).
pub fn status_text_color(
    theme: &Theme,
    defaults: &ControlDefaults,
    role: StatusTextRole,
) -> AdaptiveColor {
    match defaults.status_colors {
        StatusColors::SeparateText => match role {
            StatusTextRole::Success => theme
                .color("success-text")
                .unwrap_or_else(|| success_color(theme)),
            StatusTextRole::Warning => theme
                .color("warning-text")
                .unwrap_or_else(|| warning_color(theme)),
            StatusTextRole::Danger => theme
                .color("danger-text")
                .unwrap_or(theme.destructive),
            StatusTextRole::DangerMuted => theme
                .color("danger-text")
                .unwrap_or(theme.destructive)
                .opacity(0.90),
            StatusTextRole::Info => theme
                .color("info-text")
                .unwrap_or_else(|| info_color(theme)),
            StatusTextRole::Accent => theme.color("brand-text").unwrap_or(theme.primary),
        },
        StatusColors::Shared => match role {
            StatusTextRole::Success => success_color(theme),
            StatusTextRole::Warning => warning_color(theme),
            StatusTextRole::Danger => theme.destructive,
            StatusTextRole::DangerMuted => theme.destructive.opacity(0.90),
            StatusTextRole::Info => mix_adaptive_srgb(info_color(theme), 0.70, theme.foreground),
            StatusTextRole::Accent => mix_adaptive_srgb(theme.primary, 0.70, theme.foreground),
        },
    }
}

/// Resolves a standard radius step in points matching NSH 0.9.0 Tailwind defaults.
pub const fn radius_px(step: RadiusStep) -> Points {
    match step {
        RadiusStep::Sm => px(4.0),
        RadiusStep::Md => px(6.0),
        RadiusStep::Lg => px(8.0),
        RadiusStep::Xl => px(12.0),
        RadiusStep::Full => px(9999.0),
    }
}

/// Resolves the card corner radius from `defaults.card_radius` (`Lg` -> 8 pt, `Xl` -> 12 pt).
pub const fn card_radius_px(defaults: &ControlDefaults) -> Points {
    match defaults.card_radius {
        CardRadius::Lg => radius_px(RadiusStep::Lg),
        CardRadius::Xl => radius_px(RadiusStep::Xl),
    }
}

/// Computes a theme-derived corner radius (`--radius + offset_pt`, clamped at `0.0`).
pub fn token_radius_px(theme: &Theme, offset_pt: f32) -> Points {
    px((theme.radius.0 + offset_pt).max(0.0))
}

/// Applies the shared focus-visible ring (`border-ring ring-[3px] ring-ring/50`).
pub fn focus_ring_style(s: StyleRefinement, theme: &Theme) -> StyleRefinement {
    s.border_color(theme.ring)
        .ring(px(FOCUS_RING_SPEC.width_pt))
        .ring_color(theme.ring.opacity(FOCUS_RING_SPEC.opacity))
}

/// Applies the destructive focus-visible ring (`border-ring ring-[3px] ring-destructive/20 dark:ring-destructive/40`).
pub fn destructive_focus_ring_style(s: StyleRefinement, theme: &Theme) -> StyleRefinement {
    s.border_color(theme.ring)
        .ring(px(FOCUS_RING_SPEC.width_pt))
        .ring_color(opacity_by_scheme(theme.destructive, 0.20, 0.40))
}

/// Applies a named elevation shadow preset (`"xs"`, `"sm"`, `"md"`, `"lg"`, or `"none"`).
pub fn apply_shadow(s: StyleRefinement, shadow: &str) -> StyleRefinement {
    match shadow {
        "2xs" => s.shadow_2xs(),
        "xs" => s.shadow_xs(),
        "sm" => s.shadow_sm(),
        "md" => s.shadow_md(),
        "lg" => s.shadow_lg(),
        "xl" => s.shadow_xl(),
        _ => s,
    }
}

/// Applies color transition timing matching `motion.color` unless reduced motion is active.
pub fn apply_color_motion<S: Styled>(s: S) -> S {
    if reduce_motion() {
        s.transition_none()
    } else {
        s.transition_colors()
            .duration(MOTION_SPEC.color_ms as f32)
            .ease_out()
    }
}

/// Applies press transform transition timing matching `motion.press` unless reduced motion is active.
pub fn apply_press_motion<S: Styled>(s: S) -> S {
    if reduce_motion() {
        s.transition_none()
    } else {
        s.transition_transform()
            .duration(MOTION_SPEC.press_ms as f32)
            .ease_out()
    }
}

/// Selects the floating surface material for the current NSH runtime and `theme`.
pub fn current_glass_material(theme: &Theme) -> GlassMaterial {
    let current_idiom = idiom();
    let idiom_str = match current_idiom {
        Idiom::Phone => "phone",
        Idiom::Pad => "pad",
        Idiom::Desktop => "desktop",
        _ => return GlassMaterial::Solid,
    };
    let (major, minor) = os_version();
    let version = if minor == 0 {
        major.to_string()
    } else {
        format!("{major}.{minor}")
    };
    glass_material(
        GlassTarget {
            name: platform_name(),
            version: &version,
            idiom: idiom_str,
        },
        theme.number("glass-blur"),
    )
}

/// Default hit slop for buttons (`4 pt` on touch phones/tablets, `0 pt` on desktops).
pub fn default_button_hit_slop() -> EdgeInsets {
    if is_desktop() {
        Edges::default()
    } else {
        Edges::all(px(TOUCH_SPEC.button_hit_slop_pt))
    }
}

//! Native `Button` component built on `nsh_base::Button`, plus typed Rust
//! style recipes (`button_style`, `apply_button_style`) for pure-Rust hosts.

use nsh_base::theme;
use nsh_core::{
    AccessibilityRole, EdgeInsets, Edges, GlassEffect, PointerEvents,
    element::{AdaptiveColor, Interactive, Style, StyleRefinement},
    prelude::*,
};

use crate::defaults::{DarkSelection, control_defaults};
use crate::specs::{BUTTON_DISABLED_OPACITY, MOTION_SPEC, button_size};
use crate::spinner::spinner;
use crate::style_helpers::{
    RadiusStep, apply_color_motion, current_glass_material, default_button_hit_slop,
    destructive_focus_ring_style, destructive_foreground, focus_ring_style, glass_edge_color,
    glass_foreground_color, glass_native_tint, glass_tint_color, link_color, mix_adaptive_srgb,
    opacity_by_scheme, radius_px,
};
use crate::theme::GlassMaterial;

/// Button visual variant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// Primary filled action.
    #[default]
    Default,
    /// Destructive filled action.
    Destructive,
    /// Hairline bordered action.
    Outline,
    /// Secondary filled action.
    Secondary,
    /// Borderless hover-tinted action.
    Ghost,
    /// Underlined text link action.
    Link,
    /// Transparent hit area over imagery with two-tone hover ring.
    Overlay,
    /// Pill floating surface with native glass, backdrop blur, or solid fallback.
    Floating,
}

/// Button size scale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    /// 36 pt height.
    #[default]
    Default,
    /// 24 pt compact height.
    Xs,
    /// 32 pt small height.
    Sm,
    /// 40 pt large height.
    Lg,
    /// 36 pt square icon button.
    Icon,
    /// 24 pt square icon button.
    #[prop(rename = "icon-xs")]
    IconXs,
    /// 32 pt square icon button.
    #[prop(rename = "icon-sm")]
    IconSm,
    /// 40 pt square icon button.
    #[prop(rename = "icon-lg")]
    IconLg,
}

impl ButtonSize {
    /// Kebab-case key matching `BUTTON_SIZES` in `crate::specs`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
            Self::IconLg => "icon-lg",
        }
    }
}

/// Typed Rust style recipe for a button, derived from `crate::specs`,
/// `nsh_base::theme()`, and per-engine `ControlDefaults`.
#[derive(Debug, Clone)]
pub struct ButtonStyle {
    /// Base resting container and inherited text style.
    pub base: StyleRefinement,
    /// Pointer hover state refinement.
    pub hover: StyleRefinement,
    /// Active press state refinement.
    pub active: StyleRefinement,
    /// Keyboard focus-visible ring refinement.
    pub focus_visible: StyleRefinement,
    /// Selected state refinement.
    pub selected: StyleRefinement,
    /// Disabled state refinement.
    pub disabled: StyleRefinement,
    /// Resolved label and icon foreground color.
    pub foreground: AdaptiveColor,
    /// Resolved label font size in points.
    pub font_size_pt: f32,
    /// Whether the label text is underlined (`ButtonVariant::Link`).
    pub underline: bool,
}

/// Resolves the button label and icon foreground color for the given state.
pub fn button_foreground(
    variant: ButtonVariant,
    selected: bool,
    lens_active: bool,
    t: &nsh_base::Theme,
) -> AdaptiveColor {
    if selected
        && matches!(
            variant,
            ButtonVariant::Default | ButtonVariant::Destructive | ButtonVariant::Floating
        )
    {
        return t.accent_foreground;
    }
    match variant {
        ButtonVariant::Default => t.primary_foreground,
        ButtonVariant::Destructive => destructive_foreground(t),
        ButtonVariant::Outline | ButtonVariant::Ghost | ButtonVariant::Overlay => t.foreground,
        ButtonVariant::Secondary => t.secondary_foreground,
        ButtonVariant::Link => link_color(t),
        ButtonVariant::Floating => {
            if lens_active {
                glass_foreground_color(t)
            } else {
                match current_glass_material(t) {
                    GlassMaterial::Solid => t.card_foreground,
                    GlassMaterial::Blur | GlassMaterial::Native => glass_foreground_color(t),
                }
            }
        }
    }
}

fn build_base_style(
    s: StyleRefinement,
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    lens_active: bool,
    t: &nsh_base::Theme,
) -> StyleRefinement {
    let spec = button_size(size.as_str()).unwrap_or(&crate::specs::BUTTON_SIZES[0]);
    let fg = button_foreground(variant, selected, lens_active, t);
    let is_lens = variant == ButtonVariant::Floating && !selected && lens_active;

    let mut s = s
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(px(spec.height_pt))
        .rounded(if variant == ButtonVariant::Floating {
            radius_px(RadiusStep::Full)
        } else {
            radius_px(RadiusStep::Md)
        })
        .border_color(AdaptiveColor::TRANSPARENT)
        .text_size(px(spec.font_size_pt))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg);

    s = if variant == ButtonVariant::Overlay {
        s.border_2()
    } else {
        s.border_1()
    };

    s = match spec.width_pt {
        Some(w) => s.w(px(w)),
        None => s.px(px(spec.padding_x_pt)).gap(px(spec.gap_pt)),
    };

    s = apply_color_motion(s);

    match variant {
        ButtonVariant::Default => s.bg(t.primary).shadow_xs(),
        ButtonVariant::Destructive => s
            .bg(opacity_by_scheme(t.destructive, 1.0, 0.60))
            .shadow_xs(),
        ButtonVariant::Outline => s
            .border_color(AdaptiveColor::new(t.border.light, t.input.dark))
            .bg(AdaptiveColor::new(
                t.background.light,
                t.input.dark.alpha(t.input.dark.a * 0.30),
            ))
            .shadow_xs(),
        ButtonVariant::Secondary => s.bg(t.secondary).shadow_xs(),
        ButtonVariant::Ghost => s.bg(AdaptiveColor::TRANSPARENT),
        ButtonVariant::Link => s.bg(AdaptiveColor::TRANSPARENT).underline(),
        ButtonVariant::Overlay => s.bg(AdaptiveColor::TRANSPARENT),
        ButtonVariant::Floating => {
            if is_lens {
                // Refraction lens draws the surface behind the label; keep box clear.
                s.bg(AdaptiveColor::TRANSPARENT).shadow_sm()
            } else {
                match current_glass_material(t) {
                    GlassMaterial::Solid => s.border_color(t.border).bg(t.card).shadow_sm(),
                    GlassMaterial::Native => s
                        .bg(AdaptiveColor::TRANSPARENT)
                        .glass_effect(GlassEffect::Regular)
                        .glass_tint_color(glass_native_tint(t)),
                    GlassMaterial::Blur => {
                        let blur = t.number("glass-blur").unwrap_or(0.0);
                        s.backdrop_blur(px(blur))
                            .border_color(glass_edge_color(t))
                            .bg(glass_tint_color(t))
                            .shadow_sm()
                    }
                }
            }
        }
    }
}

fn build_hover_style(
    s: StyleRefinement,
    variant: ButtonVariant,
    selected: bool,
    t: &nsh_base::Theme,
) -> StyleRefinement {
    if selected && matches!(variant, ButtonVariant::Default | ButtonVariant::Destructive) {
        return s.bg(t.accent);
    }
    match variant {
        ButtonVariant::Default => s.bg(mix_adaptive_srgb(t.primary, 0.90, t.foreground)),
        ButtonVariant::Destructive => s.bg(opacity_by_scheme(t.destructive, 0.90, 0.60)),
        ButtonVariant::Outline => s.bg(AdaptiveColor::new(
            t.accent.light,
            t.input.dark.alpha(t.input.dark.a * 0.50),
        )),
        ButtonVariant::Secondary => s.bg(t.secondary.opacity(0.80)),
        ButtonVariant::Ghost => s.bg(AdaptiveColor::new(
            t.accent.light,
            t.accent.dark.alpha(t.accent.dark.a * 0.50),
        )),
        ButtonVariant::Link => s,
        ButtonVariant::Overlay => s
            .border_color(t.foreground)
            .ring(px(2.0))
            .ring_color(t.card),
        ButtonVariant::Floating => s.border_color(t.ring),
    }
}

fn build_active_style(s: StyleRefinement, variant: ButtonVariant) -> StyleRefinement {
    if matches!(variant, ButtonVariant::Link | ButtonVariant::Overlay) || reduce_motion() {
        s
    } else {
        s.scale(MOTION_SPEC.press_active_scale)
    }
}

fn build_focus_visible_style(
    s: StyleRefinement,
    variant: ButtonVariant,
    t: &nsh_base::Theme,
) -> StyleRefinement {
    if variant == ButtonVariant::Destructive {
        destructive_focus_ring_style(s, t)
    } else {
        focus_ring_style(s, t)
    }
}

fn build_selected_style(
    s: StyleRefinement,
    variant: ButtonVariant,
    t: &nsh_base::Theme,
    dark_selection: DarkSelection,
) -> StyleRefinement {
    if variant == ButtonVariant::Overlay {
        return s.border_color(t.primary);
    }
    if variant == ButtonVariant::Link {
        return s.bg(t.accent);
    }
    match dark_selection {
        DarkSelection::Input => s.bg(AdaptiveColor::new(t.accent.light, t.input.dark)),
        DarkSelection::Accent => s.bg(t.accent),
    }
}

/// Computes the typed Rust [`ButtonStyle`] recipe for the current active theme
/// and per-engine [`crate::ControlDefaults`].
pub fn button_style(
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    lens_active: bool,
) -> ButtonStyle {
    let t = theme();
    let defaults = control_defaults();
    let spec = button_size(size.as_str()).unwrap_or(&crate::specs::BUTTON_SIZES[0]);
    let foreground = button_foreground(variant, selected, lens_active, &t);

    ButtonStyle {
        base: build_base_style(
            StyleRefinement::default(),
            variant,
            size,
            selected,
            lens_active,
            &t,
        ),
        hover: build_hover_style(StyleRefinement::default(), variant, selected, &t),
        active: build_active_style(StyleRefinement::default(), variant),
        focus_visible: build_focus_visible_style(StyleRefinement::default(), variant, &t),
        selected: build_selected_style(
            StyleRefinement::default(),
            variant,
            &t,
            defaults.dark_selection,
        ),
        disabled: StyleRefinement::default().opacity(BUTTON_DISABLED_OPACITY),
        foreground,
        font_size_pt: spec.font_size_pt,
        underline: variant == ButtonVariant::Link,
    }
}

/// Applies the button style recipe reactively onto a host-owned interactive element
/// without introducing an extra wrapper view.
pub fn apply_button_style<E: Interactive>(
    el: E,
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    lens_active: bool,
) -> E {
    el.style_with(move |s| {
        let t = theme();
        build_base_style(s, variant, size, selected, lens_active, &t)
    })
    .hover(move |s| {
        s.style_with(move |s| {
            let t = theme();
            build_hover_style(s, variant, selected, &t)
        })
    })
    .active(move |s| s.style_with(move |s| build_active_style(s, variant)))
    .focus_visible(move |s| {
        s.style_with(move |s| {
            let t = theme();
            build_focus_visible_style(s, variant, &t)
        })
    })
    .disabled_style(|s| s.opacity(BUTTON_DISABLED_OPACITY))
    .selected_style(move || {
        let t = theme();
        let defaults = control_defaults();
        Style::from(build_selected_style(
            StyleRefinement::default(),
            variant,
            &t,
            defaults.dark_selection,
        ))
    })
}

/// Applies the button style recipe reactively onto a host-owned [`nsh_base::ButtonElement`]
/// without introducing an extra wrapper view.
pub fn apply_base_button_style(
    el: nsh_base::ButtonElement,
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    lens_active: bool,
) -> nsh_base::ButtonElement {
    el.style_with(move |s| {
        let t = theme();
        build_base_style(s, variant, size, selected, lens_active, &t)
    })
    .hover(move |s| {
        s.style_with(move |s| {
            let t = theme();
            build_hover_style(s, variant, selected, &t)
        })
    })
    .active(move |s| s.style_with(move |s| build_active_style(s, variant)))
    .focus_visible(move |s| {
        s.style_with(move |s| {
            let t = theme();
            build_focus_visible_style(s, variant, &t)
        })
    })
    .disabled_style(|s| s.opacity(BUTTON_DISABLED_OPACITY))
    .selected_style(move |s| {
        s.style_with(move |s| {
            let t = theme();
            let defaults = control_defaults();
            build_selected_style(s, variant, &t, defaults.dark_selection)
        })
    })
}

/// Props for [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual variant.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Size scale.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Disables presses and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows a leading `Spinner` and marks the button busy and disabled.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Marks the button as currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// ARIA expanded state for disclosures and popups.
    pub expanded: Prop<Option<bool>>,
    /// ARIA haspopup state.
    #[prop(default)]
    pub has_popup: Prop<bool>,
    /// Accessibility role (`"button"` or `"link"`).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Accessible name (required for icon-only buttons).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessible hint describing activation behavior.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Optional explicit press hit slop overriding platform defaults.
    pub hit_slop: Prop<Option<EdgeInsets>>,
    /// Optional backdrop decoration slot mounted first inside the button
    /// (used by `nsh-design/liquid` floating lens without coupling the core kit).
    pub backdrop: Prop<Option<Slot>>,
    /// When true on an unselected `floating` button, switches the box to lens finish.
    #[prop(default)]
    pub lens_active: Prop<bool>,
    /// Button label, icon, or mixed content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Triggered when the button is pressed.
    Press,
}

/// Styled button built on `nsh_base::Button`, owning variant/size appearance,
/// focus ring, hover/active/selected/disabled states, loading spinner,
/// platform hit slop, and an optional floating backdrop decoration slot.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let size = props.size;
    let disabled = props.disabled;
    let loading = props.loading;
    let selected = props.selected;
    let hit_slop = props.hit_slop;
    let lens_active = props.lens_active;

    nsh_base::button()
        .disabled(move || disabled.get() || loading.get())
        .busy(loading)
        .selected(selected)
        .expanded(props.expanded)
        .has_popup(props.has_popup)
        .role(props.role)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .hit_slop(move || {
            hit_slop.get().unwrap_or_else(|| {
                if variant.get() == ButtonVariant::Overlay {
                    Edges::default()
                } else {
                    default_button_hit_slop()
                }
            })
        })
        .style_with(move |s| {
            let t = theme();
            build_base_style(
                s,
                variant.get(),
                size.get(),
                selected.get(),
                lens_active.get(),
                &t,
            )
        })
        .hover(move |s| {
            s.style_with(move |s| {
                let t = theme();
                build_hover_style(s, variant.get(), selected.get(), &t)
            })
        })
        .active(move |s| s.style_with(move |s| build_active_style(s, variant.get())))
        .focus_visible(move |s| {
            s.style_with(move |s| {
                let t = theme();
                build_focus_visible_style(s, variant.get(), &t)
            })
        })
        .disabled_style(|s| s.opacity(BUTTON_DISABLED_OPACITY))
        .selected_style(move |s| {
            s.style_with(move |s| {
                let t = theme();
                let defaults = control_defaults();
                build_selected_style(s, variant.get(), &t, defaults.dark_selection)
            })
        })
        .on_press(move |_: &()| cx.emit(ButtonEvent::Press))
        .child(props.backdrop.place(|slot| {
            slot.absolute()
                .inset_0()
                .rounded_full()
                .pointer_events(PointerEvents::None)
        }))
        .child(dynamic(move || loading.get().then(spinner)))
        .child(props.children)
}

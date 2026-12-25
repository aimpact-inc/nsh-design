//! Headless Rust D1 verification suite (`nsh-testing` with `default-features = false`, ZERO QuickJS).
//!
//! Exercises Card, Badge, StatusIcon, Button, IconButton, Icon, Spinner, and font-aware Text,
//! including variant/size matrices, accessibility, keyboard focus, disabled/loading suppression,
//! phone 4 pt hit-slop & overlay exception, computed color & WCAG 4.5:1 contrast parity across all
//! four presets in light and dark mode, live theme switching & `reset_theme()`, per-runtime state
//! isolation, and the host-owned `gen-ui#64` / `fin-ui#88` style-handoff fixture.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::element::Style;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{FontFamily, MountItem, NodeId, PropertyValue, StyleDecl, StyleKey};
use nsh_design::{
    BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize, CardVariant, ColorScheme,
    ControlDefaults, DarkSelection, DesignStyle, DesignTokens, FontStacks, StatusColors,
    StatusTone, apply_design_theme, apply_theme, badge, button, button_style, button_variants,
    card, card_action, card_content, card_description, card_footer, card_header, card_style,
    card_title, card_variants, control_defaults, design_theme, font_registration_count,
    glass_tokens, icon, icon_button, load_fonts, reset_control_defaults, reset_theme,
    set_control_defaults, spinner, status_icon, text as design_text, theme_to_tokens,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(dark: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(900.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        nsh_core::platform::ColorScheme::Dark
    } else {
        nsh_core::platform::ColorScheme::Light
    };
    config
}

fn phone_config<C: Component>(os: Os) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(375.0), px(812.0));
    config.environment.os = os;
    config.environment.idiom = Idiom::Phone;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

fn font_name(style: &nsh_core::ResolvedTextStyle) -> String {
    style
        .font_family
        .map(|f| f.name().to_string())
        .unwrap_or_default()
}

fn hex_u32(color: u32) -> String {
    format!("#{color:08x}")
}

fn luminance(color: u32, surface: u32) -> f64 {
    let channel = |c: u32, shift: u32| ((c >> shift) & 0xff) as f64 / 255.0;
    let alpha = channel(color, 0);
    let linear = |shift: u32| {
        let ch = channel(color, shift) * alpha + channel(surface, shift) * (1.0 - alpha);
        if ch <= 0.04045 {
            ch / 12.92
        } else {
            ((ch + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(24) + 0.7152 * linear(16) + 0.0722 * linear(8)
}

fn contrast_ratio(fg: u32, bg: u32, surface: u32) -> f64 {
    let ink = luminance(fg, 0xffff_ffff);
    let fill = luminance(bg, surface);
    let (hi, lo) = if ink >= fill { (ink, fill) } else { (fill, ink) };
    (hi + 0.05) / (lo + 0.05)
}

fn check_contrast(
    app: &Headless,
    scheme: ColorScheme,
    style: DesignStyle,
    label: &str,
    fill_id: Option<&str>,
    state: &str,
    failures: &mut Vec<String>,
) {
    let bg = |id: &str| {
        app.screen()
            .view_style(&format!("id:{id}"))
            .unwrap()
            .unwrap()
            .background_color
            .unwrap()
    };
    let ink = app
        .screen()
        .span_style(&format!("text:{label}"))
        .unwrap()
        .color
        .0;
    for surface_id in ["page", "card", "muted"] {
        let surface = bg(surface_id);
        let fill = fill_id.map(bg).unwrap_or(surface);
        let ratio = contrast_ratio(ink, fill, surface);
        if ratio < 4.5 {
            failures.push(format!(
                "{scheme:?} {style:?} {label} {state} on {surface_id}: {ratio:.2}"
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// 1. Native module registration & per-component web splitting
// ---------------------------------------------------------------------------

#[test]
fn native_module_registry_and_web_split_are_flat_and_distinct() {
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].specifier(), Some("nsh-design/native"));

    // Distinct from all 6 nsh.json TSX export keys.
    for tsx_export in [
        "nsh-design",
        "nsh-design/icons",
        "nsh-design/typography",
        "nsh-design/themes",
        "nsh-design/motion",
        "nsh-design/liquid",
    ] {
        assert_ne!(sets[0].specifier(), Some(tsx_export));
    }

    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must support per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let part_names: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "__set",
        "Card",
        "CardHeader",
        "CardTitle",
        "CardDescription",
        "CardAction",
        "CardContent",
        "CardFooter",
        "Badge",
        "StatusIcon",
        "Button",
        "IconButton",
        "Icon",
        "Spinner",
        "Text",
    ] {
        assert!(
            part_names.contains(&expected),
            "missing split part `{expected}` in {part_names:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Card family, inherited CardSize, ControlDefaults & gen-ui#64 host handoff
// ---------------------------------------------------------------------------

#[component]
fn CardAndHostFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let host_ref = element_ref();
    let focused_host = signal(false);

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("set-xl")
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                card_radius: Some(CardRadius::Xl),
                                ..ControlDefaults::default()
                            });
                        })
                        .child("XL"),
                )
                .child(
                    button()
                        .test_id("reset-defaults")
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Reset defaults"),
                )
                .child(
                    button()
                        .test_id("to-blueprint")
                        .on_press(|_: &()| {
                            let _ = apply_design_theme(
                                DesignStyle::Blueprint,
                                std::iter::empty::<DesignTokens>(),
                            );
                        })
                        .child("Blueprint"),
                )
                .child(
                    button()
                        .test_id("to-manifest")
                        .on_press(|_: &()| reset_theme())
                        .child("Manifest"),
                )
                .child(
                    button()
                        .test_id("focus-host")
                        .on_press(move |_: &()| {
                            host_ref.focus();
                            focused_host.set(true);
                        })
                        .child("Focus host"),
                ),
        )
        .child(
            card()
                .test_id("card-default")
                .child(
                    card_header()
                        .action(
                            button()
                                .test_id("header-action")
                                .size(ButtonSize::Xs)
                                .child("Edit"),
                        )
                        .child(card_title().test_id("title-default").child("Default Title"))
                        .child(card_description().child("Default description")),
                )
                .child(card_content().child(text("Body")))
                .child(card_footer().child(text("Footer"))),
        )
        .child(
            card()
                .test_id("card-sm")
                .size(CardSize::Sm)
                .variant(CardVariant::Warning)
                .child(
                    card_header()
                        .child(card_title().test_id("title-sm").child("Small Title"))
                        .child(card_action().child(text("Action"))),
                ),
        )
        .child(
            card()
                .test_id("card-xs-muted")
                .size(CardSize::Xs)
                .variant(CardVariant::Muted)
                .child(card_title().test_id("title-xs").child("XS Title")),
        )
        // Caller layout override applied after Card's own recipe preserves recipe fill/radius.
        .child(
            card()
                .test_id("card-layout-override")
                .size(CardSize::Sm)
                .variant(CardVariant::Muted)
                .app_class("w-[240px]")
                .child(text("Fixed width card")),
        )
        // Host-owned view for gen-ui#64 / fin-ui#88: zero wrapper, owns test_id + element_ref + role + label
        .child(
            card_style()
                .variant(CardVariant::Muted)
                .size(CardSize::Xs)
                .apply(
                    view()
                        .test_id("gen-ui-host-card")
                        .element_ref(&host_ref)
                        .focusable(true)
                        .role(AccessibilityRole::Region)
                        .label("GenUI Host Card")
                        .child(text("Host content")),
                ),
        )
        // Second host-owned view styled purely via `card_variants(...)` + `.app_class(...)`
        .child(
            view()
                .test_id("gen-ui-raw-recipe")
                .role(AccessibilityRole::Region)
                .label("Raw Recipe Host")
                .app_class(move || {
                    Some(SharedString::from(card_variants(
                        CardVariant::Muted,
                        CardSize::Xs,
                        &control_defaults(),
                    )))
                })
                .child(text("Raw recipe content")),
        )
        .child(text(move || {
            let cls = card_variants(CardVariant::Muted, CardSize::Xs, &control_defaults());
            format!(
                "Radius:{} HostFocused:{}",
                if cls.contains("rounded-xl") { "xl" } else { "lg" },
                focused_host.get()
            )
        }))
}

#[test]
fn card_inherited_size_and_gen_ui_host_owned_style_handoff() {
    let mut app = Headless::start(desktop_config::<CardAndHostFixture>(false)).unwrap();
    app.wait_for("id:gen-ui-host-card").unwrap();

    // CardTitle inherits CardSize (default = text-base 16 pt, sm/xs = text-sm 14 pt) & role=header level=2.
    let title_default = app.screen().span_style("text:Default Title").unwrap();
    let title_sm = app.screen().span_style("text:Small Title").unwrap();
    let title_xs = app.screen().span_style("text:XS Title").unwrap();
    assert_eq!(title_default.font_size.0, 16.0);
    assert_eq!(title_sm.font_size.0, 14.0);
    assert_eq!(title_xs.font_size.0, 14.0);

    let title_a11y = app
        .screen()
        .accessibility(Some("id:title-default"))
        .unwrap()
        .unwrap();
    assert_eq!(title_a11y.role, Some(AccessibilityRole::Header));
    assert_eq!(
        app.screen().accessibility_level("id:title-default").unwrap(),
        Some(2)
    );

    // Caller layout override (`w-[240px]`) wins while Card's own muted recipe fill is preserved.
    assert_eq!(
        app.screen()
            .layout("id:card-layout-override")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        240.0
    );
    assert_eq!(
        app.screen()
            .view_style("id:card-layout-override")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );

    // Host-owned view keeps its own role, label, test_id, element_ref with ZERO wrapper view.
    let host_a11y = app
        .screen()
        .accessibility(Some("id:gen-ui-host-card"))
        .unwrap()
        .unwrap();
    assert_eq!(host_a11y.role, Some(AccessibilityRole::Region));
    assert_eq!(host_a11y.label.as_deref(), Some("GenUI Host Card"));

    let card_bg = app
        .screen()
        .view_style("id:card-xs-muted")
        .unwrap()
        .unwrap()
        .background_color;
    let host_bg = app
        .screen()
        .view_style("id:gen-ui-host-card")
        .unwrap()
        .unwrap()
        .background_color;
    let raw_bg = app
        .screen()
        .view_style("id:gen-ui-raw-recipe")
        .unwrap()
        .unwrap()
        .background_color;
    assert_eq!(card_bg, host_bg);
    assert_eq!(card_bg, raw_bg);
    assert_eq!(card_bg, Some(0xf0f0_f0ff)); // Soft light muted

    // Live theme switch updates Card AND both host-owned views without remounting.
    app.press("id:to-blueprint").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let bp_card_bg = app
        .screen()
        .view_style("id:card-xs-muted")
        .unwrap()
        .unwrap()
        .background_color;
    let bp_host_bg = app
        .screen()
        .view_style("id:gen-ui-host-card")
        .unwrap()
        .unwrap()
        .background_color;
    let bp_raw_bg = app
        .screen()
        .view_style("id:gen-ui-raw-recipe")
        .unwrap()
        .unwrap()
        .background_color;
    assert_eq!(bp_card_bg, Some(0xe7f0_fcff)); // Blueprint light muted
    assert_eq!(bp_card_bg, bp_host_bg);
    assert_eq!(bp_card_bg, bp_raw_bg);

    // Scoped ControlDefaults::card_radius updates mounted recipes and host ref stays intact.
    assert!(app.shows("Radius:lg HostFocused:false"));
    app.press("id:set-xl").unwrap();
    app.wait_for("text:Radius:xl HostFocused:false").unwrap();
    app.press("id:focus-host").unwrap();
    app.wait_for("text:Radius:xl HostFocused:true").unwrap();

    // Reset theme & defaults restores original state.
    app.press("id:reset-defaults").unwrap();
    app.wait_for("text:Radius:lg HostFocused:true").unwrap();
    app.press("id:to-manifest").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let restored_bg = app
        .screen()
        .view_style("id:gen-ui-host-card")
        .unwrap()
        .unwrap()
        .background_color;
    assert_ne!(restored_bg, bp_host_bg);
}

// ---------------------------------------------------------------------------
// 3. Badge (9 variants, overPicture, icon Foreground inheritance) & StatusIcon
// ---------------------------------------------------------------------------

#[component]
fn BadgeAndStatusFixture() -> impl IntoElement {
    let custom_status_layer = DesignTokens::new()
        .with_light("success-text", "#214e45")
        .with_light("warning-text", "#6f3c04")
        .with_light("danger-text", "#8c1d2c")
        .with_light("info-text", "#1d4f91")
        .with_light("brand-text", "#1d4f91")
        .with_dark("success-text", "#93efb8");
    let _ = apply_design_theme(DesignStyle::Soft, [custom_status_layer]);

    view()
        .app_class("flex-1 gap-3 bg-muted p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("separate-status")
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                status_colors: Some(StatusColors::SeparateText),
                                ..ControlDefaults::default()
                            });
                        })
                        .child("Separate"),
                )
                .child(
                    button()
                        .test_id("shared-status")
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Shared"),
                ),
        )
        .child(
            view().app_class("flex-row flex-wrap gap-2").children(
                BadgeVariant::ALL.into_iter().map(|v| {
                    badge()
                        .badge_test_id(format!("badge-{}", v.as_str()))
                        .variant(v)
                        .child(format!("Badge {}", v.as_str()))
                }),
            ),
        )
        .child(
            badge()
                .badge_test_id("badge-icons")
                .variant(BadgeVariant::Success)
                .accessibility_label("System online")
                .child(icon().test_id("icon-inherited").name("circle-check"))
                .child(
                    icon()
                        .test_id("icon-tinted")
                        .icon_class("text-primary")
                        .name("star"),
                )
                .child(icon().test_id("icon-large").size(18.0).name("star"))
                .child("Online"),
        )
        .child(
            badge()
                .badge_test_id("badge-pic")
                .variant(BadgeVariant::Warning)
                .over_picture(true)
                .accessibility_label("Signed out")
                .child("Signed out"),
        )
        .child(
            view()
                .test_id("badge-row")
                .app_class("h-8 flex-row items-center justify-between")
                .child(badge().badge_test_id("badge-centered").child("Active"))
                .child(
                    badge()
                        .badge_test_id("badge-pic-centered")
                        .variant(BadgeVariant::Warning)
                        .over_picture(true)
                        .child("Overlay"),
                ),
        )
        .child(
            view().app_class("flex-row gap-2").children(
                StatusTone::ALL.into_iter().enumerate().map(|(idx, tone)| {
                    status_icon()
                        .test_id(&format!("status-{idx}"))
                        .tone(tone)
                        .accessibility_label(format!("Tone {idx}"))
                }),
            ),
        )
}

#[test]
fn badge_variants_over_picture_icon_inheritance_and_status_icons() {
    let mut app = Headless::start(desktop_config::<BadgeAndStatusFixture>(false)).unwrap();
    app.wait_for("id:badge-pic").unwrap();

    // All 9 variants render visibly.
    for v in BadgeVariant::ALL {
        let id = format!("id:badge-{}", v.as_str());
        assert!(app.screen().layout(&id).unwrap().is_some(), "missing {id}");
    }

    // Badge accessibility label & icon size/tint inheritance.
    let badge_a11y = app
        .screen()
        .accessibility(Some("id:badge-icons"))
        .unwrap()
        .unwrap();
    assert_eq!(badge_a11y.label.as_deref(), Some("System online"));
    assert_eq!(
        app.screen()
            .layout("id:icon-inherited")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        12.0
    );
    assert_eq!(
        app.screen()
            .layout("id:icon-tinted")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        12.0
    );
    assert_eq!(
        app.screen()
            .layout("id:icon-large")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        18.0
    );

    // over_picture creates opaque bg-card underlay `<id>-underlay` around `<id>`.
    let underlay_style = app
        .screen()
        .view_style("id:badge-pic-underlay")
        .unwrap()
        .unwrap();
    assert_eq!(underlay_style.background_color, Some(0xffff_ffff)); // Soft light card
    let pic_a11y = app
        .screen()
        .accessibility(Some("id:badge-pic"))
        .unwrap()
        .unwrap();
    assert_eq!(pic_a11y.label.as_deref(), Some("Signed out"));

    // Badges stay compact inside flex-col and center vertically inside `h-8 flex-row items-center`.
    let icons_bounds = app
        .screen()
        .layout("id:badge-icons")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(icons_bounds.size.width.0 < 200.0);
    let underlay_bounds = app
        .screen()
        .layout("id:badge-pic-underlay")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(underlay_bounds.size.width.0 < 200.0);
    let row_bounds = app.screen().layout("id:badge-row").unwrap().unwrap().bounds;
    assert_eq!(row_bounds.size.height.0, 32.0);
    let centered_bounds = app
        .screen()
        .layout("id:badge-centered")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(centered_bounds.origin.y.0 - row_bounds.origin.y.0, 6.0);
    let pic_centered_bounds = app
        .screen()
        .layout("id:badge-pic-centered-underlay")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(pic_centered_bounds.origin.y.0 - row_bounds.origin.y.0, 6.0);

    // Status colors reactively switch from shared (`success`) to separate-text (`success-text`) and back.
    let initial_ink = app.screen().span_style("text:Online").unwrap().color;
    assert_eq!(initial_ink.0, 0x0f69_53ff);
    app.press("id:separate-status").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let separate_ink = app.screen().span_style("text:Online").unwrap().color;
    assert_eq!(separate_ink.0, 0x214e_45ff);
    app.press("id:shared-status").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let reset_ink = app.screen().span_style("text:Online").unwrap().color;
    assert_eq!(reset_ink.0, 0x0f69_53ff);

    // All 7 StatusIcons render at size-3.5 (14 pt).
    for idx in 0..StatusTone::ALL.len() {
        let sel = format!("id:status-{idx}");
        let bounds = app.screen().layout(&sel).unwrap().unwrap().bounds;
        assert_eq!(bounds.size.width.0, 14.0);
        assert_eq!(bounds.size.height.0, 14.0);
    }
}

// ---------------------------------------------------------------------------
// 4. Button (8 variants, 8 sizes, loading, disabled, icon-only, IconButton, keyboard focus)
// ---------------------------------------------------------------------------

#[component]
fn ButtonInteractionFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let enabled_presses = signal(0u32);
    let disabled_presses = signal(0u32);
    let loading_presses = signal(0u32);
    let icon_only_presses = signal(0u32);
    let icon_btn_presses = signal(0u32);
    let selected = signal(false);

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view().app_class("flex-row flex-wrap gap-2").children(
                ButtonVariant::ALL.into_iter().enumerate().map(|(i, v)| {
                    button()
                        .test_id(&format!("btn-v-{i}"))
                        .variant(v)
                        .child(format!("V{i}"))
                }),
            ),
        )
        .child(
            view()
                .app_class("flex-row flex-wrap items-center gap-2")
                .children(ButtonSize::ALL.into_iter().enumerate().map(|(i, s)| {
                    button()
                        .test_id(&format!("btn-s-{i}"))
                        .size(s)
                        .accessibility_label(format!("Size {i}"))
                        .child("S")
                })),
        )
        .child(
            view()
                .app_class("flex-row flex-wrap items-center gap-2")
                .child(
                    button()
                        .test_id("btn-enabled")
                        .selected(selected)
                        .expanded(Some(true))
                        .has_popup(true)
                        .on_press(move |_: &()| {
                            enabled_presses.update(|n| *n += 1);
                            selected.set(!selected.get_untracked());
                        })
                        .child(icon().test_id("btn-check-icon").name("check"))
                        .child("Save"),
                )
                .child(
                    button()
                        .test_id("btn-disabled")
                        .disabled(true)
                        .on_press(move |_: &()| disabled_presses.update(|n| *n += 1))
                        .child(icon().name("lock"))
                        .child("Locked"),
                )
                .child(
                    button()
                        .test_id("btn-loading")
                        .loading(true)
                        .loading_label(move || {
                            Some(SharedString::from(if selected.get() {
                                "Uploading localized"
                            } else {
                                "Loading draft"
                            }))
                        })
                        .on_press(move |_: &()| loading_presses.update(|n| *n += 1))
                        .child("Uploading"),
                )
                // Caller layout override (`w-[220px]`) preserves Lg height (40 pt) and primary fill.
                .child(
                    button()
                        .test_id("btn-layout-override")
                        .size(ButtonSize::Lg)
                        .app_class("w-[220px]")
                        .child("Wide Action"),
                )
                .child(
                    button()
                        .test_id("btn-link-role")
                        .variant(ButtonVariant::Link)
                        .role(AccessibilityRole::Link)
                        .child("Docs"),
                )
                .child(
                    button()
                        .test_id("btn-icon-only")
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Outline)
                        .accessibility_label("Refresh list")
                        .on_press(move |_: &()| icon_only_presses.update(|n| *n += 1))
                        .child(icon().name("refresh-cw")),
                )
                .child(
                    icon_button()
                        .test_id("icon-btn-default")
                        .icon("star")
                        .label("Star item")
                        .shortcut("S")
                        .active(selected)
                        .on_press(move |_: &()| icon_btn_presses.update(|n| *n += 1)),
                )
                .child(
                    icon_button()
                        .test_id("icon-btn-compact")
                        .icon("code-xml")
                        .label("Show code")
                        .compact(true)
                        .on_press(|_: &()| {}),
                )
                .child(spinner().test_id("standalone-spinner").label("Syncing")),
        )
        .child(text(move || {
            format!(
                "Counts: e={} d={} l={} io={} ib={}",
                enabled_presses.get(),
                disabled_presses.get(),
                loading_presses.get(),
                icon_only_presses.get(),
                icon_btn_presses.get()
            )
        }))
}

#[test]
fn button_variants_sizes_press_delivery_loading_disabled_and_keyboard_focus() {
    let mut app = Headless::start(desktop_config::<ButtonInteractionFixture>(false)).unwrap();
    app.wait_for("id:btn-enabled").unwrap();

    // Check all 8 sizes dimensions: Default(36), Xs(24), Sm(32), Lg(40), Icon(36x36), IconXs(24x24), IconSm(32x32), IconLg(40x40).
    let expected_heights = [36.0, 24.0, 32.0, 40.0, 36.0, 24.0, 32.0, 40.0];
    for (i, expected_h) in expected_heights.iter().enumerate() {
        let bounds = app
            .screen()
            .layout(&format!("id:btn-s-{i}"))
            .unwrap()
            .unwrap()
            .bounds;
        assert_eq!(bounds.size.height.0, *expected_h, "size index {i} height");
        if i >= 4 {
            assert_eq!(bounds.size.width.0, *expected_h, "icon size index {i} width");
        }
    }

    // Caller layout override (`w-[220px]`) wins while Button's own Lg height & primary fill remain intact.
    let wide_bounds = app
        .screen()
        .layout("id:btn-layout-override")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(wide_bounds.size.width.0, 220.0);
    assert_eq!(wide_bounds.size.height.0, 40.0);
    assert_eq!(
        app.screen()
            .view_style("id:btn-layout-override")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0x3b74_d4ff)
    );

    // Icon inside Button gets default size-4 (16 pt).
    assert_eq!(
        app.screen()
            .layout("id:btn-check-icon")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        16.0
    );

    // IconButton target sizes: 44 pt default, 36 pt compact.
    assert_eq!(
        app.screen()
            .layout("id:icon-btn-default")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        44.0
    );
    assert_eq!(
        app.screen()
            .layout("id:icon-btn-compact")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        36.0
    );

    // Accessibility attributes.
    let enabled_a11y = app
        .screen()
        .accessibility(Some("id:btn-enabled"))
        .unwrap()
        .unwrap();
    assert_eq!(enabled_a11y.role, Some(AccessibilityRole::Button));
    assert_eq!(enabled_a11y.expanded, Some(true));
    assert!(!enabled_a11y.disabled);
    assert!(!enabled_a11y.busy);

    let disabled_a11y = app
        .screen()
        .accessibility(Some("id:btn-disabled"))
        .unwrap()
        .unwrap();
    assert!(disabled_a11y.disabled);

    let loading_a11y = app
        .screen()
        .accessibility(Some("id:btn-loading"))
        .unwrap()
        .unwrap();
    assert!(loading_a11y.disabled);
    assert!(loading_a11y.busy);
    assert_eq!(
        app.screen()
            .accessibility(Some("id:btn-loading >> label:Loading draft"))
            .unwrap()
            .and_then(|n| n.role),
        Some(AccessibilityRole::Progressbar)
    );

    let link_a11y = app
        .screen()
        .accessibility(Some("id:btn-link-role"))
        .unwrap()
        .unwrap();
    assert_eq!(link_a11y.role, Some(AccessibilityRole::Link));

    let icon_only_a11y = app
        .screen()
        .accessibility(Some("id:btn-icon-only"))
        .unwrap()
        .unwrap();
    assert_eq!(icon_only_a11y.role, Some(AccessibilityRole::Button));
    assert_eq!(icon_only_a11y.label.as_deref(), Some("Refresh list"));

    let spinner_a11y = app
        .screen()
        .accessibility(Some("id:standalone-spinner"))
        .unwrap()
        .unwrap();
    assert_eq!(spinner_a11y.role, Some(AccessibilityRole::Progressbar));
    assert!(spinner_a11y.busy);
    assert_eq!(spinner_a11y.label.as_deref(), Some("Syncing"));

    // Single press delivery on enabled, icon-only, and IconButton.
    app.press("id:btn-enabled").unwrap();
    app.wait_for("text:Counts: e=1 d=0 l=0 io=0 ib=0").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:btn-enabled"))
            .unwrap()
            .unwrap()
            .selected
    );
    // Reactive loading_label updates the mounted Spinner inside Button without remounting.
    assert_eq!(
        app.screen()
            .accessibility(Some("id:btn-loading >> label:Uploading localized"))
            .unwrap()
            .and_then(|n| n.role),
        Some(AccessibilityRole::Progressbar)
    );

    // Disabled & loading suppress presses.
    let _ = app.press("id:btn-disabled");
    let _ = app.press("id:btn-loading");
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Counts: e=1 d=0 l=0 io=0 ib=0"));

    // Icon-only & IconButton presses deliver cleanly.
    app.press("id:btn-icon-only").unwrap();
    app.press("id:icon-btn-default").unwrap();
    app.wait_for("text:Counts: e=1 d=0 l=0 io=1 ib=1").unwrap();

    // Verify pure-Rust dark_selection recipe toggle.
    let dark_input = ControlDefaults {
        dark_selection: Some(DarkSelection::Input),
        ..ControlDefaults::default()
    };
    assert!(
        button_variants(ButtonVariant::Default, ButtonSize::Default, &dark_input, "")
            .contains("dark:selected:bg-input")
    );
    assert!(
        !button_variants(ButtonVariant::Link, ButtonSize::Default, &dark_input, "")
            .contains("dark:selected:bg-input")
    );
    assert!(
        !button_variants(ButtonVariant::Overlay, ButtonSize::Default, &dark_input, "")
            .contains("dark:selected:bg-input")
    );
    assert!(
        button_style()
            .variant(ButtonVariant::Default)
            .text_class()
            .contains("text-primary-foreground")
    );
}

#[component]
fn KeyboardFocusFixture() -> impl IntoElement {
    let presses = signal(0u32);
    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            button()
                .test_id("kbd-btn")
                .on_press(move |_: &()| presses.update(|n| *n += 1))
                .child("Activate"),
        )
        .child(
            button()
                .test_id("kbd-disabled")
                .disabled(true)
                .on_press(move |_: &()| presses.update(|n| *n += 10))
                .child("Skipped"),
        )
        .child(text(move || format!("KbdPresses:{}", presses.get())))
}

#[test]
fn button_receives_keyboard_focus_and_activates_on_enter() {
    let mut app = Headless::start(desktop_config::<KeyboardFocusFixture>(false)).unwrap();
    app.wait_for("id:kbd-btn").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:KbdPresses:1").unwrap();
    // Tabbing again skips disabled button (or cannot activate it).
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(!app.shows("KbdPresses:11"));
}

// ---------------------------------------------------------------------------
// 5. Phone 4 pt hit-slop default & Overlay exact-box exception
// ---------------------------------------------------------------------------

#[component]
fn HitSlopFixture() -> impl IntoElement {
    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(button().test_id("slop-default").child("Default"))
        .child(
            button()
                .test_id("slop-overlay")
                .variant(ButtonVariant::Overlay)
                .child("Overlay"),
        )
        .child(button().test_id("slop-custom").hit_slop(8.0).child("Custom"))
}

fn collect_hit_slops(config: EngineConfig) -> HashMap<String, EdgeInsets> {
    let id_by_node: Arc<Mutex<HashMap<NodeId, String>>> = Arc::new(Mutex::new(HashMap::new()));
    let slop_by_node: Arc<Mutex<HashMap<NodeId, EdgeInsets>>> =
        Arc::new(Mutex::new(HashMap::new()));

    let mut app = Headless::start(config).unwrap();
    let ids_obs = Arc::clone(&id_by_node);
    let slops_obs = Arc::clone(&slop_by_node);
    app.observe(move |_step, batch| {
        let mut ids = ids_obs.lock().unwrap();
        let mut slops = slops_obs.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewProps { id, props } = item {
                if let Some(tid) = &props.test_id {
                    ids.insert(*id, tid.to_string());
                }
                slops.insert(*id, props.hit_slop);
            }
        }
    });
    app.wait_for("id:slop-custom").unwrap();

    let ids = id_by_node.lock().unwrap();
    let slops = slop_by_node.lock().unwrap();
    let mut out = HashMap::new();
    for (node, tid) in ids.iter() {
        out.insert(tid.clone(), slops.get(node).copied().unwrap_or_default());
    }
    out
}

#[test]
fn phone_buttons_default_to_4pt_hit_slop_except_overlay_and_desktop() {
    let phone_slops = collect_hit_slops(phone_config::<HitSlopFixture>(Os::Ios));
    assert_eq!(phone_slops["slop-default"], EdgeInsets::all(px(4.0)));
    assert_eq!(
        phone_slops["slop-overlay"],
        EdgeInsets::default(),
        "Overlay button must keep exact bounds (no hit slop) even on phones"
    );
    assert_eq!(phone_slops["slop-custom"], EdgeInsets::all(px(8.0)));

    let desktop_slops = collect_hit_slops(desktop_config::<HitSlopFixture>(false));
    assert_eq!(desktop_slops["slop-default"], EdgeInsets::default());
    assert_eq!(desktop_slops["slop-overlay"], EdgeInsets::default());
    assert_eq!(desktop_slops["slop-custom"], EdgeInsets::all(px(8.0)));
}

// ---------------------------------------------------------------------------
// 6. Computed color & WCAG 4.5:1 contrast parity across all 4 presets (light & dark) + reset
// ---------------------------------------------------------------------------

#[component]
fn ContrastAndPresetFixture() -> impl IntoElement {
    // Establish a distinct host manifest theme first so reset_theme() is verifiable.
    let manifest = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("primary", "#6b21a8")
            .with_dark("primary", "#d8b4fe")],
    );
    set_tokens(theme_to_tokens(&manifest).unwrap());

    view()
        .test_id("page")
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .children(DesignStyle::ALL.into_iter().map(|style| {
                    button()
                        .test_id(&format!("preset-{}", style.as_str()))
                        .on_press(move |_: &()| {
                            let _ = apply_design_theme(style, [glass_tokens()]);
                        })
                        .child(style.as_str())
                }))
                .child(
                    button()
                        .test_id("preset-reset")
                        .on_press(|_: &()| reset_theme())
                        .child("Reset"),
                ),
        )
        .child(
            view().test_id("card").app_class("gap-3 bg-card p-4").child(
                view()
                    .test_id("muted")
                    .app_class("gap-3 bg-muted p-4")
                    .child(text("Secondary text").app_class("text-muted-foreground"))
                    .children(
                        [
                            BadgeVariant::Success,
                            BadgeVariant::Warning,
                            BadgeVariant::Danger,
                            BadgeVariant::Info,
                            BadgeVariant::Destructive,
                        ]
                        .into_iter()
                        .map(|v| {
                            badge()
                                .badge_test_id(format!("badge-{}", v.as_str()))
                                .variant(v)
                                .child(format!("Badge {}", v.as_str()))
                        }),
                    )
                    .child(button().test_id("primary").child("Continue"))
                    .child(
                        button()
                            .test_id("destructive")
                            .variant(ButtonVariant::Destructive)
                            .child("Discard"),
                    )
                    .child(
                        button()
                            .test_id("float")
                            .variant(ButtonVariant::Floating)
                            .child("Floating action"),
                    ),
            ),
        )
}

#[test]
fn all_four_presets_hit_wcag_4_5_contrast_and_exact_colors_in_light_and_dark_plus_reset() {
    for (is_dark, scheme) in [(false, ColorScheme::Light), (true, ColorScheme::Dark)] {
        let mut app = Headless::start(desktop_config::<ContrastAndPresetFixture>(is_dark)).unwrap();
        app.wait_for("id:primary").unwrap();

        let manifest_primary = app
            .screen()
            .view_style("id:primary")
            .unwrap()
            .unwrap()
            .background_color
            .unwrap();
        let expected_manifest = match scheme {
            ColorScheme::Light => "#6b21a8ff",
            ColorScheme::Dark => "#d8b4feff",
        };
        assert_eq!(hex_u32(manifest_primary), expected_manifest);

        let mut failures = Vec::new();

        for style in DesignStyle::ALL {
            app.press(&format!("id:preset-{}", style.as_str())).unwrap();
            app.wait(Duration::from_millis(180)).unwrap();

            // Verify exact primary color parity against D0 theme data.
            let resolved = design_theme(style, [glass_tokens()]).resolve(scheme);
            let expected_primary = format!(
                "{}ff",
                resolved.get("primary").and_then(|v| v.as_str()).unwrap()
            );
            let actual_primary = app
                .screen()
                .view_style("id:primary")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap();
            assert_eq!(
                hex_u32(actual_primary),
                expected_primary,
                "{style:?} {scheme:?} primary mismatch"
            );

            check_contrast(&app, scheme, style, "Secondary text", None, "rest", &mut failures);
            for variant in ["success", "warning", "danger", "info", "destructive"] {
                check_contrast(
                    &app,
                    scheme,
                    style,
                    &format!("Badge {variant}"),
                    Some(&format!("badge-{variant}")),
                    "rest",
                    &mut failures,
                );
            }
            for (label, id) in [("Continue", "primary"), ("Discard", "destructive")] {
                check_contrast(&app, scheme, style, label, Some(id), "rest", &mut failures);
                app.hover(&format!("id:{id}")).unwrap();
                app.wait(Duration::from_millis(160)).unwrap();
                check_contrast(&app, scheme, style, label, Some(id), "hover", &mut failures);
            }
        }

        assert!(
            failures.is_empty(),
            "contrast failures in {scheme:?}: {failures:?}"
        );

        // Live reset_theme() restores original manifest tokens without remounting.
        app.press("id:preset-reset").unwrap();
        app.wait(Duration::from_millis(180)).unwrap();
        let after_reset = app
            .screen()
            .view_style("id:primary")
            .unwrap()
            .unwrap()
            .background_color
            .unwrap();
        assert_eq!(hex_u32(after_reset), expected_manifest);
    }
}

// ---------------------------------------------------------------------------
// 7. Font-aware Text: CJK fallbacks, host font_stacks, style override, lazy per-runtime registration
// ---------------------------------------------------------------------------

#[component]
fn TypographyFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let loaded = signal(String::new());
    let reg_count = signal(0usize);

    let custom_style = Style::from_decls([StyleDecl::Set(
        StyleKey::FontFamily,
        PropertyValue::FontFamily(Some(FontFamily::new("Fixed face"))),
    )]);

    let host_georgia = DesignTokens::new()
        .with_theme("font-sans", "Georgia")
        .with_theme("font-mono", "monospace")
        .with_theme("tracking-body", "0px");

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            design_text()
                .test_id("prose-text")
                .app_class("text-base text-foreground")
                .child("審閱變更，確認後再開始建置。"),
        )
        .child(
            design_text()
                .test_id("mono-text")
                .mono(true)
                .app_class("text-sm text-primary")
                .child("const scale = 1.25"),
        )
        .child(
            design_text()
                .test_id("override-text")
                .inline_style(custom_style)
                .child("Local style"),
        )
        .child(
            design_text()
                .test_id("nested-outer")
                .child("Outer ")
                .child(design_text().child("Inner")),
        )
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("use-georgia")
                        .on_press(move |_: &()| {
                            let _ = apply_theme(&nsh_design::Theme::new(host_georgia.clone()));
                        })
                        .child("Georgia"),
                )
                .child(
                    button()
                        .test_id("set-stacks")
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                font_stacks: Some(FontStacks {
                                    sans: Some("\"Georgia\", \"PingFang SC\", serif".to_owned()),
                                    mono: Some("'Example Mono', monospace".to_owned()),
                                }),
                                ..ControlDefaults::default()
                            });
                        })
                        .child("Stacks"),
                )
                .child(
                    button()
                        .test_id("back-to-soft")
                        .on_press(|_: &()| {
                            let _ = apply_design_theme(
                                DesignStyle::Soft,
                                std::iter::empty::<DesignTokens>(),
                            );
                        })
                        .child("Soft"),
                )
                .child(
                    button()
                        .test_id("load-fonts")
                        .on_press(move |_: &()| {
                            spawn(async move {
                                let names = load_fonts().await.unwrap_or_default();
                                loaded.set(names.join(" / "));
                                reg_count.set(font_registration_count());
                            });
                        })
                        .child("Load fonts"),
                ),
        )
        .child(text(move || {
            format!("Loaded:{} RegCount:{}", loaded.get(), reg_count.get())
        }))
}

#[test]
fn font_aware_text_cjk_fallback_host_stacks_and_once_per_runtime_registration() {
    let mut app = Headless::start(desktop_config::<TypographyFixture>(false)).unwrap();
    app.wait_for("id:prose-text").unwrap();

    // Prose uses Inter + CJK fallbacks + antialiased + -0.12 tracking.
    let prose_sel = "text:審閱變更，確認後再開始建置。";
    let mono_sel = "text:const scale = 1.25";
    let prose = app.screen().span_style(prose_sel).unwrap();
    assert!(font_name(&prose).contains("Inter"));
    assert!(font_name(&prose).contains("PingFang SC"));
    assert!(font_name(&prose).contains("Noto Sans CJK SC"));
    assert!((prose.letter_spacing.0 - (-0.12)).abs() < 0.01);

    // Code uses JetBrains Mono + CJK fallbacks without prose body tracking.
    let mono = app.screen().span_style(mono_sel).unwrap();
    assert!(font_name(&mono).contains("JetBrains Mono"));
    assert!(font_name(&mono).contains("PingFang SC"));
    assert_eq!(mono.letter_spacing.0, 0.0);

    // Explicit caller style overrides resolved font stack.
    let override_style = app.screen().span_style("text:Local style").unwrap();
    assert_eq!(font_name(&override_style), "Fixed face");

    // Nested Text renders both outer and inner spans inside one inline text node.
    assert!(app.shows("Outer Inner"));

    // Host font_stacks only applies while primary family matches, and drops on brand switch.
    app.press("id:use-georgia").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let georgia = app.screen().span_style(prose_sel).unwrap();
    assert_eq!(font_name(&georgia), "Georgia");
    assert_eq!(georgia.letter_spacing.0, 0.0);

    app.press("id:set-stacks").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(
        font_name(&app.screen().span_style(prose_sel).unwrap()),
        "\"Georgia\", \"PingFang SC\", serif"
    );
    assert_eq!(
        font_name(&app.screen().span_style(mono_sel).unwrap()),
        "monospace"
    );

    app.press("id:back-to-soft").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(font_name(&app.screen().span_style(prose_sel).unwrap()).contains("Inter"));

    // Lazy font registration runs AT MOST ONCE per runtime even when load_fonts() is also called.
    app.press("id:load-fonts").unwrap();
    app.wait_for("text:Loaded:Inter / JetBrains Mono RegCount:1")
        .unwrap();
    // Pressing load-fonts again still keeps registration count at 1.
    app.press("id:load-fonts").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Loaded:Inter / JetBrains Mono RegCount:1"));

    // A second completely independent headless runtime gets its own fresh per-runtime state
    // (ControlDefaults and FontRegistrationState are NOT process-global!).
    let mut second = Headless::start(desktop_config::<TypographyFixture>(false)).unwrap();
    second.wait_for("id:prose-text").unwrap();
    second.press("id:use-georgia").unwrap();
    second.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(
        font_name(&second.screen().span_style(prose_sel).unwrap()),
        "Georgia",
        "second runtime must not leak first runtime's ControlDefaults::font_stacks"
    );
    second.press("id:load-fonts").unwrap();
    second
        .wait_for("text:Loaded:Inter / JetBrains Mono RegCount:1")
        .unwrap();
}

#[component]
fn ReactiveFitTextFixture() -> impl IntoElement {
    let fit_start_off = signal(false);
    let fit_start_on = signal(true);
    let min_scale = signal(Some(0.25f32));

    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    view()
        .app_class("flex-1 gap-4 bg-background p-4")
        .child(
            design_text()
                .test_id("fit-start-off")
                .app_class("w-[90px] h-[24px] text-[20px] leading-[24px] line-clamp-1")
                .adjusts_font_size_to_fit(fit_start_off)
                .minimum_font_scale(min_scale)
                .child("Long overflow heading that shrinks to fit a tight box"),
        )
        .child(
            design_text()
                .test_id("fit-start-on")
                .app_class("w-[90px] h-[24px] text-[20px] leading-[24px] line-clamp-1")
                .adjusts_font_size_to_fit(fit_start_on)
                .minimum_font_scale(Some(0.35f32))
                .child("Another long overflow heading mounted with fitting on"),
        )
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("toggle-start-off")
                        .on_press(move |_: &()| fit_start_off.set(!fit_start_off.get_untracked()))
                        .child("Toggle off"),
                )
                .child(
                    button()
                        .test_id("toggle-start-on")
                        .on_press(move |_: &()| fit_start_on.set(!fit_start_on.get_untracked()))
                        .child("Toggle on"),
                )
                .child(
                    button()
                        .test_id("raise-min-scale")
                        .on_press(move |_: &()| min_scale.set(Some(0.75)))
                        .child("Min 0.75"),
                ),
        )
}

#[test]
fn typography_text_adjusts_font_size_to_fit_is_reactive_after_mount() {
    let mut app = Headless::start(desktop_config::<ReactiveFitTextFixture>(false)).unwrap();
    app.wait_for("id:fit-start-off").unwrap();

    let off_sel = "text:Long overflow heading that shrinks to fit a tight box";
    let on_sel = "text:Another long overflow heading mounted with fitting on";

    // Mounted with adjusts_font_size_to_fit = false -> stays at full 20pt.
    let initial_off = app.screen().span_style(off_sel).unwrap().font_size.0;
    assert!(
        (initial_off - 20.0).abs() < 0.05,
        "expected unshrunk 20pt when adjusts_font_size_to_fit=false, got {initial_off}"
    );

    // Mounted with adjusts_font_size_to_fit = true -> shrunk below 20pt immediately.
    let initial_on = app.screen().span_style(on_sel).unwrap().font_size.0;
    assert!(
        initial_on < 18.0,
        "expected shrunk font size when adjusts_font_size_to_fit=true, got {initial_on}"
    );

    // Flip false -> true after mount without remounting -> shrinks below 15pt.
    app.press("id:toggle-start-off").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let enabled_off = app.screen().span_style(off_sel).unwrap().font_size.0;
    assert!(
        enabled_off < 15.0,
        "expected font size to shrink after enabling adjusts_font_size_to_fit, got {enabled_off}"
    );

    // Updating minimum_font_scale while enabled updates the rendered size reactively (0.75 * 20 = 15pt).
    app.press("id:raise-min-scale").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let clamped_off = app.screen().span_style(off_sel).unwrap().font_size.0;
    assert!(
        (clamped_off - 15.0).abs() < 0.25,
        "expected font size clamped near 15pt at minimum_font_scale=0.75, got {clamped_off}"
    );

    // Flip true -> false after mount -> restores full 20pt.
    app.press("id:toggle-start-off").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let disabled_again = app.screen().span_style(off_sel).unwrap().font_size.0;
    assert!(
        (disabled_again - 20.0).abs() < 0.05,
        "expected full 20pt after disabling adjusts_font_size_to_fit, got {disabled_again}"
    );

    // Also verify text mounted initially with true can toggle true -> false -> true.
    app.press("id:toggle-start-on").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let restored_on = app.screen().span_style(on_sel).unwrap().font_size.0;
    assert!(
        (restored_on - 20.0).abs() < 0.05,
        "expected full 20pt after disabling initially-enabled fitting, got {restored_on}"
    );

    app.press("id:toggle-start-on").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let reshrunk_on = app.screen().span_style(on_sel).unwrap().font_size.0;
    assert!(
        reshrunk_on < 18.0,
        "expected shrunk font size after re-enabling fitting, got {reshrunk_on}"
    );
}

// ---------------------------------------------------------------------------
// 8. gen-ui custom token preservation (ai-narrative*), reset_theme no-op, & strict validation
// ---------------------------------------------------------------------------

#[component]
fn NarrativeTokensFixture() -> impl IntoElement {
    // Simulate host manifest tokens installed before any apply_theme() call (like gen-ui's nsh.json).
    let host_manifest = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("ai-narrative", "#f3effa")
            .with_light("ai-narrative-foreground", "#3b2f63")
            .with_light("ai-narrative-rule", "#8c7ac2")
            .with_dark("ai-narrative", "#26213a")
            .with_dark("ai-narrative-foreground", "#d9d0f5")
            .with_dark("ai-narrative-rule", "#7a68b8")],
    );
    set_tokens(theme_to_tokens(&host_manifest).unwrap());

    let effect_runs = signal(0u32);
    let trigger_effect = signal(false);
    let invalid_err = signal(String::new());

    // Calling apply_theme() inside an effect must NOT self-trigger via tracked tokens() capture.
    effect(move || {
        if trigger_effect.get() {
            let override_theme = design_theme(
                DesignStyle::Blueprint,
                [DesignTokens::new()
                    .with_light("ai-narrative", "#eef4ff")
                    .with_light("ai-narrative-foreground", "#1d3557")
                    .with_light("ai-narrative-rule", "#457b9d")
                    .with_dark("ai-narrative", "#14213d")
                    .with_dark("ai-narrative-foreground", "#dbeafe")
                    .with_dark("ai-narrative-rule", "#60a5fa")],
            );
            apply_theme(&override_theme).unwrap();
            effect_runs.update(|n| *n += 1);
        }
    });

    let color_summary = move || {
        let t = nsh_base::theme();
        let fmt = |name: &str| {
            t.color(name)
                .map(|c| {
                    format!(
                        "{}/{}",
                        hex_u32(nsh_core::Color::from(c.light).0),
                        hex_u32(nsh_core::Color::from(c.dark).0)
                    )
                })
                .unwrap_or_else(|| "missing".to_owned())
        };
        format!(
            "bg={} fg={} rule={} runs={}",
            fmt("ai-narrative"),
            fmt("ai-narrative-foreground"),
            fmt("ai-narrative-rule"),
            effect_runs.get(),
        )
    };

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("reset-before-apply")
                        .on_press(|_: &()| reset_theme())
                        .child("Reset early"),
                )
                .child(
                    button()
                        .test_id("apply-via-effect")
                        .on_press(move |_: &()| trigger_effect.set(true))
                        .child("Apply override"),
                )
                .child(
                    button()
                        .test_id("apply-invalid")
                        .on_press(move |_: &()| {
                            let bad = design_theme(
                                DesignStyle::Soft,
                                [DesignTokens::new().with_light("primary", "#nothex")],
                            );
                            let res = apply_theme(&bad);
                            invalid_err.set(res.err().unwrap_or_else(|| "ok".to_owned()));
                        })
                        .child("Apply invalid"),
                )
                .child(
                    button()
                        .test_id("reset-after-apply")
                        .on_press(|_: &()| reset_theme())
                        .child("Reset late"),
                ),
        )
        .child(text(color_summary))
        .child(text(move || format!("err={}", invalid_err.get())))
}

#[test]
fn ai_narrative_tokens_survive_apply_and_reset_and_invalid_tokens_are_rejected() {
    // Pure theme_to_tokens unit check: unreadable color/var values must return Err (from_json_lenient parity).
    let bad_theme = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new().with_light("ai-narrative", "#zzzzzz")],
    );
    let err = theme_to_tokens(&bad_theme).expect_err("unreadable token value must fail strictly");
    assert!(
        err.contains("ai-narrative"),
        "expected error to mention ignored token key, got: {err}"
    );

    let mut app = Headless::start(desktop_config::<NarrativeTokensFixture>(false)).unwrap();
    let manifest_line = "bg=#f3effaff/#26213aff fg=#3b2f63ff/#d9d0f5ff rule=#8c7ac2ff/#7a68b8ff";
    let override_line = "bg=#eef4ffff/#14213dff fg=#1d3557ff/#dbeafeff rule=#457b9dff/#60a5faff";

    app.wait_for(&format!("text:{manifest_line} runs=0"))
        .unwrap();

    // 1. reset_theme() BEFORE any apply_theme() must be a no-op and preserve host manifest tokens.
    app.press("id:reset-before-apply").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(
        app.shows(&format!("{manifest_line} runs=0")),
        "reset_theme() before apply_theme() must not clobber host ai-narrative* tokens"
    );

    // 2. apply_theme() inside an effect updates ai-narrative* end-to-end and runs exactly once.
    app.press("id:apply-via-effect").unwrap();
    app.wait_for(&format!("text:{override_line} runs=1"))
        .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(
        app.shows(&format!("{override_line} runs=1")),
        "apply_theme() inside effect must not loop on manifest token capture"
    );

    // 3. Invalid token values fail apply_theme() and leave active tokens untouched.
    app.press("id:apply-invalid").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(
        app.shows(&format!("{override_line} runs=1")),
        "failed apply_theme() must leave active tokens intact"
    );
    assert!(
        !app.shows("err=ok"),
        "invalid token value must be rejected by apply_theme()"
    );
    let err_texts = app.screen().texts();
    assert!(
        err_texts
            .iter()
            .any(|t| t.starts_with("err=") && t.contains("primary")),
        "expected invalid token error referencing `primary`, got texts: {err_texts:?}"
    );

    // 4. reset_theme() AFTER apply_theme() restores the original host manifest ai-narrative* tokens.
    app.press("id:reset-after-apply").unwrap();
    app.wait_for(&format!("text:{manifest_line} runs=1"))
        .unwrap();
}

#[component]
fn ExplicitTextChildrenFixture() -> impl IntoElement {
    let _ = apply_design_theme(
        DesignStyle::Soft,
        [DesignTokens::new().with_light("warning", "#884d08")],
    );
    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            button()
                .test_id("btn-mixed")
                .variant(ButtonVariant::Ghost)
                .child("Plain button label")
                .child(
                    text("Signed out")
                        .test_id("btn-explicit-status")
                        .app_class("text-xs text-warning"),
                ),
        )
        .child(
            badge()
                .badge_test_id("badge-mixed")
                .variant(BadgeVariant::Secondary)
                .child("Plain badge")
                .child(
                    text("Alert text")
                        .test_id("badge-explicit-text")
                        .role(AccessibilityRole::Alert)
                        .app_class("text-destructive"),
                ),
        )
}

#[test]
fn explicit_text_children_keep_test_id_role_and_custom_styles_inside_button_and_badge() {
    let mut app = Headless::start(desktop_config::<ExplicitTextChildrenFixture>(false)).unwrap();
    app.wait_for("id:btn-explicit-status").unwrap();

    // Explicit Text inside Button keeps its own test_id, layout box, font size and custom color,
    // while plain string children still inherit the button's typography.
    assert!(app.screen().layout("id:btn-explicit-status").unwrap().is_some());
    let status = app
        .screen()
        .span_style("id:btn-explicit-status >> text:Signed out")
        .unwrap();
    assert_eq!(status.font_size.0, 12.0);
    assert_eq!(status.color.0, 0x884d_08ff);
    let plain_btn = app.screen().span_style("text:Plain button label").unwrap();
    assert_eq!(plain_btn.font_size.0, 14.0);
    assert_ne!(plain_btn.color, status.color);

    // Explicit Text inside Badge keeps its own test_id, role="alert", and destructive color.
    assert!(app.screen().layout("id:badge-explicit-text").unwrap().is_some());
    let badge_a11y = app
        .screen()
        .accessibility(Some("id:badge-explicit-text"))
        .unwrap()
        .expect("explicit Text inside Badge must retain its accessibility node");
    assert_eq!(badge_a11y.role, Some(AccessibilityRole::Alert));
    let plain_badge = app.screen().span_style("text:Plain badge").unwrap();
    let explicit_badge = app
        .screen()
        .span_style("id:badge-explicit-text >> text:Alert text")
        .unwrap();
    assert_eq!(plain_badge.font_size.0, 12.0);
    assert_ne!(explicit_badge.color, plain_badge.color);
}

//! Headless Rust D2 display-atom verification suite (`nsh-testing` with `default-features = false`,
//! ZERO QuickJS).
//!
//! Covers `Alert` (+ `AlertTitle`, `AlertDescription`, `AlertVariant`, `StatusColors::SeparateText`,
//! `live` accessibility role, and `alert_style()` builder for `gen-ui#64` `Callout`), `Avatar`
//! (`nsh_base::avatar()`, initials fallback, `xs`/`md` sizes, caller size overrides, decorative
//! label, custom fallback slot, image `StatusChange`, `fallback_delay`, and `avatar_style()`),
//! `Kbd` (+ `kbd_style()`), and `Skeleton` (reduced motion pulse toggling, accessibility hiding,
//! layout overrides, and `skeleton_style()`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{Keyframes, MountItem, NodeId};
use nsh_design::{
    ALERT_BOX_CLASS, AVATAR_IMAGE_CLASS, AlertVariant, AvatarSize, AvatarStatus, ControlDefaults,
    DesignStyle, DesignTokens, KBD_BOX_CLASS, KBD_TEXT_CLASS, SKELETON_BASE_CLASS,
    SKELETON_PULSE_CLASS, StatusColors, alert, alert_box, alert_description,
    alert_description_classes, alert_icon_classes, alert_icon_name, alert_style, alert_title,
    alert_title_classes, apply_design_theme, avatar, avatar_box, avatar_fallback_classes,
    avatar_style, button, kbd, kbd_box, kbd_style, kbd_text, reset_control_defaults, reset_theme,
    set_control_defaults, skeleton, skeleton_classes, skeleton_style,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(dark: bool, reduce_motion: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(900.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.reduce_motion = reduce_motion;
    config.environment.color_scheme = if dark {
        nsh_core::platform::ColorScheme::Dark
    } else {
        nsh_core::platform::ColorScheme::Light
    };
    config
}

// ---------------------------------------------------------------------------
// 1. Native module web splitting & pure recipe/builder contracts
// ---------------------------------------------------------------------------

#[test]
fn native_module_web_split_includes_d2_display_atoms() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let part_names: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Alert",
        "AlertTitle",
        "AlertDescription",
        "Avatar",
        "Kbd",
        "Skeleton",
    ] {
        assert!(
            part_names.contains(&expected),
            "missing split part `{expected}` in {part_names:?}"
        );
    }
}

#[test]
fn d2_display_recipes_and_typed_builders_match_contracts() {
    let shared = ControlDefaults::default();
    let separate = ControlDefaults {
        status_colors: Some(StatusColors::SeparateText),
        ..ControlDefaults::default()
    };

    // Alert icons, tone colors, and separate-text overrides.
    assert_eq!(alert_box(), ALERT_BOX_CLASS);
    assert_eq!(alert_icon_name(AlertVariant::Default), "info");
    assert_eq!(alert_icon_name(AlertVariant::Destructive), "circle-alert");
    assert_eq!(alert_icon_name(AlertVariant::Success), "circle-check");
    assert_eq!(alert_icon_name(AlertVariant::Warning), "triangle-alert");

    assert_eq!(
        alert_icon_classes(AlertVariant::Default, &shared),
        "mt-0.5 text-card-foreground"
    );
    assert_eq!(
        alert_icon_classes(AlertVariant::Destructive, &shared),
        "mt-0.5 text-destructive"
    );
    assert_eq!(
        alert_icon_classes(AlertVariant::Destructive, &separate),
        "mt-0.5 text-danger-text"
    );
    assert_eq!(
        alert_icon_classes(AlertVariant::Success, &separate),
        "mt-0.5 text-success-text"
    );
    assert_eq!(
        alert_icon_classes(AlertVariant::Warning, &separate),
        "mt-0.5 text-warning-text"
    );

    assert_eq!(
        alert_title_classes(AlertVariant::Default, &separate),
        "text-sm font-medium text-card-foreground"
    );
    assert_eq!(
        alert_title_classes(AlertVariant::Destructive, &shared),
        "text-sm font-medium text-destructive"
    );
    assert_eq!(
        alert_title_classes(AlertVariant::Destructive, &separate),
        "text-sm font-medium text-danger-text"
    );
    assert_eq!(
        alert_description_classes(AlertVariant::Default, &separate),
        "text-sm text-muted-foreground"
    );
    assert_eq!(
        alert_description_classes(AlertVariant::Success, &separate),
        "text-sm text-muted-foreground"
    );
    assert_eq!(
        alert_description_classes(AlertVariant::Warning, &separate),
        "text-sm text-muted-foreground"
    );
    assert_eq!(
        alert_description_classes(AlertVariant::Destructive, &shared),
        "text-sm text-destructive/90"
    );
    assert_eq!(
        alert_description_classes(AlertVariant::Destructive, &separate),
        "text-sm text-danger-text/90"
    );

    let callout = alert_style().variant(AlertVariant::Warning);
    assert_eq!(callout.icon_name(), "triangle-alert");
    assert_eq!(callout.class(), ALERT_BOX_CLASS);
    assert_eq!(callout.box_class(), ALERT_BOX_CLASS);
    assert_eq!(callout.icon_class_with(&shared), "mt-0.5 text-warning");
    assert_eq!(
        callout.icon_class_with(&separate),
        "mt-0.5 text-warning-text"
    );
    assert_eq!(
        callout.title_class_with(&separate),
        "text-sm font-medium text-warning-text"
    );
    assert_eq!(
        callout.description_class_with(&separate),
        "text-sm text-muted-foreground"
    );

    // Avatar recipes & builder.
    assert_eq!(
        avatar_box(AvatarSize::Md),
        "size-8 shrink-0 overflow-hidden rounded-full"
    );
    assert_eq!(
        avatar_box(AvatarSize::Xs),
        "size-5 shrink-0 overflow-hidden rounded-full"
    );
    assert!(avatar_fallback_classes(AvatarSize::Md).contains("text-xs"));
    assert!(avatar_fallback_classes(AvatarSize::Xs).contains("text-[10px]"));
    assert_eq!(avatar_style().size(AvatarSize::Xs).class(), avatar_box(AvatarSize::Xs));
    assert_eq!(avatar_style().image_class(), AVATAR_IMAGE_CLASS);

    // Kbd recipes & builder.
    assert_eq!(kbd_box(), KBD_BOX_CLASS);
    assert_eq!(kbd_text(), KBD_TEXT_CLASS);
    assert_eq!(kbd_style().class(), KBD_BOX_CLASS);
    assert_eq!(kbd_style().text_class(), KBD_TEXT_CLASS);

    // Skeleton recipes & builder (safe outside an engine).
    assert_eq!(skeleton_classes(false), SKELETON_PULSE_CLASS);
    assert_eq!(skeleton_classes(true), SKELETON_BASE_CLASS);
    assert!(skeleton_classes(false).contains("animate-pulse"));
    assert!(!skeleton_classes(true).contains("animate-pulse"));
    assert_eq!(skeleton_style().class_for(true), SKELETON_BASE_CLASS);
    assert_eq!(skeleton_style().class(), SKELETON_PULSE_CLASS);
}

// ---------------------------------------------------------------------------
// 2. Alert: 4 tones, separate-text, live role, layout override, Callout builder
// ---------------------------------------------------------------------------

#[component]
fn AlertFixture() -> impl IntoElement {
    let host_status_layer = DesignTokens::new()
        .with_light("success-text", "#1b5e20")
        .with_light("warning-text", "#7a3b00")
        .with_light("danger-text", "#8e1120");
    let _ = apply_design_theme(DesignStyle::Soft, [host_status_layer]);

    let live = signal(false);
    let reactive_tone = signal(AlertVariant::Warning);
    let callout_ref = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("use-separate")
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
                        .test_id("use-shared")
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Shared"),
                )
                .child(
                    button()
                        .test_id("toggle-live")
                        .on_press(move |_: &()| live.set(!live.get_untracked()))
                        .child("Toggle live"),
                )
                .child(
                    button()
                        .test_id("flip-tone")
                        .on_press(move |_: &()| {
                            let next = match reactive_tone.get_untracked() {
                                AlertVariant::Warning => AlertVariant::Destructive,
                                _ => AlertVariant::Warning,
                            };
                            reactive_tone.set(next);
                        })
                        .child("Flip tone"),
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
                ),
        )
        .child(
            alert()
                .test_id("alert-default")
                .child(alert_title().child("Standing note"))
                .child(alert_description().child("Default details")),
        )
        .child(
            alert()
                .test_id("alert-destructive")
                .variant(AlertVariant::Destructive)
                .live(true)
                .child(alert_title().child("Build failed"))
                .child(alert_description().child("Compilation aborted")),
        )
        .child(
            alert()
                .test_id("alert-success")
                .variant(AlertVariant::Success)
                .icon("sparkles")
                .app_class("w-[320px]")
                .child(alert_title().child("Deploy ready"))
                .child(alert_description().child("All checks passed")),
        )
        .child(
            alert()
                .test_id("alert-reactive")
                .variant(reactive_tone)
                .live(live)
                .child(alert_title().child("Reactive heading"))
                .child(alert_description().child("Reactive body")),
        )
        // Host-owned view for gen-ui#64 Callout: zero wrapper, owns test_id + element_ref + role
        .child(
            alert_style()
                .variant(AlertVariant::Warning)
                .apply(
                    view()
                        .test_id("gen-ui-callout")
                        .element_ref(&callout_ref)
                        .role(AccessibilityRole::Region)
                        .label("AI Callout")
                        .child(text("Costs grew 9%.")),
                ),
        )
}

#[test]
fn alert_status_tones_separate_text_live_a11y_and_callout_builder() {
    let mut app = Headless::start(desktop_config::<AlertFixture>(false, false)).unwrap();
    app.wait_for("id:alert-default").unwrap();

    // Non-live alert has no role; live alert has role="alert".
    let default_a11y = app
        .screen()
        .accessibility(Some("id:alert-default"))
        .unwrap()
        .unwrap();
    assert_eq!(default_a11y.role, None);

    let live_a11y = app
        .screen()
        .accessibility(Some("id:alert-destructive"))
        .unwrap()
        .unwrap();
    assert_eq!(live_a11y.role, Some(AccessibilityRole::Alert));

    // Reactive `live` toggles role="alert" on and off cleanly.
    let reactive_before = app
        .screen()
        .accessibility(Some("id:alert-reactive"))
        .unwrap()
        .unwrap();
    assert_eq!(reactive_before.role, None);
    app.press("id:toggle-live").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    let reactive_after = app
        .screen()
        .accessibility(Some("id:alert-reactive"))
        .unwrap()
        .unwrap();
    assert_eq!(reactive_after.role, Some(AccessibilityRole::Alert));
    app.press("id:toggle-live").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:alert-reactive"))
            .unwrap()
            .unwrap()
            .role,
        None
    );

    // Caller layout override (`w-[320px]`) wins while Alert's `bg-card` surface stays intact.
    assert_eq!(
        app.screen()
            .layout("id:alert-success")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0,
        320.0
    );
    assert_eq!(
        app.screen()
            .view_style("id:alert-success")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xffff_ffff) // Soft light card
    );

    // Initial shared status colors: Soft light destructive = #a82938, success = #0f6953, warning = #884d08.
    let default_title_color = app.screen().span_style("text:Standing note").unwrap().color.0;
    let default_desc_color = app.screen().span_style("text:Default details").unwrap().color.0;
    let dest_title_shared = app.screen().span_style("text:Build failed").unwrap().color.0;
    let dest_desc_shared = app
        .screen()
        .span_style("text:Compilation aborted")
        .unwrap()
        .color
        .0;
    let success_title_shared = app.screen().span_style("text:Deploy ready").unwrap().color.0;
    let success_desc_shared = app
        .screen()
        .span_style("text:All checks passed")
        .unwrap()
        .color
        .0;
    let reactive_title_warn = app
        .screen()
        .span_style("text:Reactive heading")
        .unwrap()
        .color
        .0;
    let reactive_desc_warn = app.screen().span_style("text:Reactive body").unwrap().color.0;

    assert_eq!(default_title_color, 0x1f1f_1fff); // card-foreground
    assert_eq!(default_desc_color, 0x5c5c_5cff); // muted-foreground
    assert_eq!(dest_title_shared, 0xa829_38ff); // destructive
    assert_ne!(dest_desc_shared, default_desc_color); // destructive/90 follows alert ink
    assert_eq!(success_title_shared, 0x0f69_53ff); // success
    assert_eq!(success_desc_shared, default_desc_color); // non-destructive stays muted
    assert_eq!(reactive_title_warn, 0x884d_08ff); // warning
    assert_eq!(reactive_desc_warn, default_desc_color);

    // Switch host defaults to `statusColors: "separate-text"` — tones update reactively.
    app.press("id:use-separate").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen().span_style("text:Standing note").unwrap().color.0,
        default_title_color
    );
    assert_eq!(
        app.screen().span_style("text:Build failed").unwrap().color.0,
        0x8e11_20ff // danger-text
    );
    let dest_desc_separate = app
        .screen()
        .span_style("text:Compilation aborted")
        .unwrap()
        .color
        .0;
    assert_ne!(dest_desc_separate, dest_desc_shared);
    assert_eq!(
        app.screen().span_style("text:Deploy ready").unwrap().color.0,
        0x1b5e_20ff // success-text
    );
    assert_eq!(
        app.screen()
            .span_style("text:All checks passed")
            .unwrap()
            .color
            .0,
        default_desc_color
    );
    assert_eq!(
        app.screen()
            .span_style("text:Reactive heading")
            .unwrap()
            .color
            .0,
        0x7a3b_00ff // warning-text
    );

    // Flipping variant on mounted Alert updates inherited AlertTitle & AlertDescription reactively.
    app.press("id:flip-tone").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen()
            .span_style("text:Reactive heading")
            .unwrap()
            .color
            .0,
        0x8e11_20ff
    );
    assert_eq!(
        app.screen().span_style("text:Reactive body").unwrap().color.0,
        dest_desc_separate
    );

    // Resetting defaults restores shared tones.
    app.press("id:use-shared").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen().span_style("text:Build failed").unwrap().color.0,
        dest_title_shared
    );
    assert_eq!(
        app.screen().span_style("text:Deploy ready").unwrap().color.0,
        success_title_shared
    );

    // Host-owned `alert_style().apply(...)` keeps its own role & label with identical Alert bg-card fill.
    let callout_a11y = app
        .screen()
        .accessibility(Some("id:gen-ui-callout"))
        .unwrap()
        .unwrap();
    assert_eq!(callout_a11y.role, Some(AccessibilityRole::Region));
    assert_eq!(callout_a11y.label.as_deref(), Some("AI Callout"));
    assert_eq!(
        app.screen()
            .view_style("id:gen-ui-callout")
            .unwrap()
            .unwrap()
            .background_color,
        app.screen()
            .view_style("id:alert-default")
            .unwrap()
            .unwrap()
            .background_color
    );

    // Live theme switch updates both Alert and host-owned Callout together.
    app.press("id:to-blueprint").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen()
            .view_style("id:gen-ui-callout")
            .unwrap()
            .unwrap()
            .background_color,
        app.screen()
            .view_style("id:alert-default")
            .unwrap()
            .unwrap()
            .background_color
    );
    app.press("id:to-manifest").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
}

// ---------------------------------------------------------------------------
// 3. Avatar: initials fallback, sizes, overrides, a11y, custom fallback, image
// ---------------------------------------------------------------------------

#[component]
fn AvatarFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let last_status = signal(SharedString::from("none"));

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(avatar().test_id("avatar-md").name("Ada Lovelace"))
        .child(
            avatar()
                .test_id("avatar-xs")
                .name("huacnlee")
                .size(AvatarSize::Xs),
        )
        .child(avatar().test_id("avatar-cjk").name("王小明"))
        .child(
            avatar()
                .test_id("avatar-override")
                .name("Grace Hopper")
                .app_class("size-12"),
        )
        .child(
            avatar()
                .test_id("avatar-labeled")
                .name("Alan Turing")
                .accessibility_label("Team lead"),
        )
        .child(
            avatar()
                .test_id("avatar-decorative")
                .name("Decorative Person")
                .accessibility_label(""),
        )
        .child(
            avatar()
                .test_id("avatar-custom-fallback")
                .name("Fallback User")
                .fallback(text("?")),
        )
        .child(
            avatar()
                .test_id("avatar-loading")
                .name("Loading User")
                .src("https://example.invalid/loading-avatar.png"),
        )
        .child(
            avatar()
                .test_id("avatar-delayed")
                .name("Slow User")
                .src("https://example.invalid/slow-avatar.png")
                .fallback_delay(f64::INFINITY)
                .on_status_change(move |status: &AvatarStatus| {
                    last_status.set(SharedString::from(format!("{status:?}")));
                }),
        )
        .child(
            avatar_style()
                .size(AvatarSize::Xs)
                .apply(view().test_id("avatar-style-host")),
        )
        .child(text(move || format!("AvatarStatus:{}", last_status.get())))
}

#[test]
fn avatar_initials_fallback_sizes_accessibility_and_image_status() {
    let mut app = Headless::start(desktop_config::<AvatarFixture>(false, false)).unwrap();
    app.wait_for("id:avatar-md").unwrap();

    // Default `md` size is 32x32 (`size-8`) with `text-xs` (12 pt) initials `"AL"`.
    let md_bounds = app.screen().layout("id:avatar-md").unwrap().unwrap().bounds;
    assert_eq!(md_bounds.size.width.0, 32.0);
    assert_eq!(md_bounds.size.height.0, 32.0);
    assert!(app.shows("AL"));
    assert_eq!(app.screen().span_style("text:AL").unwrap().font_size.0, 12.0);
    let md_a11y = app
        .screen()
        .accessibility(Some("id:avatar-md"))
        .unwrap()
        .unwrap();
    assert_eq!(md_a11y.role, Some(AccessibilityRole::Image));
    assert_eq!(md_a11y.label.as_deref(), Some("Ada Lovelace"));

    // `xs` size is 20x20 (`size-5`) with `text-[10px]` (10 pt) initials `"HU"`.
    let xs_bounds = app.screen().layout("id:avatar-xs").unwrap().unwrap().bounds;
    assert_eq!(xs_bounds.size.width.0, 20.0);
    assert_eq!(xs_bounds.size.height.0, 20.0);
    assert!(app.shows("HU"));
    assert_eq!(app.screen().span_style("text:HU").unwrap().font_size.0, 10.0);

    // Non-cased script uses first character (`"王"`).
    assert!(app.shows("王"));

    // Caller `class="size-12"` overrides default `size-8` to 48x48.
    let override_bounds = app
        .screen()
        .layout("id:avatar-override")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(override_bounds.size.width.0, 48.0);
    assert_eq!(override_bounds.size.height.0, 48.0);

    // Explicit `accessibility_label` overrides `name`.
    let labeled_a11y = app
        .screen()
        .accessibility(Some("id:avatar-labeled"))
        .unwrap()
        .unwrap();
    assert_eq!(labeled_a11y.label.as_deref(), Some("Team lead"));

    // Empty `accessibility_label` makes the avatar decorative (hidden from accessibility tree).
    let root_a11y = app.screen().accessibility(None).unwrap().unwrap();
    let has_label = |needle: &str| {
        let mut stack = vec![&root_a11y];
        while let Some(node) = stack.pop() {
            if node.label.as_deref() == Some(needle) || node.name == needle {
                return true;
            }
            stack.extend(node.children.iter());
        }
        false
    };
    assert!(has_label("Ada Lovelace"));
    assert!(has_label("Team lead"));
    assert!(!has_label("Decorative Person"));

    // Custom fallback slot renders instead of initials `"FU"`.
    assert!(app.shows("?"));
    assert!(!app.shows("FU"));

    // Default `fallback_delay = 0` shows `"LU"` immediately while image loads.
    assert!(app.shows("LU"));

    // `fallback_delay = INFINITY` suppresses `"SU"` while loading, then reveals `"SU"` and emits
    // `AvatarStatus::Error` immediately once the image fails to load.
    app.wait_for("text:AvatarStatus:Loading").unwrap();
    assert!(!app.shows("SU"));
    app.fail_images("https://example.invalid/slow-avatar.png")
        .unwrap();
    app.wait_for("text:AvatarStatus:Error").unwrap();
    app.wait_for("text:SU").unwrap();

    // Typed `avatar_style().size(AvatarSize::Xs).apply(...)` sizes host element to 20x20.
    let style_bounds = app
        .screen()
        .layout("id:avatar-style-host")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(style_bounds.size.width.0, 20.0);
    assert_eq!(style_bounds.size.height.0, 20.0);
}

// ---------------------------------------------------------------------------
// 4. Kbd: keycap layout, typography, reactivity, layout override, builder
// ---------------------------------------------------------------------------

#[component]
fn KbdFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let shortcut = signal(SharedString::from("⌘K"));

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            button()
                .test_id("swap-shortcut")
                .on_press(move |_: &()| shortcut.set(SharedString::from("Ctrl+Shift+P")))
                .child("Swap"),
        )
        .child(kbd().test_id("kbd-short").child("K"))
        .child(kbd().test_id("kbd-reactive").child(text(shortcut)))
        .child(
            view()
                .test_id("kbd-row")
                .app_class("h-8 flex-row items-center justify-between")
                .child(text("Command"))
                .child(kbd().test_id("kbd-centered").child("⇧P")),
        )
        .child(
            kbd()
                .test_id("kbd-override")
                .app_class("w-[80px]")
                .child("Enter"),
        )
        .child(
            kbd_style().apply(
                view()
                    .test_id("kbd-style-host")
                    .child(text("Esc").app_class(kbd_style().text_class())),
            ),
        )
}

#[test]
fn kbd_layout_typography_reactivity_and_builder() {
    let mut app = Headless::start(desktop_config::<KbdFixture>(false, false)).unwrap();
    app.wait_for("id:kbd-short").unwrap();

    // `h-5` (20 pt) and `min-w-5` (>= 20 pt), compact in `flex-col`, `bg-muted` (#f0f0f0ff), `text-xs` (12 pt), `text-muted-foreground` (#5c5c5cff).
    let short_bounds = app.screen().layout("id:kbd-short").unwrap().unwrap().bounds;
    assert_eq!(short_bounds.size.height.0, 20.0);
    assert!(short_bounds.size.width.0 >= 20.0);
    assert!(short_bounds.size.width.0 < 200.0);
    let row_bounds = app.screen().layout("id:kbd-row").unwrap().unwrap().bounds;
    assert_eq!(row_bounds.size.height.0, 32.0);
    let centered_bounds = app
        .screen()
        .layout("id:kbd-centered")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(centered_bounds.origin.y.0 - row_bounds.origin.y.0, 6.0);
    assert_eq!(
        app.screen()
            .view_style("id:kbd-short")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );
    let key_span = app.screen().span_style("text:⌘K").unwrap();
    assert_eq!(key_span.font_size.0, 12.0);
    assert_eq!(key_span.color.0, 0x5c5c_5cff);

    // Reactive child update swaps shortcut text cleanly.
    app.press("id:swap-shortcut").unwrap();
    app.wait_for("text:Ctrl+Shift+P").unwrap();

    // Caller override (`w-[80px]`) wins while keeping `h-5` and `bg-muted`.
    let override_bounds = app
        .screen()
        .layout("id:kbd-override")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(override_bounds.size.width.0, 80.0);
    assert_eq!(override_bounds.size.height.0, 20.0);
    assert_eq!(
        app.screen()
            .view_style("id:kbd-override")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );

    // Typed `kbd_style()` matches native `Kbd` fill and height.
    let host_bounds = app
        .screen()
        .layout("id:kbd-style-host")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(host_bounds.size.height.0, 20.0);
    assert_eq!(
        app.screen()
            .view_style("id:kbd-style-host")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );
}

// ---------------------------------------------------------------------------
// 5. Skeleton: reduced motion pulse, accessibility hiding, layout override
// ---------------------------------------------------------------------------

#[component]
fn SkeletonFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(skeleton().test_id("sk-default"))
        .child(skeleton().test_id("sk-custom").app_class("h-10 w-32"))
        .child(
            skeleton_style()
                .apply(
                    view()
                        .test_id("sk-style-host")
                        .accessibility_elements_hidden(true),
                )
                .w(px(96.0)),
        )
        .child(text(move || format!("Reduced:{}", reduce_motion())))
}

struct ObservedSkeletons {
    app: Headless,
    ids: Arc<Mutex<HashMap<NodeId, String>>>,
    anims: Arc<Mutex<HashMap<NodeId, Option<Keyframes>>>>,
    hidden: Arc<Mutex<HashMap<NodeId, bool>>>,
}

fn observe_skeletons(reduce_motion: bool) -> ObservedSkeletons {
    let ids = Arc::new(Mutex::new(HashMap::<NodeId, String>::new()));
    let anims = Arc::new(Mutex::new(HashMap::<NodeId, Option<Keyframes>>::new()));
    let hidden = Arc::new(Mutex::new(HashMap::<NodeId, bool>::new()));

    let mut app = Headless::start(desktop_config::<SkeletonFixture>(false, reduce_motion)).unwrap();
    let ids_obs = Arc::clone(&ids);
    let anims_obs = Arc::clone(&anims);
    let hidden_obs = Arc::clone(&hidden);
    app.observe(move |_step, batch| {
        let mut ids = ids_obs.lock().unwrap();
        let mut anims = anims_obs.lock().unwrap();
        let mut hidden = hidden_obs.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewProps { id, props } => {
                    if let Some(tid) = &props.test_id {
                        ids.insert(*id, tid.to_string());
                    }
                    hidden.insert(*id, props.accessibility.hidden);
                }
                MountItem::ViewStyle { id, style } => {
                    anims.insert(*id, style.animation.map(|a| a.keyframes));
                }
                _ => {}
            }
        }
    });
    app.wait_for("id:sk-default").unwrap();
    ObservedSkeletons {
        app,
        ids,
        anims,
        hidden,
    }
}

#[test]
fn skeleton_respects_reduced_motion_and_hides_from_accessibility() {
    let find_id = |ids: &HashMap<NodeId, String>, name: &str| -> NodeId {
        *ids.iter()
            .find_map(|(node, tid)| (tid == name).then_some(node))
            .unwrap_or_else(|| panic!("missing node for test_id `{name}`"))
    };

    // 1) Normal motion (`reduce_motion = false`): pulsing `Keyframes::Pulse` animation is mounted.
    let pulsing = observe_skeletons(false);
    assert!(pulsing.app.shows("Reduced:false"));

    // Default height `h-4` (16 pt) and `bg-accent` (#f0f0f0ff Soft light), custom override `40 x 128`.
    assert_eq!(
        pulsing
            .app
            .screen()
            .layout("id:sk-default")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        16.0
    );
    assert_eq!(
        pulsing
            .app
            .screen()
            .view_style("id:sk-default")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );
    let custom_bounds = pulsing
        .app
        .screen()
        .layout("id:sk-custom")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(custom_bounds.size.width.0, 128.0);
    assert_eq!(custom_bounds.size.height.0, 40.0);

    // Typed `skeleton_style().apply(...)` matches `h-4` and `bg-accent`.
    let host_bounds = pulsing
        .app
        .screen()
        .layout("id:sk-style-host")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(host_bounds.size.width.0, 96.0);
    assert_eq!(host_bounds.size.height.0, 16.0);
    assert_eq!(
        pulsing
            .app
            .screen()
            .view_style("id:sk-style-host")
            .unwrap()
            .unwrap()
            .background_color,
        Some(0xf0f0_f0ff)
    );

    // Hidden from assistive technologies (`accessibilityElementsHidden`) and pulsing under normal motion.
    {
        let ids = pulsing.ids.lock().unwrap();
        let anims = pulsing.anims.lock().unwrap();
        let hidden = pulsing.hidden.lock().unwrap();
        let sk_default = find_id(&ids, "sk-default");
        let sk_custom = find_id(&ids, "sk-custom");
        let sk_host = find_id(&ids, "sk-style-host");
        assert_eq!(hidden.get(&sk_default), Some(&true));
        assert_eq!(hidden.get(&sk_custom), Some(&true));
        assert_eq!(anims.get(&sk_default), Some(&Some(Keyframes::Pulse)));
        assert_eq!(anims.get(&sk_custom), Some(&Some(Keyframes::Pulse)));
        assert_eq!(anims.get(&sk_host), Some(&Some(Keyframes::Pulse)));
    }
    let a11y_tree = pulsing.app.screen().accessibility(None).unwrap().unwrap();
    assert!(
        a11y_tree.children.is_empty(),
        "skeletons must stay hidden from screen readers, found {:?}",
        a11y_tree.children
    );

    // 2) Reduced motion (`reduce_motion = true`): still block, zero pulse animation.
    let still = observe_skeletons(true);
    assert!(still.app.shows("Reduced:true"));
    {
        let ids = still.ids.lock().unwrap();
        let anims = still.anims.lock().unwrap();
        let hidden = still.hidden.lock().unwrap();
        let sk_default = find_id(&ids, "sk-default");
        let sk_custom = find_id(&ids, "sk-custom");
        let sk_host = find_id(&ids, "sk-style-host");
        assert_eq!(hidden.get(&sk_default), Some(&true));
        assert_eq!(anims.get(&sk_default), Some(&None));
        assert_eq!(anims.get(&sk_custom), Some(&None));
        assert_eq!(anims.get(&sk_host), Some(&None));
    }
}

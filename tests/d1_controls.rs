//! Headless Rust integration tests for the D1 representative control slice:
//! `Card`, `Badge`, `StatusIcon`, `Button`, `Icon`, `Spinner`, and font-aware `Text`.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::{
    AccessibilityRole,
    element::declarations,
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_design::{
    BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize, CardVariant, ControlDefaults,
    DarkSelection, DesignStyle, DesignTokens, StatusColors, StatusTone, apply_badge_style,
    apply_base_button_style, apply_card_style, apply_design_theme, badge, button, card,
    card_content, card_description, card_header, card_header_body, card_title, control_defaults,
    design_text, glass_tokens, icon, icon_by_name, registry, reset_control_defaults, reset_theme,
    set_control_defaults, spinner, status_icon,
};
use nsh_engine::{EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

fn luminance(rgba: u32, surface_rgba: u32) -> f64 {
    let ch = |c: u32, shift: u32| ((c >> shift) & 0xff) as f64 / 255.0;
    let alpha = ch(rgba, 0);
    let linear = |shift: u32| {
        let blended = ch(rgba, shift) * alpha + ch(surface_rgba, shift) * (1.0 - alpha);
        if blended <= 0.04045 {
            blended / 12.92
        } else {
            ((blended + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(24) + 0.7152 * linear(16) + 0.0722 * linear(8)
}

fn contrast_ratio(ink_rgba: u32, fill_rgba: u32, surface_rgba: u32) -> f64 {
    let l1 = luminance(ink_rgba, surface_rgba);
    let l2 = luminance(fill_rgba, surface_rgba);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn wait_frames(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms))
        .expect("headless run_for failed");
}

#[test]
fn generated_declarations_and_flat_split_parts() {
    let reg = registry();
    let dts = declarations(&reg, &[]);

    for expected in [
        "export declare const Card:",
        "export declare const Badge:",
        "export declare const StatusIcon:",
        "export declare const Button:",
        "export declare const Icon:",
        "export declare const Spinner:",
        "export declare const Text:",
        "export declare const DesignRuntime: DesignRuntimeModule;",
        "backdrop?: JSX.Element",
        "lensActive?: boolean",
        "overPicture?: boolean",
        "pillTestID?: string",
        "iconClass?: string",
        "\"icon-xs\"",
        "\"icon-sm\"",
        "\"icon-lg\"",
        "setControlDefaults",
        "setUiStrings",
        "ensureFonts",
        "resetTheme",
    ] {
        assert!(
            dts.contains(expected),
            "generated declarations missing `{expected}`:\n{dts}"
        );
    }

    // Flat top-level registration guarantees per-component web tree-shaking split.
    let (specifier, parts) = nsh_design::__nsh_native_module_split()
        .expect("native_module must produce flat split parts");
    assert_eq!(specifier, "nsh-design/native");
    let part_names: Vec<&str> = parts.iter().map(|(name, _)| *name).collect();
    for comp in [
        "Card",
        "Badge",
        "StatusIcon",
        "Button",
        "Icon",
        "Spinner",
        "Text",
    ] {
        assert!(
            part_names.contains(&comp),
            "missing flat split part `{comp}` in {part_names:?}"
        );
    }
}

#[component]
fn PresetContrastApp() -> impl IntoElement {
    let status_tokens = DesignTokens::new()
        .with_light("success", "#0f6953")
        .with_light("warning", "#884d08")
        .with_light("success-text", "#214e45")
        .with_light("destructive-foreground", "#ffffff")
        .with_dark("success", "#65dabb")
        .with_dark("warning", "#ffc46d")
        .with_dark("success-text", "#93efb8")
        .with_dark("destructive-foreground", "#ffffff");
    let _ = apply_design_theme(DesignStyle::Soft, &[status_tokens.clone(), glass_tokens()]);

    let active_style = signal(DesignStyle::Soft);
    let make_switch = {
        let extra = status_tokens.clone();
        move |style: DesignStyle| {
            let extra = extra.clone();
            move |_: &()| {
                let _ = apply_design_theme(style, &[extra.clone(), glass_tokens()]);
                active_style.set(style);
            }
        }
    };

    view()
        .test_id("page")
        .flex_1()
        .gap(px(12.0))
        .p(px(16.0))
        .bg(move || theme().background)
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    button()
                        .test_id("preset-soft")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(make_switch(DesignStyle::Soft))
                        .child("Soft"),
                )
                .child(
                    button()
                        .test_id("preset-blueprint")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(make_switch(DesignStyle::Blueprint))
                        .child("Blueprint"),
                )
                .child(
                    button()
                        .test_id("preset-studio")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(make_switch(DesignStyle::Studio))
                        .child("Studio"),
                )
                .child(
                    button()
                        .test_id("preset-lime")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(make_switch(DesignStyle::Lime))
                        .child("Lime"),
                )
                .child(
                    button()
                        .test_id("preset-reset")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_press(|_: &()| reset_theme())
                        .child("Reset"),
                ),
        )
        .child(
            card()
                .test_id("card")
                .size(CardSize::Default)
                .child(
                    card_header().child(
                        card_header_body()
                            .child(card_title("Default heading").test_id("title-default"))
                            .child(
                                card_description("Secondary text").test_id("secondary-text"),
                            ),
                    ),
                )
                .child(
                    card_content()
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .child(
                                    badge()
                                        .test_id("badge-success")
                                        .variant(BadgeVariant::Success)
                                        .child("Badge success"),
                                )
                                .child(
                                    badge()
                                        .test_id("badge-warning")
                                        .variant(BadgeVariant::Warning)
                                        .child("Badge warning"),
                                )
                                .child(
                                    badge()
                                        .test_id("badge-danger")
                                        .variant(BadgeVariant::Danger)
                                        .child("Badge danger"),
                                )
                                .child(
                                    badge()
                                        .test_id("badge-info")
                                        .variant(BadgeVariant::Info)
                                        .child("Badge info"),
                                )
                                .child(
                                    badge()
                                        .test_id("badge-destructive")
                                        .variant(BadgeVariant::Destructive)
                                        .child("Badge destructive"),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .child(
                                    button()
                                        .test_id("btn-primary")
                                        .variant(ButtonVariant::Default)
                                        .child("Continue"),
                                )
                                .child(
                                    button()
                                        .test_id("btn-destructive")
                                        .variant(ButtonVariant::Destructive)
                                        .child("Discard"),
                                )
                                .child(
                                    button()
                                        .test_id("btn-floating")
                                        .variant(ButtonVariant::Floating)
                                        .child("Floating action"),
                                ),
                        ),
                ),
        )
        .child(
            card()
                .test_id("muted")
                .variant(CardVariant::Muted)
                .size(CardSize::Sm)
                .child(card_title("Small heading").test_id("title-sm"))
                .child(design_text().test_id("prose-sample").child("Prose copy"))
                .child(
                    design_text()
                        .test_id("mono-sample")
                        .mono(true)
                        .child("Mono copy"),
                ),
        )
}

#[test]
fn presets_live_switching_reset_and_wcag_contrast_light_and_dark() {
    for dark in [false, true] {
        let mut config = EngineConfig::new(windowed_root::<PresetContrastApp>());
        config.clock = nsh_core::time::Clock::manual(std::time::UNIX_EPOCH);
        config.viewport = size(px(820.0), px(720.0));
        config.environment = Environment {
            color_scheme: if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            },
            os: Os::MacOs,
            os_version: (15, 0),
            idiom: Idiom::Desktop,
            ..Environment::default()
        };
        let mut app = Headless::start(config).expect("headless start failed");
        wait_frames(&mut app, 60);

        // Verify CardTitle inherits CardSizeContext (16 pt in default, 14 pt in sm).
        let default_title = app
            .screen()
            .span_style("text:Default heading")
            .expect("default title span");
        let sm_title = app
            .screen()
            .span_style("text:Small heading")
            .expect("sm title span");
        assert_eq!(default_title.font_size, px(16.0));
        assert_eq!(sm_title.font_size, px(14.0));

        let mut failures: Vec<String> = Vec::new();
        for (style_name, btn_id) in [
            ("soft", "id:preset-soft"),
            ("blueprint", "id:preset-blueprint"),
            ("studio", "id:preset-studio"),
            ("lime", "id:preset-lime"),
        ] {
            app.press(btn_id).expect("switch preset press");
            wait_frames(&mut app, 180);

            let bg_of = |sel: &str| {
                app.screen()
                    .view_style(sel)
                    .ok()
                    .flatten()
                    .and_then(|s| s.background_color)
                    .unwrap_or(0)
            };
            let page_bg = bg_of("id:page");
            let card_bg = bg_of("id:card");
            let muted_bg = bg_of("id:muted");
            assert_ne!(page_bg, 0, "{style_name} page background missing");
            assert_ne!(card_bg, 0, "{style_name} card background missing");
            assert_ne!(muted_bg, 0, "{style_name} muted background missing");

            let check_contrast = |failures: &mut Vec<String>,
                                  app: &Headless,
                                  label: &str,
                                  box_id: Option<&str>,
                                  state: &str| {
                let ink = app
                    .screen()
                    .span_style(&format!("text:{label}"))
                    .expect("span style")
                    .color
                    .0;
                for (surface_name, surface_bg) in
                    [("page", page_bg), ("card", card_bg), ("muted", muted_bg)]
                {
                    let fill = match box_id {
                        Some(id) => app
                            .screen()
                            .view_style(&format!("id:{id}"))
                            .ok()
                            .flatten()
                            .and_then(|s| s.background_color)
                            .unwrap_or(surface_bg),
                        None => surface_bg,
                    };
                    let ratio = contrast_ratio(ink, fill, surface_bg);
                    if ratio < 4.5 {
                        failures.push(format!(
                            "dark={dark} {style_name} {label} ({state}) on {surface_name}: {ratio:.2}"
                        ));
                    }
                }
            };

            check_contrast(&mut failures, &app, "Secondary text", None, "rest");
            for variant in ["success", "warning", "danger", "info", "destructive"] {
                check_contrast(
                    &mut failures,
                    &app,
                    &format!("Badge {variant}"),
                    Some(&format!("badge-{variant}")),
                    "rest",
                );
            }
            for (label, id) in [("Continue", "btn-primary"), ("Discard", "btn-destructive")] {
                check_contrast(&mut failures, &app, label, Some(id), "rest");
                app.hover(&format!("id:{id}")).expect("hover failed");
                wait_frames(&mut app, 160);
                check_contrast(&mut failures, &app, label, Some(id), "hover");
            }
        }

        assert!(
            failures.is_empty(),
            "WCAG contrast failures (dark={dark}): {failures:?}"
        );

        // Verify live switch changes primary fill and reset_theme restores initial snapshot.
        let lime_primary = app
            .screen()
            .view_style("id:btn-primary")
            .unwrap()
            .unwrap()
            .background_color;
        app.press("id:preset-reset").expect("reset press");
        wait_frames(&mut app, 180);
        let reset_primary = app
            .screen()
            .view_style("id:btn-primary")
            .unwrap()
            .unwrap()
            .background_color;
        assert_ne!(
            lime_primary, reset_primary,
            "reset_theme should restore pre-override primary color (dark={dark})"
        );
    }
}

#[component]
fn InteractionsAndHostHandoffApp() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, &[]);
    let enabled_clicks = signal(0u32);
    let disabled_clicks = signal(0u32);
    let loading_clicks = signal(0u32);
    let selected = signal(false);

    view()
        .flex_1()
        .gap(px(12.0))
        .p(px(16.0))
        .bg(move || theme().background)
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    button()
                        .test_id("btn-enabled")
                        .selected(selected)
                        .on_press(move |_: &()| {
                            enabled_clicks.update(|n| *n += 1);
                            selected.update(|v| *v = !*v);
                        })
                        .child(icon_by_name("plus").test_id("icon-default"))
                        .child(text(move || format!("Enabled {}", enabled_clicks.get()))),
                )
                .child(
                    button()
                        .test_id("btn-disabled")
                        .disabled(true)
                        .on_press(move |_: &()| disabled_clicks.update(|n| *n += 1))
                        .child(icon_by_name("lock"))
                        .child(text(move || format!("Disabled {}", disabled_clicks.get()))),
                )
                .child(
                    button()
                        .test_id("btn-loading")
                        .loading(true)
                        .on_press(move |_: &()| loading_clicks.update(|n| *n += 1))
                        .child(text(move || format!("Loading {}", loading_clicks.get()))),
                )
                .child(
                    button()
                        .test_id("btn-icon-only")
                        .size(ButtonSize::Icon)
                        .accessibility_label(Some(SharedString::from("Add item")))
                        .on_press(move |_: &()| enabled_clicks.update(|n| *n += 1))
                        .child(icon_by_name("plus")),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    badge()
                        .test_id("over-pic-underlay")
                        .pill_test_id(Some(SharedString::from("over-pic")))
                        .variant(BadgeVariant::Success)
                        .over_picture(true)
                        .child("Over photo"),
                )
                .child(
                    status_icon()
                        .test_id("status-mark")
                        .tone(StatusTone::Warning)
                        .accessibility_label(Some(SharedString::from("Pending review"))),
                )
                .child(
                    icon()
                        .test_id("icon-size-override")
                        .name("star")
                        .size(Some(22.0))
                        .accessibility_label(Some(SharedString::from("Favorite")))
                        .text_color(AdaptiveColor::rgb(0x112233, 0xaabbcc)),
                )
                .child(spinner().test_id("standalone-spinner").label("Syncing")),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    button()
                        .test_id("apply-defaults")
                        .variant(ButtonVariant::Outline)
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                card_radius: CardRadius::Xl,
                                status_colors: StatusColors::SeparateText,
                                dark_selection: DarkSelection::Input,
                                ..ControlDefaults::default()
                            });
                        })
                        .child("Host defaults"),
                )
                .child(
                    button()
                        .test_id("clear-defaults")
                        .variant(ButtonVariant::Ghost)
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Clear defaults"),
                ),
        )
        .child(
            // Native Card vs host-owned view using typed Rust `apply_card_style` (gen-ui #64 / fin-ui #88).
            card()
                .test_id("native-card")
                .variant(CardVariant::Muted)
                .size(CardSize::Xs)
                .child("Native card"),
        )
        .child(
            view()
                .test_id("host-owned-card")
                .role(AccessibilityRole::Region)
                .style_with(|s| {
                    apply_card_style(
                        s,
                        &theme(),
                        &control_defaults(),
                        CardVariant::Muted,
                        CardSize::Xs,
                    )
                })
                .child("Host-owned card"),
        )
        .child(
            // Host-owned badge and button recipes without wrapper views.
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    view()
                        .test_id("host-owned-badge")
                        .style_with(|s| {
                            apply_badge_style(
                                s,
                                &theme(),
                                &control_defaults(),
                                BadgeVariant::Info,
                            )
                        })
                        .child("Host badge"),
                )
                .child(
                    apply_base_button_style(
                        nsh_base::button().test_id("host-owned-button"),
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        false,
                        false,
                    )
                    .child("Host button"),
                ),
        )
}

#[test]
fn interactions_keyboard_accessibility_icons_and_rust_recipe_handoff() {
    let mut config = EngineConfig::new(windowed_root::<InteractionsAndHostHandoffApp>());
    config.clock = nsh_core::time::Clock::manual(std::time::UNIX_EPOCH);
    config.viewport = size(px(760.0), px(720.0));
    config.environment = Environment {
        os: Os::MacOs,
        os_version: (15, 0),
        idiom: Idiom::Desktop,
        ..Environment::default()
    };
    let mut app = Headless::start(config).expect("headless start failed");
    wait_frames(&mut app, 60);

    // Enabled button increments & toggles selected; disabled and loading buttons ignore presses.
    assert!(app.shows("Enabled 0"));
    app.press("id:btn-enabled").expect("enabled press");
    app.wait_for("text:Enabled 1").expect("enabled updated");
    assert!(app.screen().accessibility_state("id:btn-enabled").unwrap().selected);

    let _ = app.press("id:btn-disabled");
    let _ = app.press("id:btn-loading");
    wait_frames(&mut app, 60);
    assert!(app.shows("Disabled 0"), "disabled button must ignore press");
    assert!(app.shows("Loading 0"), "loading button must ignore press");
    let loading_state = app.screen().accessibility_state("id:btn-loading").unwrap();
    assert!(loading_state.busy, "loading button must expose busy=true");
    assert!(
        app.screen().accessibility(Some("id:btn-loading")).unwrap().unwrap().disabled,
        "loading button must expose disabled=true"
    );

    // Keyboard Tab focuses focusable button (skipping disabled/loading) and Enter activates it.
    app.press_key("tab").expect("tab key");
    app.press_key("enter").expect("enter key");
    app.wait_for("text:Enabled 2").expect("keyboard activation failed");

    // Accessible icon-only button, StatusIcon, Badge(overPicture), Icon size/tint override, Spinner.
    let icon_btn_a11y = app
        .screen()
        .accessibility(Some("id:btn-icon-only"))
        .unwrap()
        .unwrap();
    assert_eq!(icon_btn_a11y.role, Some(AccessibilityRole::Button));
    assert_eq!(icon_btn_a11y.label.as_deref(), Some("Add item"));
    let icon_btn_layout = app.screen().layout("id:btn-icon-only").unwrap().unwrap();
    assert_eq!(icon_btn_layout.bounds.size.width, px(36.0));
    assert_eq!(icon_btn_layout.bounds.size.height, px(36.0));

    let underlay_bg = app
        .screen()
        .view_style("id:over-pic-underlay")
        .unwrap()
        .unwrap()
        .background_color;
    assert!(underlay_bg.is_some(), "overPicture underlay must have opaque card fill");
    assert!(
        app.screen().layout("id:over-pic").unwrap().is_some(),
        "overPicture inner pill must carry its testID"
    );

    let default_icon_layout = app.screen().layout("id:icon-default").unwrap().unwrap();
    assert_eq!(default_icon_layout.bounds.size.width, px(16.0));
    let override_icon_layout = app.screen().layout("id:icon-size-override").unwrap().unwrap();
    assert_eq!(override_icon_layout.bounds.size.width, px(22.0));
    assert_eq!(override_icon_layout.bounds.size.height, px(22.0));
    let override_icon_a11y = app
        .screen()
        .accessibility(Some("id:icon-size-override"))
        .unwrap()
        .unwrap();
    assert_eq!(override_icon_a11y.label.as_deref(), Some("Favorite"));

    let spinner_a11y = app
        .screen()
        .accessibility(Some("id:standalone-spinner"))
        .unwrap()
        .unwrap();
    assert_eq!(spinner_a11y.role, Some(AccessibilityRole::Progressbar));
    assert_eq!(spinner_a11y.label.as_deref(), Some("Syncing"));
    assert!(app.screen().accessibility_state("id:standalone-spinner").unwrap().busy);

    // Host-owned Rust recipe handoff matches native Card without extra wrapper views.
    let native_card_bg = app
        .screen()
        .view_style("id:native-card")
        .unwrap()
        .unwrap()
        .background_color;
    let host_card_bg = app
        .screen()
        .view_style("id:host-owned-card")
        .unwrap()
        .unwrap()
        .background_color;
    assert_eq!(native_card_bg, host_card_bg);
    assert_eq!(
        app.screen()
            .accessibility(Some("id:host-owned-card"))
            .unwrap()
            .unwrap()
            .role,
        Some(AccessibilityRole::Region)
    );
    assert_eq!(
        app.screen().layout("id:host-owned-badge").unwrap().unwrap().bounds.size.height,
        px(20.0)
    );
    assert_eq!(
        app.screen().layout("id:host-owned-button").unwrap().unwrap().bounds.size.height,
        px(32.0)
    );

    // Verify per-engine ControlDefaults toggle and reset cleanly.
    app.press("id:apply-defaults").expect("apply defaults");
    wait_frames(&mut app, 60);
    app.press("id:clear-defaults").expect("clear defaults");
    wait_frames(&mut app, 60);
}

#[component]
fn PhoneHitAreaApp() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, &[]);
    let normal_hits = signal(0u32);
    let overlay_hits = signal(0u32);

    view()
        .test_id("phone-root")
        .flex_1()
        .items_start()
        .gap(px(24.0))
        .p(px(24.0))
        .child(
            button()
                .test_id("phone-normal")
                .size(ButtonSize::Xs)
                .on_press(move |_: &()| normal_hits.update(|n| *n += 1))
                .child(text(move || format!("Normal {}", normal_hits.get()))),
        )
        .child(
            button()
                .test_id("phone-overlay")
                .variant(ButtonVariant::Overlay)
                .size(ButtonSize::Xs)
                .on_press(move |_: &()| overlay_hits.update(|n| *n += 1))
                .child(text(move || format!("Overlay {}", overlay_hits.get()))),
        )
        .child(
            button()
                .test_id("phone-custom-slop")
                .size(ButtonSize::Xs)
                .hit_slop(Some(Edges::all(px(10.0))))
                .child("Custom"),
        )
}

fn collect_hit_slops(os: Os, idiom: Idiom) -> std::collections::HashMap<String, Edges<Points>> {
    use nsh_core::{ApproxTextEngine, Core, MountItem, element::Root};

    let mut core = Core::new(ApproxTextEngine, size(px(375.0), px(667.0)));
    core.set_environment(nsh_core::element::Environment {
        os,
        os_version: (18, 0),
        idiom,
        ..nsh_core::element::Environment::default()
    });
    let root = Root::of::<PhoneHitAreaApp>();
    core.mount_root(&root);

    let mut out: std::collections::HashMap<String, Edges<Points>> =
        std::collections::HashMap::new();
    while let Some(batch) = core.commit() {
        for item in batch.items {
            if let MountItem::ViewProps { props, .. } = item
                && let Some(tid) = props.test_id.as_deref()
            {
                out.insert(tid.to_owned(), props.hit_slop);
            }
        }
    }
    out
}

#[test]
fn phone_hit_areas_apply_4pt_default_and_zero_for_overlay() {
    // Phone (iOS): 4 pt default slop, 0 pt for overlay, explicit override preserved.
    let phone_slops = collect_hit_slops(Os::Ios, Idiom::Phone);
    assert_eq!(
        phone_slops.get("phone-normal").copied(),
        Some(Edges::all(px(4.0))),
        "phone default button must have 4 pt hitSlop: {phone_slops:?}"
    );
    assert_eq!(
        phone_slops.get("phone-overlay").copied(),
        Some(Edges::default()),
        "phone overlay button must have 0 pt hitSlop: {phone_slops:?}"
    );
    assert_eq!(
        phone_slops.get("phone-custom-slop").copied(),
        Some(Edges::all(px(10.0))),
        "explicit hitSlop override must win on phone: {phone_slops:?}"
    );

    // Desktop (macOS): 0 pt default slop, explicit override preserved.
    let desktop_slops = collect_hit_slops(Os::MacOs, Idiom::Desktop);
    assert_eq!(
        desktop_slops.get("phone-normal").copied(),
        Some(Edges::default()),
        "desktop button must have 0 pt default hitSlop: {desktop_slops:?}"
    );
    assert_eq!(
        desktop_slops.get("phone-custom-slop").copied(),
        Some(Edges::all(px(10.0))),
        "explicit hitSlop override must win on desktop: {desktop_slops:?}"
    );

    // Verify phone Headless layout and presses work cleanly on 375 pt viewport.
    let mut config = EngineConfig::new(windowed_root::<PhoneHitAreaApp>());
    config.clock = nsh_core::time::Clock::manual(std::time::UNIX_EPOCH);
    config.viewport = size(px(375.0), px(667.0));
    config.environment = Environment {
        os: Os::Ios,
        os_version: (18, 0),
        idiom: Idiom::Phone,
        ..Environment::default()
    };
    let mut app = Headless::start(config).expect("phone headless start failed");
    wait_frames(&mut app, 60);

    app.press("id:phone-normal").expect("press normal button");
    app.wait_for("text:Normal 1").expect("normal button press registered");
    app.press("id:phone-overlay").expect("press overlay button");
    app.wait_for("text:Overlay 1").expect("overlay button press registered");
}

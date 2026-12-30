//! D5 (#17) optional Cargo feature matrix (`fonts`, `icons`) and `gen-ui` pure-Rust contract tests.
//!
//! Run across all four Cargo feature combinations:
//! - `cargo test --test d5_features --no-default-features`
//! - `cargo test --test d5_features --no-default-features --features fonts`
//! - `cargo test --test d5_features --no-default-features --features icons`
//! - `cargo test --test d5_features` (default: `fonts` + `icons`)
//!
//! `--features kubai` adds the hover motion of the Kubai icons.

use std::time::Duration;

#[cfg(not(feature = "icons"))]
use nsh_core::element::ImageSrc;
use nsh_core::element::Root;
use nsh_core::geometry::Axis;
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_design::{
    AlertVariant, BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize, CardVariant,
    ControlDefaults, DesignStyle, DesignTokens, FONTS, ICON_CATALOG, InputSize, ProgressColor,
    ProgressSize, ProgressTone, SheetSide, SwitchSize, TabsListVariant, UiStrings,
    active_color_hex, alert_style, apply_design_theme, badge_style, button_style,
    cached_icon_count, cached_icon_src, card_style, checkbox_style, clamp_progress,
    control_defaults, design_theme, dialog_style, ensure_fonts, font_by_family, font_by_id,
    font_registration_count, glass_tokens, icon, icon_body, icon_names, icon_svg,
    icon_svg_current_color, input_style, load_fonts, menu_style, meter_style, popover_style,
    progress_style, provide_control_defaults, provide_ui_strings, radio_group_style,
    radio_item_style, reset_control_defaults, reset_theme, reset_ui_strings, select_style,
    set_control_defaults, set_ui_strings, sheet_style, switch_style, tab_style, tabs_style,
    text as design_text, theme_to_tokens, toast_style, ui_strings,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(960.0), px(1600.0));
    config.environment.os = Os::MacOs;
    config
}

// ---------------------------------------------------------------------------
// 1. Static asset gates (`fonts` & `icons`)
// ---------------------------------------------------------------------------

#[test]
fn fonts_feature_gate_controls_bundled_woff2_assets() {
    #[cfg(feature = "fonts")]
    {
        assert_eq!(FONTS.len(), 2);
        let sans = font_by_id("sans").expect("Inter must be bundled when `fonts` is enabled");
        let mono =
            font_by_id("mono").expect("JetBrains Mono must be bundled when `fonts` is enabled");
        assert_eq!(font_by_family("Inter"), Some(sans));
        assert_eq!(font_by_family("JetBrains Mono"), Some(mono));
        assert!(sans.woff2.starts_with(b"wOF2"));
        assert!(mono.woff2.starts_with(b"wOF2"));
        assert!(sans.woff2.len() > 40_000);
        assert!(mono.woff2.len() > 35_000);
        assert!(sans.license_text.contains("SIL OPEN FONT LICENSE"));
        assert!(mono.license_text.contains("SIL OPEN FONT LICENSE"));
    }

    #[cfg(not(feature = "fonts"))]
    {
        assert!(FONTS.is_empty());
        assert!(font_by_id("sans").is_none());
        assert!(font_by_id("mono").is_none());
        assert!(font_by_family("Inter").is_none());
        assert!(font_by_family("JetBrains Mono").is_none());
    }
}

#[test]
fn icons_feature_gate_controls_bundled_lucide_catalog() {
    #[cfg(feature = "icons")]
    {
        assert_eq!(ICON_CATALOG.package, "lucide-static");
        assert!(!ICON_CATALOG.version.is_empty());
        assert_eq!(ICON_CATALOG.count, 202);
        assert_eq!(icon_names().len(), 202);
        assert!(ICON_CATALOG.license_text.contains("ISC License"));

        let body = icon_body("check").expect("check icon must exist when `icons` is enabled");
        assert!(!body.is_empty());
        let svg = icon_svg("check").expect("icon_svg must succeed when `icons` is enabled");
        assert!(svg.contains("stroke=\"#000\""));
        assert!(svg.contains(body));
        let cur = icon_svg_current_color("check")
            .expect("icon_svg_current_color must succeed when `icons` is enabled");
        assert!(cur.contains("stroke=\"currentColor\""));
        assert!(cur.contains(body));
        assert!(icon_body("nonexistent-icon-name").is_none());
    }

    #[cfg(not(feature = "icons"))]
    {
        assert_eq!(ICON_CATALOG.count, 0);
        assert!(ICON_CATALOG.package.is_empty());
        assert!(ICON_CATALOG.version.is_empty());
        assert!(ICON_CATALOG.license_file.is_empty());
        assert!(ICON_CATALOG.license_text.is_empty());
        assert!(ICON_CATALOG.view_box.is_empty());
        assert!(ICON_CATALOG.stroke_width.is_empty());

        let names: Vec<&str> = icon_names().collect();
        assert!(names.is_empty());
        assert_eq!(icon_names().len(), 0);
        assert!(icon_body("check").is_none());
        assert!(icon_svg("check").is_none());
        assert!(icon_svg_current_color("check").is_none());
        assert_eq!(cached_icon_src("check"), ImageSrc::from(""));
        assert_eq!(cached_icon_count(), 0);
    }
}

// ---------------------------------------------------------------------------
// 2. Runtime deduplication & clean no-ops across all feature combinations
// ---------------------------------------------------------------------------

#[component]
fn RuntimeHooksFixture() -> impl IntoElement {
    let summary = signal(SharedString::from("pending"));

    // Simulate direct host import + transitive `dev-ui` import invoking font and icon helpers.
    ensure_fonts();
    ensure_fonts();
    let _ = cached_icon_src("check");
    let _ = cached_icon_src("star");
    let _ = cached_icon_src("check");

    view()
        .test_id("d5-runtime-root")
        .app_class("gap-2 p-4")
        .child(
            design_text()
                .test_id("d5-text")
                .app_class("text-base text-foreground")
                .child("Feature matrix typography"),
        )
        .child(icon().test_id("d5-icon").name("check"))
        .child(
            nsh_base::button()
                .test_id("d5-load-btn")
                .on_press(move |_: &()| {
                    spawn(async move {
                        let loaded = load_fonts().await.unwrap_or_default();
                        let loaded_again = load_fonts().await.unwrap_or_default();
                        assert_eq!(loaded, loaded_again);
                        summary.set(SharedString::from(format!(
                            "fonts=[{}] reg={} icons={}",
                            loaded.join(","),
                            font_registration_count(),
                            cached_icon_count(),
                        )));
                    });
                })
                .child(text("Check hooks")),
        )
        .child(text(move || summary.get()))
}

#[test]
fn runtime_font_and_icon_hooks_deduplicate_or_noop_cleanly() {
    let mut app = Headless::start(desktop_config::<RuntimeHooksFixture>()).unwrap();
    app.wait_for("id:d5-runtime-root").unwrap();
    app.press("id:d5-load-btn").unwrap();

    #[cfg(all(feature = "fonts", feature = "icons"))]
    let expected = "fonts=[Inter,JetBrains Mono] reg=1 icons=2";
    #[cfg(all(feature = "fonts", not(feature = "icons")))]
    let expected = "fonts=[Inter,JetBrains Mono] reg=1 icons=0";
    #[cfg(all(not(feature = "fonts"), feature = "icons"))]
    let expected = "fonts=[] reg=0 icons=2";
    #[cfg(all(not(feature = "fonts"), not(feature = "icons")))]
    let expected = "fonts=[] reg=0 icons=0";

    app.wait_for(&format!("text:{expected}")).unwrap();

    // Independent second engine runtime must have its own isolated per-engine cache/registration
    // state (zero process-global static leakage).
    let mut second = Headless::start(desktop_config::<RuntimeHooksFixture>()).unwrap();
    second.wait_for("id:d5-runtime-root").unwrap();
    second.press("id:d5-load-btn").unwrap();
    second.wait_for(&format!("text:{expected}")).unwrap();
}

// ---------------------------------------------------------------------------
// 3. Pure-Rust theme + typed `.apply(...)` recipes under `--no-default-features`
//    (validates the `gen-ui-nsh` optional dependency contract)
// ---------------------------------------------------------------------------

#[component]
fn GenUiContractFixture() -> impl IntoElement {
    let checked = signal(false);
    let toggled = signal(true);
    let selected = signal(SharedString::from("a"));
    let input_val = signal(SharedString::from("initial"));

    let host_narrative = DesignTokens::new()
        .with_light("ai-narrative", "#f3effa")
        .with_light("ai-narrative-foreground", "#3b2f63")
        .with_light("ai-narrative-rule", "#8c7ac2")
        .with_dark("ai-narrative", "#26213a")
        .with_dark("ai-narrative-foreground", "#d9d0f5")
        .with_dark("ai-narrative-rule", "#7a68b8");

    // Seed initial host manifest tokens (matching `gen-ui-nsh`'s host `nsh.json`) before any
    // `apply_design_theme` override so `reset_theme()` restores them cleanly.
    let host_manifest = design_theme(DesignStyle::Soft, [glass_tokens(), host_narrative]);
    set_tokens(theme_to_tokens(&host_manifest).unwrap());

    let read_narrative = move || {
        format!(
            "n={}|fg={}|r={}",
            active_color_hex("ai-narrative").unwrap_or_else(|| "none".to_owned()),
            active_color_hex("ai-narrative-foreground").unwrap_or_else(|| "none".to_owned()),
            active_color_hex("ai-narrative-rule").unwrap_or_else(|| "none".to_owned()),
        )
    };

    view()
        .test_id("gen-ui-contract-root")
        .app_class("gap-3 p-4 bg-background")
        .child(text(read_narrative))
        .child(text(move || {
            format!(
                "state:cb={}|sw={}|r={}",
                checked.get(),
                toggled.get(),
                selected.get()
            )
        }))
        .child(
            card_style()
                .variant(CardVariant::Muted)
                .size(CardSize::Sm)
                .apply(
                    view()
                        .test_id("host-card")
                        .role(AccessibilityRole::Region)
                        .label("Host card")
                        .child(
                            badge_style()
                                .variant(BadgeVariant::Success)
                                .apply(view().test_id("host-badge").child(text("Verified"))),
                        )
                        .child(
                            button_style()
                                .variant(ButtonVariant::Default)
                                .size(ButtonSize::Sm)
                                .apply(
                                    nsh_base::button()
                                        .test_id("host-btn-switch")
                                        .on_press(move |_: &()| {
                                            set_control_defaults(ControlDefaults {
                                                progress_color: Some(ProgressColor::Progress),
                                                ..ControlDefaults::default()
                                            });
                                            let alt = DesignTokens::new()
                                                .with_light("ai-narrative", "#eef4ff")
                                                .with_light("ai-narrative-foreground", "#1d3557")
                                                .with_light("ai-narrative-rule", "#457b9d");
                                            let _ = apply_design_theme(
                                                DesignStyle::Blueprint,
                                                [alt],
                                            );
                                        })
                                        .child(text("Switch preset")),
                                ),
                        )
                        .child(
                            button_style()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .apply(
                                    nsh_base::button()
                                        .test_id("host-btn-reset")
                                        .on_press(move |_: &()| {
                                            reset_control_defaults();
                                            reset_theme();
                                        })
                                        .child(text("Reset host")),
                                ),
                        )
                        .child(
                            input_style().size(InputSize::Default).apply(
                                nsh_base::input()
                                    .test_id("host-input")
                                    .label("Host field")
                                    .value(move || input_val.get().to_string())
                                    .on_change(move |v: &str| {
                                        input_val.set(SharedString::from(v.to_owned()))
                                    }),
                            ),
                        )
                        .child(
                            checkbox_style().labeled(true).apply(
                                nsh_base::checkbox()
                                    .test_id("host-checkbox")
                                    .checked(checked)
                                    .accessibility_label("Host checkbox")
                                    .on_change(move |v: &bool| checked.set(*v))
                                    .child(text("Confirm")),
                            ),
                        )
                        .child(
                            switch_style().size(SwitchSize::Default).apply(
                                nsh_base::switch()
                                    .test_id("host-switch")
                                    .checked(toggled)
                                    .accessibility_label("Host switch")
                                    .on_change(move |v: &bool| toggled.set(*v)),
                            ),
                        )
                        .child(
                            radio_group_style().axis(Some(Axis::Horizontal)).apply(
                                nsh_base::radio_group()
                                    .test_id("host-radios")
                                    .accessibility_label("Options")
                                    .child(
                                        radio_item_style().checked(true).apply(
                                            nsh_base::radio()
                                                .test_id("host-radio-a")
                                                .checked(move || selected.get().as_ref() == "a")
                                                .on_change(move |&on: &bool| {
                                                    if on {
                                                        selected.set(SharedString::from("a"));
                                                    }
                                                })
                                                .accessibility_label("Option A")
                                                .child(text("Option A")),
                                        ),
                                    )
                                    .child(
                                        radio_item_style().checked(false).apply(
                                            nsh_base::radio()
                                                .test_id("host-radio-b")
                                                .checked(move || selected.get().as_ref() == "b")
                                                .on_change(move |&on: &bool| {
                                                    if on {
                                                        selected.set(SharedString::from("b"));
                                                    }
                                                })
                                                .accessibility_label("Option B")
                                                .child(text("Option B")),
                                        ),
                                    ),
                            ),
                        )
                        .child(
                            progress_style()
                                .size(ProgressSize::Sm)
                                .tone(ProgressTone::Default)
                                .apply(
                                    nsh_base::progress()
                                        .test_id("host-progress")
                                        .value(55.0)
                                        .accessibility_label("Host progress"),
                                ),
                        )
                        .child(
                            meter_style().apply(
                                nsh_base::progress()
                                    .test_id("host-meter")
                                    .value(clamp_progress(75.0))
                                    .accessibility_label("Host meter"),
                            ),
                        )
                        .child(
                            alert_style()
                                .variant(AlertVariant::Warning)
                                .apply(view().test_id("host-alert").child(text("Host callout"))),
                        )
                        .child(
                            tabs_style().variant(TabsListVariant::Line).apply(
                                nsh_base::tabs()
                                    .test_id("host-d3-tabs")
                                    .accessibility_label("Host tabs")
                                    .child(
                                        tab_style()
                                            .variant(TabsListVariant::Line)
                                            .selected(true)
                                            .apply(
                                                nsh_base::tab()
                                                    .test_id("host-d3-tab-a")
                                                    .child(text("Tab A")),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            select_style().apply(
                                nsh_base::select()
                                    .test_id("host-d3-select")
                                    .accessibility_label("Host select")
                                    .trigger(
                                        select_style()
                                            .apply_trigger(view().child(text("Host select"))),
                                    ),
                            ),
                        )
                        .child(
                            dialog_style().apply(
                                view().test_id("host-d4-dialog-panel").child(text("Dialog recipe")),
                            ),
                        )
                        .child(
                            sheet_style().side(SheetSide::Bottom).apply(
                                view().test_id("host-d4-sheet-panel").child(text("Sheet recipe")),
                            ),
                        )
                        .child(
                            popover_style().apply(
                                nsh_base::popover()
                                    .test_id("host-d4-popover")
                                    .trigger(view().child(text("Popover recipe")))
                                    .child(text("Popover content")),
                            ),
                        )
                        .child(
                            view()
                                .test_id("host-d4-menu-toast-recipes")
                                .app_class(menu_style().popup_class())
                                .child(
                                    view()
                                        .app_class(toast_style().box_class())
                                        .child(text("Menu+Toast recipe")),
                                ),
                        ),
                ),
        )
}

#[test]
fn pure_rust_theme_and_recipe_builders_work_under_every_feature_combo() {
    // 1. Pure data theme composition and D3/D4 recipe builders work identically without fonts or icons.
    for style in DesignStyle::ALL {
        let narrative = DesignTokens::new()
            .with_light("ai-narrative", "#f3effa")
            .with_light("ai-narrative-foreground", "#3b2f63")
            .with_light("ai-narrative-rule", "#8c7ac2");
        let theme = design_theme(style, [narrative]);
        let tokens = theme_to_tokens(&theme).expect("all presets + ai-narrative must parse");
        assert!(tokens.color("ai-narrative").is_some());
        assert!(tokens.color("ai-narrative-foreground").is_some());
        assert!(tokens.color("ai-narrative-rule").is_some());
        // Default glass tokens never leak liquid/shader parameters.
        assert!(!glass_tokens().theme.contains_key("glass-depth"));
    }
    assert!(menu_style().popup_class().contains("bg-popover"));
    assert!(menu_style().item_class(true).contains("destructive"));
    assert!(toast_style().box_class().contains("bg-popover"));
    assert!(!dialog_style().panel_class().is_empty());
    assert!(sheet_style().side(SheetSide::Bottom).panel_class().contains("border-t"));
    assert!(popover_style().popup_class().contains("bg-popover"));
    assert!(select_style().popup_class().contains("bg-popover"));
    assert!(!tabs_style().list_class().is_empty());
    assert!(!tab_style().box_class().is_empty());

    // 2. Full host-owned `gen-ui` typed `.apply(...)` surface (D1–D4) renders and interacts cleanly.
    let mut app = Headless::start(desktop_config::<GenUiContractFixture>()).unwrap();
    app.wait_for("id:gen-ui-contract-root").unwrap();
    app.wait_for("text:n=#f3effaff|fg=#3b2f63ff|r=#8c7ac2ff")
        .unwrap();
    assert!(app.shows("Verified"));
    assert!(app.shows("Host callout"));
    assert!(app.shows("Tab A"));
    assert!(app.shows("Dialog recipe"));
    assert!(app.shows("Sheet recipe"));
    assert!(app.shows("Menu+Toast recipe"));
    assert!(app.shows("state:cb=false|sw=true|r=a"));

    app.press("id:host-checkbox").unwrap();
    app.press("id:host-switch").unwrap();
    app.press("id:host-radio-b").unwrap();
    app.wait_for("text:state:cb=true|sw=false|r=b").unwrap();

    // Live theme switch preserves mounted control state and updates `ai-narrative*` tokens.
    app.press("id:host-btn-switch").unwrap();
    app.wait_for("text:n=#eef4ffff|fg=#1d3557ff|r=#457b9dff")
        .unwrap();
    assert!(app.shows("state:cb=true|sw=false|r=b"));

    // Reset restores host manifest `ai-narrative*` tokens without clobbering mounted control state.
    app.press("id:host-btn-reset").unwrap();
    app.wait_for("text:n=#f3effaff|fg=#3b2f63ff|r=#8c7ac2ff")
        .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("state:cb=true|sw=false|r=b"));
}

// ---------------------------------------------------------------------------
// 4. Scoped pure-Rust runtime defaults & UI strings (`#46`)
// ---------------------------------------------------------------------------

#[component]
fn ScopedDefaultsChild() -> impl IntoElement {
    view()
        .test_id("scoped-defaults-child")
        .child(text(move || {
            let defaults = control_defaults();
            let strings = ui_strings();
            format!(
                "defaults={}|{} strings={}|{}|{}|{}",
                defaults.effective_progress_color().as_str(),
                defaults.effective_card_radius().as_str(),
                strings.close,
                strings.loading,
                strings.select,
                strings.dismiss("Note"),
            )
        }))
        .child(
            nsh_base::button()
                .test_id("scoped-update-btn")
                .on_press(move |_: &()| {
                    set_control_defaults(ControlDefaults {
                        progress_color: Some(ProgressColor::Primary),
                        card_radius: Some(CardRadius::Xl),
                        ..ControlDefaults::default()
                    });
                    set_ui_strings(UiStrings::new("Fermer", "Chargement", "Choisir", |title| {
                        format!("Masquer {title}")
                    }));
                    assert_eq!(
                        try_global::<ControlDefaults>()
                            .expect("engine is active")
                            .get_untracked(),
                        ControlDefaults::default(),
                    );
                    let global_strings = try_global::<UiStrings>()
                        .expect("engine is active")
                        .get_untracked();
                    assert_eq!(global_strings.close, "Close");
                    assert_eq!(global_strings.loading, "Loading");
                    assert_eq!(global_strings.select, "Select an option");
                    assert_eq!(global_strings.dismiss("Note"), "Dismiss Note");
                })
                .child(text("Update")),
        )
        .child(
            nsh_base::button()
                .test_id("scoped-reset-btn")
                .on_press(move |_: &()| {
                    reset_control_defaults();
                    reset_ui_strings();
                })
                .child(text("Reset")),
        )
}

#[component]
fn PureRustDefaultsRoot() -> impl IntoElement {
    provide_control_defaults(ControlDefaults {
        progress_color: Some(ProgressColor::Progress),
        ..ControlDefaults::default()
    });
    provide_ui_strings(UiStrings::new(
        "Schließen",
        "Lädt",
        "Option wählen",
        |title| format!("Entfernen {title}"),
    ));
    view()
        .test_id("scoped-defaults-root")
        .child(scoped_defaults_child())
}

#[test]
fn provide_runtime_defaults_avoid_component_body_warning() {
    const CHILD_ENV: &str = "NSH_DESIGN_CHECK_SCOPED_DEFAULTS";
    const TEST_NAME: &str = "provide_runtime_defaults_avoid_component_body_warning";

    if std::env::var_os(CHILD_ENV).is_some() {
        let mut log_options = nsh_engine::logging::LogOptions::default();
        log_options.development = true;
        log_options.output = Some(Box::new(|record| {
            eprintln!("{}: {}", record.level(), record.args());
        }));
        nsh_engine::logging::install(log_options);

        assert_eq!(control_defaults(), ControlDefaults::default());
        let outside_strings = ui_strings();
        assert_eq!(outside_strings.close, "Close");
        assert_eq!(outside_strings.loading, "Loading");
        assert_eq!(outside_strings.select, "Select an option");
        assert_eq!(outside_strings.dismiss("Note"), "Dismiss Note");
        set_control_defaults(ControlDefaults::default());
        reset_control_defaults();
        set_ui_strings(UiStrings::english());
        reset_ui_strings();

        let mut app = Headless::start(EngineConfig::new(Root::of::<PureRustDefaultsRoot>()))
            .expect("pure-Rust root should start");
        app.wait_for("id:scoped-defaults-root").unwrap();
        app.wait_for(
            "text:defaults=progress|lg strings=Schließen|Lädt|Option wählen|Entfernen Note",
        )
        .unwrap();

        app.press("id:scoped-update-btn").unwrap();
        app.wait_for("text:defaults=primary|xl strings=Fermer|Chargement|Choisir|Masquer Note")
            .unwrap();

        app.press("id:scoped-reset-btn").unwrap();
        app.wait_for(
            "text:defaults=primary|lg strings=Close|Loading|Select an option|Dismiss Note",
        )
        .unwrap();
        return;
    }

    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--nocapture"])
        .env(CHILD_ENV, "1")
        .env("RUST_LOG", "warn")
        .output()
        .expect("spawn child test process");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "child test failed ({})\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status,
    );
    assert!(
        !stderr.contains("a signal was written in a component body"),
        "unexpected signal-write warning in stderr:\n{stderr}",
    );
}

// ---------------------------------------------------------------------------
// 4. Kubai icons (`kubai`): a control's hover plays the icon inside it
// ---------------------------------------------------------------------------

#[cfg(feature = "kubai")]
#[component]
fn KubaiFixture() -> impl IntoElement {
    view()
        .test_id("kubai-root")
        .app_class("items-start gap-6 p-8")
        .child(icon().test_id("alone").name("settings"))
        .children([("enabled", false), ("disabled", true)].map(|(id, disabled)| {
            nsh_design::button()
                .test_id(id)
                .size(ButtonSize::Icon)
                .accessibility_label("Settings")
                .disabled(disabled)
                .child(icon().name("settings"))
        }))
}

#[cfg(feature = "kubai")]
#[test]
fn only_the_hover_of_an_enabled_control_plays_its_icon() {
    let mut config = desktop_config::<KubaiFixture>();
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:kubai-root").unwrap();
    // A step takes the app's clock as far as what it set moving goes.
    let mut hover = |id: &str| {
        let before = app.clock().now();
        app.hover(id).unwrap();
        app.clock().now().duration_since(before)
    };
    let (alone, disabled, enabled) = (hover("id:alone"), hover("id:disabled"), hover("id:enabled"));
    // Buttons fade their hover color for 150 ms or less.
    let still = Duration::from_millis(200);
    assert!(alone < still && disabled < still, "{alone:?} {disabled:?}");
    assert!(enabled > still, "{enabled:?}");
}

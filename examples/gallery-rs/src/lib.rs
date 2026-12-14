//! Pure-Rust NSH consumer exercising the D1 control vertical slice (`Card`, `Badge`, `StatusIcon`,
//! `Button`, `IconButton`, `Icon`, `Spinner`, and font-aware `Text`) plus live theme switching,
//! `reset_theme()`, per-runtime `ControlDefaults`, and host-owned `card_style()` handoff with zero
//! QuickJS and zero opt-in shaders.

use nsh_core::prelude::*;
use nsh_design::{
    BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize, CardVariant, ControlDefaults,
    DarkSelection, DesignStyle, StatusColors, StatusTone, apply_design_theme, badge, button, card,
    card_content, card_description, card_footer, card_header, card_style, card_title,
    glass_tokens, icon, icon_button, reset_control_defaults, reset_theme, set_control_defaults,
    spinner, status_icon, text as design_text,
};

/// Root pure-Rust gallery component compiling cleanly for desktop and `wasm32-unknown-unknown`.
#[component]
pub fn App() -> impl IntoElement {
    let active_style = signal(DesignStyle::Soft);
    let presses = signal(0u32);
    let selected = signal(false);
    let loading = signal(false);
    let host_defaults = signal(false);
    let host_card_ref = element_ref();

    let _ = apply_design_theme(DesignStyle::Soft, [glass_tokens()]);

    let apply_preset = move |style: DesignStyle| {
        active_style.set(style);
        let _ = apply_design_theme(style, [glass_tokens()]);
    };

    scroll().app_class("flex-1 bg-background").child(
        view()
            .test_id("rs-gallery-root")
            .app_class("gap-5 p-6")
            .child(
                view()
                    .app_class("flex-row flex-wrap items-center gap-2")
                    .child(
                        view()
                            .role(AccessibilityRole::Header)
                            .accessibility_level(1)
                            .child(
                                design_text()
                                    .test_id("rs-heading")
                                    .app_class("text-2xl font-semibold text-foreground")
                                    .child("NSH Design (Rust)"),
                            ),
                    )
                    .child(
                        button()
                            .test_id("preset-soft")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| apply_preset(DesignStyle::Soft))
                            .child("Soft"),
                    )
                    .child(
                        button()
                            .test_id("preset-blueprint")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| apply_preset(DesignStyle::Blueprint))
                            .child("Blueprint"),
                    )
                    .child(
                        button()
                            .test_id("preset-studio")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| apply_preset(DesignStyle::Studio))
                            .child("Studio"),
                    )
                    .child(
                        button()
                            .test_id("preset-lime")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| apply_preset(DesignStyle::Lime))
                            .child("Lime"),
                    )
                    .child(
                        button()
                            .test_id("preset-reset")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| reset_theme())
                            .child("Reset theme"),
                    )
                    .child(
                        button()
                            .test_id("toggle-defaults")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_press(move |_: &()| {
                                let next = !host_defaults.get_untracked();
                                host_defaults.set(next);
                                if next {
                                    set_control_defaults(ControlDefaults {
                                        card_radius: Some(CardRadius::Xl),
                                        status_colors: Some(StatusColors::SeparateText),
                                        dark_selection: Some(DarkSelection::Input),
                                        ..ControlDefaults::default()
                                    });
                                } else {
                                    reset_control_defaults();
                                }
                            })
                            .child("Toggle host defaults"),
                    ),
            )
            // Card with inherited CardSize + CardHeader action slot + Footer
            .child(
                card()
                    .test_id("rs-card")
                    .size(CardSize::Sm)
                    .child(
                        card_header()
                            .action(
                                icon_button()
                                    .test_id("rs-icon-btn")
                                    .icon("star")
                                    .label("Favorite")
                                    .compact(true)
                                    .active(selected)
                                    .on_press(move |_: &()| {
                                        selected.set(!selected.get_untracked());
                                    }),
                            )
                            .child(card_title().test_id("rs-card-title").child("Release status"))
                            .child(card_description().child("Pure Rust controls with shared recipes.")),
                    )
                    .child(
                        card_content()
                            .child(
                                view()
                                    .app_class("flex-row flex-wrap items-center gap-2")
                                    .child(
                                        button()
                                            .test_id("rs-primary-btn")
                                            .on_press(move |_: &()| {
                                                presses.update(|n| *n += 1);
                                            })
                                            .child(icon().name("check"))
                                            .child("Save"),
                                    )
                                    .child(
                                        button()
                                            .test_id("rs-disabled-btn")
                                            .variant(ButtonVariant::Destructive)
                                            .disabled(true)
                                            .on_press(move |_: &()| {
                                                presses.update(|n| *n += 100);
                                            })
                                            .child(icon().name("trash-2"))
                                            .child("Delete"),
                                    )
                                    .child(
                                        button()
                                            .test_id("rs-loading-btn")
                                            .variant(ButtonVariant::Outline)
                                            .loading(loading)
                                            .on_press(move |_: &()| {
                                                loading.set(true);
                                            })
                                            .child("Deploy"),
                                    )
                                    .child(
                                        button()
                                            .test_id("rs-icon-only")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Icon)
                                            .accessibility_label("Refresh")
                                            .on_press(move |_: &()| {
                                                presses.update(|n| *n += 1);
                                            })
                                            .child(icon().name("refresh-cw")),
                                    )
                                    .child(
                                        button()
                                            .test_id("rs-floating-btn")
                                            .variant(ButtonVariant::Floating)
                                            .child("Floating"),
                                    ),
                            )
                            .child(
                                view()
                                    .app_class("flex-row flex-wrap items-center gap-2")
                                    .child(
                                        badge()
                                            .badge_test_id("rs-badge-success")
                                            .variant(BadgeVariant::Success)
                                            .child(icon().name("circle-check"))
                                            .child("Ready"),
                                    )
                                    .child(
                                        badge()
                                            .badge_test_id("rs-badge-over-picture")
                                            .variant(BadgeVariant::Warning)
                                            .over_picture(true)
                                            .accessibility_label("Needs review")
                                            .child("Review"),
                                    )
                                    .child(status_icon().test_id("rs-status-info").tone(StatusTone::Info))
                                    .child(spinner().test_id("rs-spinner").label("Syncing")),
                            ),
                    )
                    .child(
                        card_footer().child(
                            design_text()
                                .test_id("rs-press-count")
                                .app_class("text-sm text-muted-foreground")
                                .child(text(move || {
                                    format!(
                                        "Preset: {} · Presses: {}",
                                        active_style.get(),
                                        presses.get()
                                    )
                                })),
                        ),
                    ),
            )
            // Host-owned view styled solely via typed `card_style()` recipe (zero wrapper)
            .child(
                card_style()
                    .variant(CardVariant::Muted)
                    .size(CardSize::Xs)
                    .apply(
                        view()
                            .test_id("rs-host-card")
                            .element_ref(&host_card_ref)
                            .role(AccessibilityRole::Region)
                            .label("Host owned surface")
                            .child(
                                design_text()
                                    .test_id("rs-cjk-prose")
                                    .app_class("text-base text-foreground")
                                    .child("審閱變更，確認後再開始建置。"),
                            )
                            .child(
                                design_text()
                                    .test_id("rs-code-sample")
                                    .mono(true)
                                    .app_class("text-sm text-primary")
                                    .child("const scale = 1.25"),
                            ),
                    ),
            ),
    )
}

#[cfg(test)]
mod tests {
    use nsh_core::platform::Os;
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    use super::App;

    #[test]
    fn pure_rust_gallery_renders_and_switches_presets() {
        let mut config = EngineConfig::new(windowed_root::<App>());
        config.environment.os = Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:rs-heading").unwrap();
        assert!(app.shows("NSH Design (Rust)"));
        assert!(app.shows("Preset: soft · Presses: 0"));

        app.press("id:rs-primary-btn").unwrap();
        app.wait_for("text:Preset: soft · Presses: 1").unwrap();

        app.press("id:preset-blueprint").unwrap();
        app.wait_for("text:Preset: blueprint · Presses: 1").unwrap();

        let prose = app
            .screen()
            .span_style("text:審閱變更，確認後再開始建置。")
            .unwrap();
        let prose_font = prose
            .font_family
            .map(|f| f.name().to_string())
            .unwrap_or_default();
        assert!(prose_font.contains("Inter"));
        assert!(prose_font.contains("PingFang SC"));

        let code = app.screen().span_style("text:const scale = 1.25").unwrap();
        let code_font = code
            .font_family
            .map(|f| f.name().to_string())
            .unwrap_or_default();
        assert!(code_font.contains("JetBrains Mono"));
        assert!(code_font.contains("PingFang SC"));
    }
}

//! Pure-Rust NSH consumer exercising the D1 and D2 control vertical slices (`Card`, `Badge`,
//! `StatusIcon`, `Button`, `IconButton`, `Icon`, `Spinner`, font-aware `Text`, `Field*`, `Input`,
//! `Textarea`, `Checkbox`, `Switch`, `RadioGroup`/`RadioGroupItem`, `Progress`, `ProgressSegments`,
//! `Meter`, `Alert`/`AlertTitle`/`AlertDescription`, `Avatar`, `Kbd`, `Skeleton`) plus live theme
//! switching, `reset_theme()`, per-runtime `ControlDefaults`, and host-owned typed `.apply(...)`
//! style handoffs with zero QuickJS and zero opt-in shaders.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;
use nsh_design::{
    AlertVariant, AvatarSize, BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize,
    CardVariant, ControlDefaults, DarkSelection, DesignStyle, ProgressSegment,
    ProgressSegmentVariant, ProgressSize, ProgressTone, RadioGroupValue, StatusColors, StatusTone,
    SwitchSize, alert, alert_description, alert_style, alert_title, apply_design_theme, avatar,
    badge, button, card, card_content, card_description, card_footer, card_header, card_style,
    card_title, checkbox, checkbox_style, clamp_progress, field, field_description, field_error,
    field_label, glass_tokens, icon, icon_button, input, input_style, kbd, meter, meter_style,
    progress, progress_segments, progress_style, radio_group, radio_group_item, radio_group_style,
    radio_item_style, reset_control_defaults, reset_theme, set_control_defaults, skeleton, spinner,
    status_icon, switch, switch_style, text as design_text, textarea,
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

    // D2 form & progress state
    let project_name = signal(SharedString::from("nsh-design"));
    let release_notes = signal(SharedString::from("Rust-first controls"));
    let agreed = signal(false);
    let auto_deploy = signal(true);
    let channel = signal(SharedString::from("stable"));
    let host_checked = signal(false);
    let host_toggled = signal(true);
    let form_error_ref = element_ref();
    let form_desc_ref = element_ref();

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
            // D2 Form & Progress section (native controls + typed host-owned builders)
            .child(
                card()
                    .test_id("rs-d2-card")
                    .size(CardSize::Sm)
                    .child(
                        card_header()
                            .child(card_title().child("Form & Progress (D2)"))
                            .child(card_description().child(
                                "Native Input, Textarea, Checkbox, Switch, RadioGroup, Progress, and typed .apply(...) handoff.",
                            )),
                    )
                    .child(
                        card_content()
                            .child(
                                field()
                                    .invalid(move || project_name.get().is_empty())
                                    .child(field_label().required(true).child("Project"))
                                    .child(
                                        input()
                                            .test_id("rs-d2-input")
                                            .accessibility_label("Project name")
                                            .accessibility_described_by(form_error_ref)
                                            .invalid(move || project_name.get().is_empty())
                                            .value(move || Some(project_name.get()))
                                            .on_change(move |v: &SharedString| {
                                                project_name.set(v.clone())
                                            }),
                                    )
                                    .child(
                                        field_error()
                                            .test_id("rs-d2-error")
                                            .element_ref(&form_error_ref)
                                            .child("Project name is required"),
                                    ),
                            )
                            .child(
                                field()
                                    .child(field_label().child("Notes"))
                                    .child(
                                        textarea()
                                            .test_id("rs-d2-textarea")
                                            .accessibility_label("Release notes")
                                            .accessibility_described_by(form_desc_ref)
                                            .value(move || Some(release_notes.get()))
                                            .on_change(move |v: &SharedString| {
                                                release_notes.set(v.clone())
                                            }),
                                    )
                                    .child(
                                        field_description()
                                            .element_ref(&form_desc_ref)
                                            .child("Included in release manifest"),
                                    ),
                            )
                            .child(
                                view()
                                    .app_class("flex-row flex-wrap items-center gap-4")
                                    .child(
                                        checkbox()
                                            .test_id("rs-d2-checkbox")
                                            .label("Approve release")
                                            .checked(agreed)
                                            .on_change(move |next: &bool| agreed.set(*next)),
                                    )
                                    .child(
                                        switch()
                                            .test_id("rs-d2-switch")
                                            .size(SwitchSize::Lg)
                                            .label("Auto deploy")
                                            .checked(auto_deploy)
                                            .on_change(move |next: &bool| auto_deploy.set(*next)),
                                    ),
                            )
                            .child(
                                radio_group()
                                    .test_id("rs-d2-radios")
                                    .accessibility_label("Release channel")
                                    .axis(Axis::Horizontal)
                                    .value(move || RadioGroupValue::from(channel.get()))
                                    .on_value_change(move |v: &SharedString| {
                                        channel.set(v.clone())
                                    })
                                    .child(
                                        radio_group_item()
                                            .test_id("rs-d2-ch-stable")
                                            .value("stable")
                                            .label("Stable"),
                                    )
                                    .child(
                                        radio_group_item()
                                            .test_id("rs-d2-ch-beta")
                                            .value("beta")
                                            .label("Beta"),
                                    ),
                            )
                            .child(
                                view()
                                    .app_class("gap-2")
                                    .child(
                                        progress()
                                            .test_id("rs-d2-progress")
                                            .value(65.0)
                                            .label("Upload")
                                            .value_text("65%"),
                                    )
                                    .child(progress_segments().test_id("rs-d2-segments").segments(
                                        vec![
                                            ProgressSegment::new(
                                                ProgressSegmentVariant::Success,
                                                6.0,
                                            ),
                                            ProgressSegment::new(
                                                ProgressSegmentVariant::Warning,
                                                2.0,
                                            ),
                                            ProgressSegment::new(
                                                ProgressSegmentVariant::Danger,
                                                f64::NAN,
                                            ),
                                        ],
                                    ))
                                    .child(
                                        meter()
                                            .test_id("rs-d2-meter")
                                            .value(120.0)
                                            .label("Capacity"),
                                    ),
                            )
                            // Host-owned nsh_base controls styled solely via typed .apply(...) builders
                            .child(
                                view()
                                    .app_class("gap-2 pt-2")
                                    .child(input_style().apply(
                                        nsh_base::input()
                                            .test_id("rs-host-input")
                                            .label("Host input")
                                            .default_value("host-owned"),
                                    ))
                                    .child(
                                        view()
                                            .app_class("flex-row flex-wrap items-center gap-3")
                                            .child(checkbox_style().labeled(true).apply(
                                                nsh_base::checkbox()
                                                    .test_id("rs-host-cb")
                                                    .checked(host_checked)
                                                    .accessibility_label("Host checkbox")
                                                    .on_change(move |v: &bool| host_checked.set(*v))
                                                    .child(text("Host cb")),
                                            ))
                                            .child(switch_style().apply(
                                                nsh_base::switch()
                                                    .test_id("rs-host-sw")
                                                    .checked(host_toggled)
                                                    .accessibility_label("Host switch")
                                                    .on_change(move |v: &bool| host_toggled.set(*v)),
                                            ))
                                            .child(
                                                radio_group_style()
                                                    .axis(Some(Axis::Horizontal))
                                                    .apply(
                                                        nsh_base::radio_group()
                                                            .accessibility_label("Host radio")
                                                            .child(
                                                                radio_item_style()
                                                                    .checked(true)
                                                                    .apply(
                                                                        nsh_base::radio()
                                                                            .checked(true)
                                                                            .accessibility_label("One")
                                                                            .child(text("One")),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        progress_style()
                                            .size(ProgressSize::Sm)
                                            .tone(ProgressTone::Warning)
                                            .apply(
                                                nsh_base::progress()
                                                    .test_id("rs-host-progress")
                                                    .value(40.0)
                                                    .accessibility_label("Host progress"),
                                            ),
                                    )
                                    .child(meter_style().apply(
                                        nsh_base::progress()
                                            .test_id("rs-host-meter")
                                            .value(clamp_progress(80.0))
                                            .accessibility_label("Host meter"),
                                    )),
                            ),
                    )
                    .child(
                        card_footer().child(
                            design_text()
                                .test_id("rs-d2-summary")
                                .app_class("text-sm text-muted-foreground")
                                .child(text(move || {
                                    format!(
                                        "D2:{}|cb={}|sw={}|ch={}",
                                        project_name.get(),
                                        agreed.get(),
                                        auto_deploy.get(),
                                        channel.get()
                                    )
                                })),
                        ),
                    ),
            )
            // D2 Status & Display atoms (`Alert`, `Avatar`, `Kbd`, `Skeleton`, and `alert_style()` Callout handoff)
            .child(
                card()
                    .test_id("rs-d2-display-card")
                    .size(CardSize::Sm)
                    .child(
                        card_header()
                            .child(card_title().child("Status & Display (D2)"))
                            .child(card_description().child(
                                "Native Alert, Avatar, Kbd, Skeleton, and typed alert_style() Callout handoff.",
                            )),
                    )
                    .child(
                        card_content()
                            .child(
                                alert()
                                    .test_id("rs-d2-alert")
                                    .variant(AlertVariant::Success)
                                    .live(true)
                                    .child(alert_title().child("Build passed"))
                                    .child(alert_description().child("All 30 native D2 controls ready.")),
                            )
                            .child(
                                alert_style()
                                    .variant(AlertVariant::Warning)
                                    .apply(
                                        view()
                                            .test_id("rs-host-callout")
                                            .child(
                                                icon()
                                                    .name(alert_style().variant(AlertVariant::Warning).icon_name())
                                                    .app_class(move || {
                                                        Some(SharedString::from(
                                                            alert_style()
                                                                .variant(AlertVariant::Warning)
                                                                .icon_class(),
                                                        ))
                                                    }),
                                            )
                                            .child(
                                                design_text()
                                                    .app_class(move || {
                                                        Some(SharedString::from(
                                                            alert_style()
                                                                .variant(AlertVariant::Warning)
                                                                .title_class(),
                                                        ))
                                                    })
                                                    .child("Host Callout"),
                                            ),
                                    ),
                            )
                            .child(
                                view()
                                    .app_class("flex-row flex-wrap items-center gap-3")
                                    .child(
                                        avatar()
                                            .test_id("rs-d2-avatar-md")
                                            .name("Ada Lovelace")
                                            .size(AvatarSize::Md),
                                    )
                                    .child(
                                        avatar()
                                            .test_id("rs-d2-avatar-xs")
                                            .name("Grace Hopper")
                                            .size(AvatarSize::Xs),
                                    )
                                    .child(kbd().test_id("rs-d2-kbd").child("⌘K"))
                                    .child(
                                        skeleton()
                                            .test_id("rs-d2-skeleton")
                                            .app_class("w-24"),
                                    ),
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
    use nsh_core::prelude::{AccessibilityRole, px, size};
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    use super::App;

    #[test]
    fn pure_rust_gallery_renders_and_switches_presets() {
        let mut config = EngineConfig::new(windowed_root::<App>());
        config.viewport = size(px(900.0), px(2000.0));
        config.environment.os = Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:rs-heading").unwrap();
        assert!(app.shows("NSH Design (Rust)"));
        assert!(app.shows("Preset: soft · Presses: 0"));
        assert!(app.shows("D2:nsh-design|cb=false|sw=true|ch=stable"));
        assert!(app.shows("Build passed"));
        assert!(app.shows("Host Callout"));
        assert!(app.shows("⌘K"));
        assert_eq!(
            app.screen()
                .accessibility(Some("id:rs-d2-alert"))
                .unwrap()
                .unwrap()
                .role,
            Some(AccessibilityRole::Alert)
        );
        assert_eq!(
            app.screen()
                .layout("id:rs-d2-avatar-md")
                .unwrap()
                .unwrap()
                .bounds
                .size
                .width
                .0,
            32.0
        );
        assert_eq!(
            app.screen()
                .layout("id:rs-d2-avatar-xs")
                .unwrap()
                .unwrap()
                .bounds
                .size
                .width
                .0,
            20.0
        );
        assert!(app.screen().layout("id:rs-d2-skeleton").unwrap().is_some());

        app.press("id:rs-primary-btn").unwrap();
        app.wait_for("text:Preset: soft · Presses: 1").unwrap();

        app.press("id:rs-d2-checkbox").unwrap();
        app.press("id:rs-d2-switch").unwrap();
        app.press("id:rs-d2-ch-beta").unwrap();
        app.wait_for("text:D2:nsh-design|cb=true|sw=false|ch=beta")
            .unwrap();

        app.press("id:preset-blueprint").unwrap();
        app.wait_for("text:Preset: blueprint · Presses: 1").unwrap();
        assert!(app.shows("D2:nsh-design|cb=true|sw=false|ch=beta"));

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

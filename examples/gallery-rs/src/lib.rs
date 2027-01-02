//! Pure-Rust NSH consumer exercising the D1, D2, D3, and D4 control vertical slices (`Card`,
//! `Badge`, `StatusIcon`, `Button`, `IconButton`, `Icon`, `Spinner`, font-aware `Text`, `Field*`,
//! `Input`, `Textarea`, `Checkbox`, `Switch`, `RadioGroup`/`RadioGroupItem`, `Progress`,
//! `ProgressSegments`, `Meter`, `Alert`/`AlertTitle`/`AlertDescription`, `Avatar`, `Kbd`,
//! `Skeleton`, `Select`, `Tabs`/`TabsList`/`TabsTrigger`/`TabsContent`, `Tooltip`, `Separator`,
//! `Toggle`/`ToggleGroup`, `Collapsible`/`CollapsibleTrigger`,
//! `ResizablePanelGroup`/`ResizablePanel`, `ScrollArea`, `Dialog`, `Sheet`, `Popover`,
//! `DropdownMenu*`, `HoverCard`, and `Toaster`/`toast_success`, and the `Item*`, `Empty*` and `Sidebar*` parts) plus live theme switching,
//! `reset_theme()`, per-runtime `ControlDefaults`, and host-owned typed `.apply(...)` style
//! handoffs (`card_style`, `input_style`, `alert_style`, `tabs_style`, `tab_style`) with zero
//! QuickJS and zero opt-in shaders.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;
use nsh_design::{
    AlertVariant, AvatarSize, BadgeVariant, ButtonSize, ButtonVariant, CardRadius, CardSize,
    CardVariant, CollapsibleOpen, CollapsibleTriggerLook, ControlDefaults, DarkSelection,
    DesignStyle, ItemSize, ItemVariant, ProgressSegment, ProgressSegmentVariant, ProgressSize,
    ProgressTone, RadioGroupValue, ResizableDirection, SelectItem, SelectValue,
    SeparatorOrientation, SheetSide, StatusColors, StatusTone, SwitchSize, TabsListVariant,
    TabsValue, ToggleGroupMode, ToggleGroupValue, TogglePressed, alert, alert_description,
    alert_style, alert_title, apply_design_theme, avatar, badge, button, card, card_content,
    card_description, card_footer, card_header, card_style, card_title, checkbox, checkbox_style,
    clamp_progress, collapsible, collapsible_trigger, dialog, dialog_body, dialog_description,
    dialog_footer, dialog_header, dialog_title, dropdown_menu, dropdown_menu_item, empty,
    empty_header, empty_media, empty_title, field, field_description, field_error, field_label,
    glass_tokens, hover_card, icon, icon_button, input, input_style, item, item_actions,
    item_content, item_description, item_media, item_title, kbd, meter, meter_style, overlay_open,
    popover, progress, progress_segments, progress_style, radio_group, radio_group_item,
    radio_group_style, radio_item_style, reset_control_defaults, reset_theme, resizable_panel,
    resizable_panel_group, scroll_area, select, separator, set_control_defaults, sheet,
    sheet_content, sheet_header, sheet_title, sidebar, sidebar_group, sidebar_group_label,
    sidebar_menu, sidebar_menu_badge, sidebar_menu_button, skeleton, spinner, status_icon, switch,
    switch_style, tab_style, tabs, tabs_content, tabs_list, tabs_style, tabs_trigger,
    text as design_text, textarea, toast_success, toaster, toggle, toggle_group, tooltip,
};

/// Expose the existing root to the NSH CLI's generated Rust runners.
#[native_module("nsh-design-gallery-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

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

    // D3 selection, tabs & interactive layout state
    let d3_model = signal(Some(SharedString::from("openai:default")));
    let d3_tab = signal(SharedString::from("overview"));
    let d3_host_tab = signal(SharedString::from("daily"));
    let d3_bold = signal(false);
    let d3_align = signal(SharedString::from("left"));
    let d3_details_open = signal(false);

    // D4 overlay state
    let d4_dialog_open = signal(false);
    let d4_sheet_open = signal(false);
    let d4_menu_choice = signal(SharedString::from("none"));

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
            // Rust Item, Empty and Sidebar parts
            .child(
                view()
                    .test_id("rs-composites")
                    .app_class("min-h-72 flex-row gap-4")
                    .child(
                        view().app_class("w-56").child(
                            sidebar().child(
                                sidebar_group()
                                    .child(sidebar_group_label().text("Workspace"))
                                    .child(
                                        sidebar_menu()
                                            .child(
                                                sidebar_menu_button()
                                                    .label("Inbox")
                                                    .icon("inbox")
                                                    .active(true)
                                                    .child(sidebar_menu_badge().text("3")),
                                            )
                                            .child(
                                                sidebar_menu_button()
                                                    .label("Files")
                                                    .icon("folder"),
                                            ),
                                    ),
                            ),
                        ),
                    )
                    .child(
                        view()
                            .app_class("min-w-0 flex-1 gap-4")
                            .child(
                                item()
                                    .variant(ItemVariant::Outline)
                                    .size(ItemSize::Sm)
                                    .child(item_media().icon(true).child(icon().name("bot")))
                                    .child(
                                        item_content()
                                            .child(item_title().text("Assistant"))
                                            .child(item_description().text("Ready")),
                                    )
                                    .child(item_actions().child(
                                        button().size(ButtonSize::Sm).child("Open"),
                                    )),
                            )
                            .child(
                                empty().child(
                                    empty_header()
                                        .child(
                                            empty_media().icon(true).child(icon().name("inbox")),
                                        )
                                        .child(empty_title().text("Nothing waiting")),
                                ),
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
            // D3 Selection, Tabs & Interactive Layout (`Select`, `Tabs`, `tabs_style`/`tab_style`, `Tooltip`, `Separator`, `Toggle`, `Collapsible`, `Resizable`, `ScrollArea`)
            .child(
                card()
                    .test_id("rs-d3-card")
                    .size(CardSize::Sm)
                    .child(
                        card_header()
                            .child(card_title().child("Selection & Layout (D3)"))
                            .child(card_description().child(
                                "Native Select, Tabs, tabs_style()/tab_style(), Tooltip, Separator, Toggle, Collapsible, Resizable, and ScrollArea.",
                            )),
                    )
                    .child(
                        card_content()
                            .child(
                                view()
                                    .app_class("flex-row flex-wrap items-center gap-3")
                                    .child(
                                        select()
                                            .trigger_test_id("rs-d3-select")
                                            .trigger_class("w-56")
                                            .accessibility_label("Model")
                                            .items(vec![
                                                SelectItem::new("openai:default", "Default")
                                                    .group("OpenAI"),
                                                SelectItem::new("anthropic:default", "Default")
                                                    .group("Anthropic"),
                                                SelectItem::new("openai:mini", "Mini")
                                                    .group("OpenAI"),
                                            ])
                                            .value(move || SelectValue::Controlled(d3_model.get()))
                                            .on_value_change(move |v: &Option<SharedString>| {
                                                d3_model.set(v.clone());
                                            }),
                                    )
                                    .child(
                                        tooltip()
                                            .content("Inspect build")
                                            .shortcut("⌘I")
                                            .delay(0.0)
                                            .child(
                                                button()
                                                    .test_id("rs-d3-tip-btn")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .child("Inspect"),
                                            ),
                                    )
                                    .child(
                                        separator()
                                            .test_id("rs-d3-sep-v")
                                            .orientation(SeparatorOrientation::Vertical)
                                            .decorative(false)
                                            .app_class("h-6"),
                                    )
                                    .child(
                                        toggle()
                                            .test_id("rs-d3-toggle")
                                            .pressed(move || TogglePressed::from(d3_bold.get()))
                                            .accessibility_label("Bold")
                                            .on_pressed_change(move |next: &bool| {
                                                d3_bold.set(*next)
                                            })
                                            .child("Bold"),
                                    )
                                    .child(
                                        toggle_group()
                                            .test_id("rs-d3-toggle-group")
                                            .mode(ToggleGroupMode::Single)
                                            .value(move || ToggleGroupValue::from(d3_align.get()))
                                            .accessibility_label("Alignment")
                                            .on_value_change(move |vals: &Vec<SharedString>| {
                                                d3_align.set(
                                                    vals.first()
                                                        .cloned()
                                                        .unwrap_or_else(|| SharedString::from("none")),
                                                );
                                            })
                                            .child(
                                                toggle()
                                                    .test_id("rs-d3-align-left")
                                                    .value("left")
                                                    .child("Left"),
                                            )
                                            .child(
                                                toggle()
                                                    .test_id("rs-d3-align-right")
                                                    .value("right")
                                                    .child("Right"),
                                            ),
                                    ),
                            )
                            .child(separator().test_id("rs-d3-sep-h").decorative(false))
                            .child(
                                tabs()
                                    .test_id("rs-d3-tabs")
                                    .value(move || TabsValue::from(d3_tab.get()))
                                    .on_value_change(move |next: &SharedString| {
                                        d3_tab.set(next.clone());
                                    })
                                    .child(
                                        tabs_list()
                                            .variant(TabsListVariant::Default)
                                            .accessibility_label("D3 tabs")
                                            .child(
                                                tabs_trigger()
                                                    .test_id("rs-d3-tab-overview")
                                                    .value("overview")
                                                    .child("Overview"),
                                            )
                                            .child(
                                                tabs_trigger()
                                                    .test_id("rs-d3-tab-details")
                                                    .value("details")
                                                    .child("Details"),
                                            ),
                                    )
                                    .child(
                                        tabs_content()
                                            .value("overview")
                                            .child(design_text().child("D3 overview panel")),
                                    )
                                    .child(
                                        tabs_content()
                                            .value("details")
                                            .child(design_text().child("D3 details panel")),
                                    ),
                            )
                            // Host-owned nsh_base::tabs() / tab() styled via tabs_style() & tab_style()
                            .child(
                                tabs_style()
                                    .variant(TabsListVariant::Chips)
                                    .apply(
                                        nsh_base::tabs()
                                            .test_id("rs-host-tabs")
                                            .accessibility_label("Host period switcher")
                                            .child(
                                                tab_style()
                                                    .variant(TabsListVariant::Chips)
                                                    .selected(true)
                                                    .apply(
                                                        nsh_base::tab()
                                                            .test_id("rs-host-tab-daily")
                                                            .selected(move || {
                                                                d3_host_tab.get().as_ref()
                                                                    == "daily"
                                                            })
                                                            .on_press(move |_: &()| {
                                                                d3_host_tab.set(SharedString::from(
                                                                    "daily",
                                                                ))
                                                            })
                                                            .child(text("Daily")),
                                                    ),
                                            )
                                            .child(
                                                tab_style()
                                                    .variant(TabsListVariant::Chips)
                                                    .selected(false)
                                                    .apply(
                                                        nsh_base::tab()
                                                            .test_id("rs-host-tab-weekly")
                                                            .selected(move || {
                                                                d3_host_tab.get().as_ref()
                                                                    == "weekly"
                                                            })
                                                            .on_press(move |_: &()| {
                                                                d3_host_tab.set(SharedString::from(
                                                                    "weekly",
                                                                ))
                                                            })
                                                            .child(text("Weekly")),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                collapsible()
                                    .test_id("rs-d3-collapsible")
                                    .open(move || CollapsibleOpen::from(d3_details_open.get()))
                                    .on_open_change(move |next: &bool| d3_details_open.set(*next))
                                    .trigger(
                                        collapsible_trigger()
                                            .test_id("rs-d3-coll-trigger")
                                            .look(CollapsibleTriggerLook::Button)
                                            .open(move || {
                                                CollapsibleOpen::from(d3_details_open.get())
                                            })
                                            .on_open_change(move |next: &bool| {
                                                d3_details_open.set(*next)
                                            })
                                            .label("Build log"),
                                    )
                                    .child(
                                        design_text()
                                            .test_id("rs-d3-coll-body")
                                            .child("Collapsible build log body"),
                                    ),
                            )
                            .child(
                                resizable_panel_group()
                                    .test_id("rs-d3-resizable")
                                    .direction(ResizableDirection::Horizontal)
                                    .handle_accessibility_label("Resize D3 panes")
                                    .handle_test_id("rs-d3-handle")
                                    .with_handle(true)
                                    .app_class("h-20 w-[440px] rounded-md border border-border")
                                    .child(
                                        resizable_panel()
                                            .test_id("rs-d3-pane-left")
                                            .size(px(200.0))
                                            .min_size(px(120.0))
                                            .child(
                                                scroll_area()
                                                    .test_id("rs-d3-scroll")
                                                    .app_class("h-full")
                                                    .content_class("gap-1 p-2")
                                                    .child(design_text().child("Scroll pane item")),
                                            ),
                                    )
                                    .child(
                                        resizable_panel()
                                            .test_id("rs-d3-pane-right")
                                            .min_size(px(120.0))
                                            .child(
                                                view()
                                                    .app_class("p-2")
                                                    .child(design_text().child("Right pane")),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        card_footer().child(
                            design_text()
                                .test_id("rs-d3-summary")
                                .app_class("text-sm text-muted-foreground")
                                .child(text(move || {
                                    format!(
                                        "D3:model={}|tab={}|host={}|bold={}|align={}|open={}",
                                        d3_model
                                            .get()
                                            .as_deref()
                                            .unwrap_or("none"),
                                        d3_tab.get(),
                                        d3_host_tab.get(),
                                        d3_bold.get(),
                                        d3_align.get(),
                                        d3_details_open.get()
                                    )
                                })),
                        ),
                    ),
            )
            // D4 Overlays (`Dialog`, `Sheet`, `Popover`, `DropdownMenu`, `HoverCard`, `Toaster`)
            .child(
                card()
                    .test_id("rs-d4-card")
                    .size(CardSize::Sm)
                    .child(
                        card_header()
                            .child(card_title().child("Overlays & Toaster (D4)"))
                            .child(card_description().child(
                                "Native Dialog, Sheet, Popover, DropdownMenu, HoverCard, and per-engine Toaster.",
                            )),
                    )
                    .child(
                        card_content().child(
                            view()
                                .app_class("flex-row flex-wrap items-center gap-2")
                                .child(
                                    button()
                                        .test_id("rs-d4-open-dialog")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_press(move |_: &()| d4_dialog_open.set(true))
                                        .child("Open dialog"),
                                )
                                .child(
                                    button()
                                        .test_id("rs-d4-open-sheet")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_press(move |_: &()| d4_sheet_open.set(true))
                                        .child("Open sheet"),
                                )
                                .child(
                                    popover()
                                        .test_id("rs-d4-popover")
                                        .trigger(
                                            button()
                                                .test_id("rs-d4-popover-trigger")
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .child("Popover"),
                                        )
                                        .child(
                                            design_text()
                                                .test_id("rs-d4-popover-body")
                                                .child("Pure-Rust popover body"),
                                        ),
                                )
                                .child(
                                    dropdown_menu()
                                        .test_id("rs-d4-menu")
                                        .trigger(
                                            button()
                                                .test_id("rs-d4-menu-trigger")
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .child("Menu"),
                                        )
                                        .child(
                                            dropdown_menu_item()
                                                .test_id("rs-d4-menu-deploy")
                                                .label("Deploy now")
                                                .on_select(move |_: &()| {
                                                    d4_menu_choice.set(SharedString::from("deploy"));
                                                }),
                                        ),
                                )
                                .child(
                                    hover_card()
                                        .test_id("rs-d4-hover")
                                        .open_delay(0.0)
                                        .trigger(
                                            button()
                                                .test_id("rs-d4-hover-trigger")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .child("Hover preview"),
                                        )
                                        .child(design_text().child("Passive hover card")),
                                )
                                .child(
                                    button()
                                        .test_id("rs-d4-toast-btn")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .on_press(move |_: &()| {
                                            let _ = toast_success("Rust gallery toast");
                                        })
                                        .child("Show toast"),
                                ),
                        ),
                    )
                    .child(
                        card_footer().child(
                            design_text()
                                .test_id("rs-d4-summary")
                                .app_class("text-sm text-muted-foreground")
                                .child(text(move || {
                                    format!(
                                        "D4:dlg={}|sheet={}|menu={}|ov={}",
                                        d4_dialog_open.get(),
                                        d4_sheet_open.get(),
                                        d4_menu_choice.get(),
                                        overlay_open()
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
            )
            .child(
                dialog()
                    .dialog_test_id("rs-d4-dialog")
                    .open(d4_dialog_open)
                    .on_open_change(move |&next: &bool| d4_dialog_open.set(next))
                    .child(
                        dialog_header()
                            .child(dialog_title().text("Pure-Rust Dialog"))
                            .child(dialog_description().text("Confirm pure-Rust action.")),
                    )
                    .child(dialog_body().child("Dialog body content."))
                    .child(
                        dialog_footer().child(
                            button()
                                .test_id("rs-d4-dialog-confirm")
                                .on_press(move |_: &()| d4_dialog_open.set(false))
                                .child("OK"),
                        ),
                    ),
            )
            .child(
                sheet()
                    .sheet_test_id("rs-d4-sheet")
                    .side(SheetSide::Right)
                    .open(d4_sheet_open)
                    .accessibility_label("Pure-Rust Sheet")
                    .on_open_change(move |&next: &bool| d4_sheet_open.set(next))
                    .child(sheet_header().child(sheet_title().text("Pure-Rust Sheet")))
                    .child(sheet_content().child(design_text().child("Sheet panel body"))),
            )
            .child(toaster().stack_test_id("rs-d4-toast-stack")),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nsh_core::platform::Os;
    use nsh_core::prelude::{AccessibilityRole, px, size};
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    use super::App;

    #[test]
    fn pure_rust_gallery_renders_and_switches_presets() {
        let mut config = EngineConfig::new(windowed_root::<App>());
        config.viewport = size(px(900.0), px(3100.0));
        config.environment.os = Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:rs-heading").unwrap();
        assert!(app.shows("NSH Design (Rust)"));
        assert!(app.shows("Preset: soft · Presses: 0"));
        assert!(app.shows("D2:nsh-design|cb=false|sw=true|ch=stable"));
        assert!(app.shows(
            "D3:model=openai:default|tab=overview|host=daily|bold=false|align=left|open=false"
        ));
        assert!(app.shows("D4:dlg=false|sheet=false|menu=none|ov=false"));
        assert!(app.shows("OpenAI › Default"));
        assert!(app.shows("D3 overview panel"));
        assert!(app.shows("Scroll pane item"));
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
        assert_eq!(
            app.screen()
                .layout("id:rs-d3-sep-h")
                .unwrap()
                .unwrap()
                .bounds
                .size
                .height
                .0,
            1.0
        );
        assert_eq!(
            app.screen()
                .layout("id:rs-d3-sep-v")
                .unwrap()
                .unwrap()
                .bounds
                .size
                .width
                .0,
            1.0
        );

        app.press("id:rs-primary-btn").unwrap();
        app.wait_for("text:Preset: soft · Presses: 1").unwrap();

        app.press("id:rs-d2-checkbox").unwrap();
        app.press("id:rs-d2-switch").unwrap();
        app.press("id:rs-d2-ch-beta").unwrap();
        app.wait_for("text:D2:nsh-design|cb=true|sw=false|ch=beta")
            .unwrap();

        // Exercise D3 controls (Select, Tabs, host tabs_style/tab_style, Toggle, ToggleGroup, Collapsible)
        app.press("id:rs-d3-select").unwrap();
        app.wait_for("role:option[Mini]").unwrap();
        app.press("role:option[Mini]").unwrap();
        app.press("id:rs-d3-tab-details").unwrap();
        app.press("id:rs-host-tab-weekly").unwrap();
        app.press("id:rs-d3-toggle").unwrap();
        app.press("id:rs-d3-align-right").unwrap();
        app.press("id:rs-d3-coll-trigger").unwrap();
        app.wait_for(
            "text:D3:model=openai:mini|tab=details|host=weekly|bold=true|align=right|open=true",
        )
        .unwrap();
        assert!(app.shows("D3 details panel"));
        assert!(app.shows("Collapsible build log body"));

        // Exercise D4 overlays (Dialog, Sheet, DropdownMenu, Toaster)
        app.press("id:rs-d4-open-dialog").unwrap();
        app.wait_for("id:rs-d4-dialog").unwrap();
        assert!(app.shows("D4:dlg=true|sheet=false|menu=none|ov=true"));
        app.press_key("escape").unwrap();
        app.wait_for_gone("id:rs-d4-dialog", Duration::from_secs(2))
            .unwrap();
        assert!(app.shows("D4:dlg=false|sheet=false|menu=none|ov=false"));

        app.press("id:rs-d4-open-sheet").unwrap();
        app.wait_for("id:rs-d4-sheet").unwrap();
        assert!(app.shows("Sheet panel body"));
        app.press_key("escape").unwrap();
        app.wait_for_gone("id:rs-d4-sheet", Duration::from_secs(2))
            .unwrap();

        app.press("id:rs-d4-menu-trigger").unwrap();
        app.wait_for("id:rs-d4-menu-deploy").unwrap();
        app.press("id:rs-d4-menu-deploy").unwrap();
        app.wait_for("text:D4:dlg=false|sheet=false|menu=deploy|ov=false")
            .unwrap();

        app.press("id:rs-d4-toast-btn").unwrap();
        app.wait_for("text:Rust gallery toast").unwrap();
        assert!(app.shows("D4:dlg=false|sheet=false|menu=deploy|ov=false"));

        // Theme switch preserves D2, D3, and D4 state
        app.press("id:preset-blueprint").unwrap();
        app.wait_for("text:Preset: blueprint · Presses: 1").unwrap();
        assert!(app.shows("D2:nsh-design|cb=true|sw=false|ch=beta"));
        assert!(
            app.shows(
                "D3:model=openai:mini|tab=details|host=weekly|bold=true|align=right|open=true"
            )
        );
        assert!(app.shows("D4:dlg=false|sheet=false|menu=deploy|ov=false"));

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

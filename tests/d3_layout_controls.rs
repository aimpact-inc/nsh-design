//! Headless Rust D3 interactive & layout controls verification suite (`nsh-testing` with
//! `default-features = false`, ZERO QuickJS).
//!
//! Covers all 6 migrated control families (`Tooltip`, `Separator`, `Toggle`/`ToggleGroup`,
//! `Collapsible`/`CollapsibleTrigger`, `ResizablePanelGroup`/`ResizablePanel`/`ResizableHandle`,
//! `ScrollArea` + `scrollbar_theme`), `IconButton` (`dev-ui` parity), pure-layout composite
//! shared recipes (`Item*`, `Empty*`, `Sidebar*`), reduced-motion reveal, keyboard & pointer
//! interaction, disabled states, and theme/locale switching preserving control state.

use std::time::Duration;

use nsh_core::Checked;
use nsh_core::geometry::Axis;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    COLLAPSIBLE_BUTTON_TRIGGER_CLASS, CollapsibleOpen, CollapsibleTriggerLook, DesignStyle,
    DesignTokens, EMPTY_BOX_CLASS, ItemSize, ItemVariant, RESIZABLE_DEFAULT_STEP,
    RESIZABLE_GROUP_CLASS, ResizableDirection, SCROLL_AREA_CLASS, SCROLLBAR_HORIZONTAL_CLASS,
    SCROLLBAR_THUMB_CLASS, SCROLLBAR_VERTICAL_CLASS, SEPARATOR_HORIZONTAL_CLASS,
    SEPARATOR_VERTICAL_CLASS, SeparatorOrientation, SidebarMenuButtonSize, TOOLTIP_BOX_BASE,
    TOOLTIP_SHORTCUT_CLASS, TOOLTIP_TEXT_CLASS, ToggleGroupMode, ToggleGroupValue, TogglePressed,
    ToggleSize, ToggleVariant, UiStrings, apply_design_theme, button, collapsible,
    collapsible_chevron_classes, collapsible_heading_trigger_classes, collapsible_trigger,
    collapsible_trigger_style, empty_box, empty_media_box, icon_button, item_box, item_media_box,
    overlay_open, reset_theme, reset_ui_strings, resizable_handle, resizable_handle_classes,
    resizable_handle_grip_classes, resizable_panel, resizable_panel_group,
    resizable_quiet_handle_classes, resizable_style, scroll_area, scroll_area_style,
    scrollbar_theme, separator, separator_classes, separator_style, set_ui_strings,
    sidebar_menu_button_box, sidebar_menu_button_text, toggle, toggle_box_classes,
    toggle_foreground, toggle_group, toggle_group_classes, toggle_group_style, toggle_style,
    toggle_text_classes, tooltip, tooltip_box, tooltip_bubble, tooltip_shortcut, tooltip_style,
    tooltip_text,
};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless, windowed_root};

fn desktop_config<C: Component>(os: Os, dark: bool, reduce_motion: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(900.0));
    config.environment.os = os;
    config.environment.idiom = Idiom::Desktop;
    config.environment.reduce_motion = reduce_motion;
    config.environment.color_scheme = if dark {
        nsh_core::platform::ColorScheme::Dark
    } else {
        nsh_core::platform::ColorScheme::Light
    };
    config
}

fn desktop_manual_clock_config<C: Component>(
    os: Os,
    dark: bool,
    reduce_motion: bool,
) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = desktop_config::<C>(os, dark, reduce_motion);
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    config
}

fn layout_size(app: &Headless, selector: &str) -> (f32, f32) {
    let l = app
        .screen()
        .layout(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("missing layout for {selector}"));
    (l.bounds.size.width.0.round(), l.bounds.size.height.0.round())
}

fn track_focus(slot: Signal<&'static str>, name: &'static str) -> ElementRef {
    let r = element_ref();
    r.on_focus_in(move || slot.set(name));
    r
}

fn shows_sub(app: &Headless, needle: &str) -> bool {
    app.screen().texts().iter().any(|t| t.contains(needle))
}

fn is_mounted_in_tree(app: &Headless, test_id: &str) -> bool {
    app.screen()
        .layout_nodes()
        .iter()
        .any(|node| node.test_id.as_deref() == Some(test_id))
}

// ---------------------------------------------------------------------------
// 1. Native module web splitting, pure recipes, builders & scrollbar_theme
// ---------------------------------------------------------------------------

#[test]
fn native_module_web_split_includes_all_d3_layout_controls_and_icon_button() {
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].specifier(), Some("nsh-design/native"));

    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Tooltip",
        "Separator",
        "Toggle",
        "ToggleGroup",
        "Collapsible",
        "CollapsibleTrigger",
        "ResizablePanelGroup",
        "ResizablePanel",
        "ResizableHandle",
        "ScrollArea",
        "IconButton",
    ] {
        assert!(
            parts.contains(&expected),
            "missing split part `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn d3_recipes_typed_builders_and_scrollbar_theme_match_contracts() {
    // Tooltip recipes & builder.
    assert!(tooltip_box().contains(TOOLTIP_BOX_BASE));
    assert!(tooltip_box().contains("motion-reduce:transition-none"));
    assert_eq!(tooltip_text(), TOOLTIP_TEXT_CLASS);
    assert_eq!(tooltip_shortcut(), TOOLTIP_SHORTCUT_CLASS);
    assert_eq!(tooltip_style().class(), tooltip_box());
    assert_eq!(tooltip_style().text_class(), TOOLTIP_TEXT_CLASS);
    assert_eq!(tooltip_style().shortcut_class(), TOOLTIP_SHORTCUT_CLASS);
    assert_eq!(tooltip_style().hidden_class(), "opacity-0 scale-95");

    // Separator recipes & builder.
    assert_eq!(
        separator_classes(SeparatorOrientation::Horizontal),
        SEPARATOR_HORIZONTAL_CLASS
    );
    assert_eq!(
        separator_classes(SeparatorOrientation::Vertical),
        SEPARATOR_VERTICAL_CLASS
    );
    assert_eq!(
        separator_style().horizontal().class(),
        SEPARATOR_HORIZONTAL_CLASS
    );
    assert_eq!(
        separator_style().vertical().class(),
        SEPARATOR_VERTICAL_CLASS
    );

    // Toggle & ToggleGroup recipes & builders.
    let outline_pressed = toggle_box_classes(ToggleVariant::Outline, ToggleSize::Lg, true);
    assert!(outline_pressed.contains("border border-input"));
    assert!(outline_pressed.contains("bg-accent"));
    assert!(outline_pressed.contains("h-10 min-w-10 px-2.5"));
    assert!(outline_pressed.contains("disabled:opacity-50"));
    assert_eq!(toggle_foreground(false), "text-foreground");
    assert_eq!(toggle_foreground(true), "text-accent-foreground");
    assert_eq!(
        toggle_text_classes(true),
        "text-sm font-medium text-accent-foreground"
    );
    assert_eq!(
        toggle_style()
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Lg)
            .pressed(true)
            .class(),
        outline_pressed
    );
    assert_eq!(toggle_group_classes(None), "flex-row items-center gap-1");
    assert_eq!(
        toggle_group_classes(Some(Axis::Vertical)),
        "flex-col items-center gap-1"
    );
    assert_eq!(
        toggle_group_style().axis(Some(Axis::Vertical)).class(),
        "flex-col items-center gap-1"
    );

    // CollapsibleTrigger recipes & builder.
    assert!(collapsible_chevron_classes(CollapsibleTriggerLook::Button, true).contains("rotate-90"));
    assert!(
        !collapsible_chevron_classes(CollapsibleTriggerLook::Button, false).contains("rotate-90")
    );
    assert!(
        collapsible_chevron_classes(CollapsibleTriggerLook::Heading, false).contains("-rotate-90")
    );
    assert!(
        !collapsible_chevron_classes(CollapsibleTriggerLook::Heading, true).contains("-rotate-90")
    );
    assert!(collapsible_heading_trigger_classes().contains("h-6"));
    assert_eq!(
        collapsible_trigger_style()
            .look(CollapsibleTriggerLook::Button)
            .box_class(),
        COLLAPSIBLE_BUTTON_TRIGGER_CLASS
    );
    assert_eq!(
        collapsible_trigger_style()
            .look(CollapsibleTriggerLook::Heading)
            .chevron_icon_name(),
        "chevron-down"
    );

    // Resizable recipes & builder.
    assert_eq!(RESIZABLE_GROUP_CLASS, "flex-1");
    assert_eq!(RESIZABLE_DEFAULT_STEP, px(10.0));
    assert!(resizable_handle_classes(ResizableDirection::Horizontal).contains("w-px"));
    assert!(resizable_handle_classes(ResizableDirection::Vertical).contains("h-px"));
    assert!(resizable_handle_classes(ResizableDirection::Horizontal).contains("group-hover:bg-ring"));
    // A quiet line is drawn only while it is used.
    let quiet = resizable_quiet_handle_classes(ResizableDirection::Horizontal);
    assert!(quiet.contains("w-px") && !quiet.contains("bg-border"));
    assert!(quiet.contains("group-hover:bg-ring") && quiet.contains("group-focus-visible:bg-ring"));
    assert!(resizable_handle_grip_classes(ResizableDirection::Horizontal).contains("h-4 w-3"));
    assert!(resizable_handle_grip_classes(ResizableDirection::Vertical).contains("h-3 w-4"));
    assert_eq!(
        resizable_style()
            .direction(ResizableDirection::Vertical)
            .handle_class(),
        resizable_handle_classes(ResizableDirection::Vertical)
    );

    // ScrollArea recipes, builder & exact scrollbarTheme parity.
    assert_eq!(scroll_area_style().class(), SCROLL_AREA_CLASS);
    assert_eq!(
        scroll_area_style().vertical_track_class(),
        SCROLLBAR_VERTICAL_CLASS
    );
    assert_eq!(
        scroll_area_style().horizontal_track_class(),
        SCROLLBAR_HORIZONTAL_CLASS
    );
    assert_eq!(scroll_area_style().thumb_class(), SCROLLBAR_THUMB_CLASS);
    let theme = scrollbar_theme();
    let v = theme.vertical.expect("vertical scrollbar look");
    let h = theme.horizontal.expect("horizontal scrollbar look");
    assert_eq!(v.class.as_deref(), Some("w-2.5 p-px"));
    assert_eq!(v.thumb_class.as_deref(), Some("rounded-full bg-border"));
    assert_eq!(h.class.as_deref(), Some("h-2.5 p-px"));
    assert_eq!(h.thumb_class.as_deref(), Some("rounded-full bg-border"));

    // Shared pure-layout composite recipes (Item*, Empty*, Sidebar*).
    let warn_item = item_box(ItemVariant::Warning, ItemSize::Sm, true, true, false);
    assert!(warn_item.contains("border-warning-text"));
    assert!(warn_item.contains("gap-2.5 px-4 py-3"));
    assert!(warn_item.contains("bg-accent"));
    assert!(item_media_box(true).contains("size-8"));
    assert_eq!(empty_box(), EMPTY_BOX_CLASS);
    // The frame is the caller's to ask for.
    assert!(!empty_box().split(' ').any(|class| class == "border"));
    assert!(empty_media_box(true).contains("size-10"));
    let sb = sidebar_menu_button_box(SidebarMenuButtonSize::Lg, true, true);
    assert!(sb.contains("h-12"));
    assert!(sb.contains("bg-sidebar-accent"));
    assert!(sb.contains("opacity-50"));
    assert!(
        sidebar_menu_button_text(SidebarMenuButtonSize::Sm, true)
            .contains("text-xs font-medium text-sidebar-accent-foreground")
    );

    // Value wrapper conversions.
    assert_eq!(TogglePressed::from(true), TogglePressed::Controlled(true));
    assert_eq!(TogglePressed::from(None), TogglePressed::Uncontrolled);
    assert_eq!(
        ToggleGroupValue::from("bold"),
        ToggleGroupValue::Controlled(vec![SharedString::from("bold")])
    );
    assert_eq!(
        ToggleGroupValue::from(""),
        ToggleGroupValue::Controlled(vec![])
    );
    assert_eq!(
        ToggleGroupValue::from(vec!["a", "b"]),
        ToggleGroupValue::Controlled(vec![SharedString::from("a"), SharedString::from("b")])
    );
    assert_eq!(
        CollapsibleOpen::from(false),
        CollapsibleOpen::Controlled(false)
    );
    assert_eq!(CollapsibleOpen::from(None), CollapsibleOpen::Uncontrolled);
}

// ---------------------------------------------------------------------------
// 2. Tooltip: hover + keyboard focus, zero extra focus stop, reduced motion
// ---------------------------------------------------------------------------

#[component]
fn TooltipFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let open_events = signal(0usize);
    let close_events = signal(0usize);
    let focused = signal("none");

    let trigger_ref = track_focus(focused, "tip-trigger");
    let second_ref = track_focus(focused, "disabled-tip-trigger");
    let direct_ref = track_focus(focused, "direct-bubble-trigger");

    view()
        .app_class("flex-1 gap-6 bg-background p-12")
        .child(
            view()
                .app_class("flex-row items-center gap-6")
                .child(
                    tooltip()
                        .test_id("tip-wrap")
                        .bubble_test_id("tip-bubble")
                        .content("Copy link")
                        .shortcut("⌘C")
                        .placement(Placement::Bottom)
                        .delay(200.0)
                        .on_open(move |_: &()| open_events.update(|n| *n += 1))
                        .on_close(move |_: &()| close_events.update(|n| *n += 1))
                        .child(
                            button()
                                .test_id("tip-trigger")
                                .element_ref(&trigger_ref)
                                .child("Copy"),
                        ),
                )
                .child(
                    tooltip()
                        .test_id("disabled-tip-wrap")
                        .content("Hidden tip")
                        .disabled(true)
                        .delay(50.0)
                        .child(
                            button()
                                .test_id("disabled-tip-trigger")
                                .element_ref(&second_ref)
                                .child("Quiet"),
                        ),
                )
                .child(
                    button()
                        .test_id("direct-bubble-trigger")
                        .element_ref(&direct_ref)
                        .tooltip(tooltip_bubble("Direct bubble", Some(SharedString::from("⌘D"))))
                        .child("Direct"),
                ),
        )
        .child(text(move || {
            format!(
                "TipLog:focus={}|open={}|close={}|overlay={}",
                focused.get(),
                open_events.get(),
                close_events.get(),
                overlay_open()
            )
        }))
}

#[test]
fn tooltip_shows_on_keyboard_focus_without_extra_stop_and_on_hover() {
    // Linux desktop enables keyboard-focus tooltips (WAI-ARIA / WinUI policy) as well as hover.
    let mut app = Headless::start(desktop_manual_clock_config::<TooltipFixture>(
        Os::Linux,
        false,
        false,
    ))
    .expect("start tooltip fixture");
    app.first_render().expect("first render");

    // Tooltip starts hidden and never registers with overlay_open().
    assert!(!app.shows("Copy link"));
    assert!(!app.shows("⌘C"));
    assert!(app.shows("TipLog:focus=none|open=0|close=0|overlay=false"));

    // First Tab lands DIRECTLY on the wrapped trigger button — wrapper adds ZERO extra Tab stop!
    app.press_key("Tab").unwrap();
    assert!(
        shows_sub(&app, "TipLog:focus=tip-trigger|"),
        "Tooltip wrapper must not insert an extra Tab focus stop before its trigger"
    );
    app.wait_for("text:Copy link").unwrap();
    assert!(app.shows("⌘C"));
    assert!(
        shows_sub(&app, "open=1|close=0|overlay=false"),
        "Tooltip must not register with overlay_open()"
    );

    // Next Tab moves directly to the second trigger (disabled tooltip never shows).
    app.press_key("Tab").unwrap();
    assert!(shows_sub(&app, "TipLog:focus=disabled-tip-trigger|"));
    app.fast_forward(Duration::from_millis(250)).unwrap();
    assert!(!app.shows("Copy link"));
    assert!(!app.shows("Hidden tip"));

    // Next Tab reaches direct tooltip_bubble trigger and shows its content + shortcut.
    app.press_key("Tab").unwrap();
    assert!(shows_sub(&app, "TipLog:focus=direct-bubble-trigger|"));
    app.wait_for("text:Direct bubble").unwrap();
    assert!(app.shows("⌘D"));

    // Hover over disabled tooltip trigger never shows tip.
    app.hover("id:disabled-tip-trigger").unwrap();
    app.fast_forward(Duration::from_millis(250)).unwrap();
    assert!(!app.shows("Hidden tip"));

    // Hover over primary trigger shows tooltip after delay.
    app.hover("id:tip-trigger").unwrap();
    app.fast_forward(Duration::from_millis(260)).unwrap();
    assert!(app.shows("Copy link"));
    assert!(app.shows("⌘C"));
}

#[test]
fn tooltip_respects_reduced_motion_immediate_hide() {
    let mut app = Headless::start(desktop_config::<TooltipFixture>(Os::Linux, false, true))
        .expect("start reduced-motion tooltip fixture");
    app.first_render().expect("first render");

    // Keyboard focus opens immediately.
    app.press_key("Tab").unwrap();
    assert!(app.shows("Copy link"));

    // Moving focus away closes immediately under reduced motion (no exit animation wait!).
    app.press_key("Tab").unwrap();
    assert!(
        !app.shows("Copy link"),
        "under reduce_motion tooltip must hide immediately without waiting for exit transition"
    );
    assert!(shows_sub(&app, "open=1|close=1|overlay=false"));
}

// ---------------------------------------------------------------------------
// 3. Separator: horizontal/vertical, decorative/semantic, sidebar w-auto
// ---------------------------------------------------------------------------

#[component]
fn SeparatorFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(
            view()
                .w(px(300.0))
                .app_class("gap-2")
                .child(separator().test_id("sep-h"))
                .child(
                    separator()
                        .test_id("sep-semantic")
                        .decorative(false)
                        .orientation(SeparatorOrientation::Horizontal),
                )
                .child(
                    separator()
                        .test_id("sep-sidebar")
                        .app_class("mx-2 w-auto bg-sidebar-border"),
                )
                .child(
                    separator_style()
                        .horizontal()
                        .apply(view().test_id("sep-host-styled")),
                ),
        )
        .child(
            view()
                .h(px(80.0))
                .app_class("flex-row items-stretch gap-2")
                .child(
                    separator()
                        .test_id("sep-v")
                        .orientation(SeparatorOrientation::Vertical),
                )
                .child(
                    separator()
                        .test_id("sep-v-semantic")
                        .orientation(SeparatorOrientation::Vertical)
                        .decorative(false),
                ),
        )
}

#[test]
fn separator_orientations_accessibility_and_sidebar_override() {
    let mut app = Headless::start(desktop_config::<SeparatorFixture>(Os::MacOs, false, false))
        .expect("start separator fixture");
    app.first_render().expect("first render");

    assert_eq!(layout_size(&app, "id:sep-h"), (300.0, 1.0));
    assert_eq!(layout_size(&app, "id:sep-host-styled"), (300.0, 1.0));
    assert_eq!(layout_size(&app, "id:sep-v"), (1.0, 80.0));

    // SidebarSeparator uses `<Separator class="mx-2 w-auto bg-sidebar-border" />` -> 300 - 16 = 284 pt.
    assert_eq!(
        layout_size(&app, "id:sep-sidebar"),
        (284.0, 1.0),
        "w-auto + mx-2 must override w-full inside flex column"
    );

    // Decorative separators are hidden from assistive technology; semantic ones expose orientation.
    assert!(
        app.screen().accessibility(Some("id:sep-h")).unwrap().is_none(),
        "decorative horizontal Separator must be hidden from accessibility tree"
    );
    assert!(
        app.screen().accessibility(Some("id:sep-v")).unwrap().is_none(),
        "decorative vertical Separator must be hidden from accessibility tree"
    );
    assert!(
        app.screen()
            .accessibility(Some("id:sep-semantic"))
            .unwrap()
            .is_some()
    );
    assert_eq!(
        app.screen()
            .accessibility_orientation("id:sep-semantic")
            .unwrap(),
        Some(Axis::Horizontal)
    );
    assert_eq!(
        app.screen()
            .accessibility_orientation("id:sep-v-semantic")
            .unwrap(),
        Some(Axis::Vertical)
    );
}

// ---------------------------------------------------------------------------
// 4. Toggle & ToggleGroup: controlled/uncontrolled, single/multiple,
//    disabled, roving keyboard, single-delivery, theme/locale preservation
// ---------------------------------------------------------------------------

#[component]
fn ToggleFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let ctrl_pressed = signal(false);
    let ctrl_events = signal(0usize);
    let ctrl_last = signal(false);

    let unctrl_events = signal(0usize);
    let unctrl_last = signal(false);

    let single_events = signal(0usize);
    let single_last = signal(String::new());

    let multi_events = signal(0usize);
    let multi_last = signal(String::new());

    let ctrl_group_val = signal(Vec::<SharedString>::new());
    let ctrl_group_events = signal(0usize);
    let ctrl_group_req = signal(String::new());

    let disabled_events = signal(0usize);
    let brand_name = signal("soft");
    let locale_name = signal("en");
    let focused = signal("none");

    let s_left_ref = track_focus(focused, "tg-s-left");
    let s_right_ref = track_focus(focused, "tg-s-right");

    view()
        .test_id("toggle-page")
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                // Controlled standalone Toggle (does NOT auto-mutate on press until commit button)
                .child(
                    toggle()
                        .test_id("tog-ctrl")
                        .pressed(move || TogglePressed::Controlled(ctrl_pressed.get()))
                        .variant(ToggleVariant::Outline)
                        .on_pressed_change(move |&next: &bool| {
                            ctrl_events.update(|n| *n += 1);
                            ctrl_last.set(next);
                        })
                        .child("Controlled"),
                )
                .child(
                    button()
                        .test_id("commit-ctrl")
                        .on_press(move |_: &()| ctrl_pressed.set(ctrl_last.get_untracked()))
                        .child("Commit ctrl"),
                )
                // Uncontrolled standalone Toggle
                .child(
                    toggle()
                        .test_id("tog-unctrl")
                        .default_pressed(false)
                        .size(ToggleSize::Sm)
                        .on_pressed_change(move |&next: &bool| {
                            unctrl_events.update(|n| *n += 1);
                            unctrl_last.set(next);
                        })
                        .child("Uncontrolled"),
                )
                // Standalone disabled Toggle
                .child(
                    toggle()
                        .test_id("tog-disabled")
                        .disabled(true)
                        .on_pressed_change(move |_: &bool| disabled_events.update(|n| *n += 1))
                        .child("Disabled"),
                ),
        )
        // Single-mode uncontrolled ToggleGroup with a middle disabled item for roving focus test
        .child(
            toggle_group()
                .test_id("tg-single")
                .mode(ToggleGroupMode::Single)
                .axis(Axis::Horizontal)
                .default_value("left")
                .accessibility_label("Alignment")
                .on_value_change(move |values: &Vec<SharedString>| {
                    single_events.update(|n| *n += 1);
                    single_last.set(
                        values
                            .iter()
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(","),
                    );
                })
                .child(
                    toggle()
                        .test_id("tg-s-left")
                        .element_ref(&s_left_ref)
                        .value("left")
                        .child("Left"),
                )
                .child(
                    toggle()
                        .test_id("tg-s-mid")
                        .value("mid")
                        .disabled(true)
                        .child("Mid"),
                )
                .child(
                    toggle()
                        .test_id("tg-s-right")
                        .element_ref(&s_right_ref)
                        .value("right")
                        .child("Right"),
                ),
        )
        // Multiple-mode uncontrolled ToggleGroup
        .child(
            toggle_group()
                .test_id("tg-multi")
                .mode(ToggleGroupMode::Multiple)
                .axis(Axis::Horizontal)
                .variant(ToggleVariant::Outline)
                .on_value_change(move |values: &Vec<SharedString>| {
                    multi_events.update(|n| *n += 1);
                    multi_last.set(
                        values
                            .iter()
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(","),
                    );
                })
                .child(toggle().test_id("tg-m-bold").value("bold").child("B"))
                .child(toggle().test_id("tg-m-italic").value("italic").child("I"))
                .child(toggle().test_id("tg-m-under").value("underline").child("U")),
        )
        // Controlled ToggleGroup starting empty (mirrors TSX `value={undefined}` -> Controlled([]))
        .child(
            view()
                .app_class("flex-row items-center gap-2")
                .child(
                    toggle_group()
                        .test_id("tg-ctrl")
                        .mode(ToggleGroupMode::Single)
                        .value(move || ToggleGroupValue::Controlled(ctrl_group_val.get()))
                        .on_value_change(move |values: &Vec<SharedString>| {
                            ctrl_group_events.update(|n| *n += 1);
                            ctrl_group_req.set(
                                values
                                    .iter()
                                    .map(|s| s.as_str())
                                    .collect::<Vec<_>>()
                                    .join(","),
                            );
                        })
                        .child(toggle().test_id("tg-c-a").value("a").child("A"))
                        .child(toggle().test_id("tg-c-b").value("b").child("B")),
                )
                .child(
                    button()
                        .test_id("commit-ctrl-group")
                        .on_press(move |_: &()| {
                            let req = ctrl_group_req.get_untracked();
                            ctrl_group_val.set(if req.is_empty() {
                                vec![]
                            } else {
                                vec![SharedString::from(req)]
                            });
                        })
                        .child("Commit group"),
                ),
        )
        // Group-wide disabled ToggleGroup
        .child(
            toggle_group()
                .test_id("tg-disabled")
                .disabled(true)
                .on_value_change(move |_: &Vec<SharedString>| disabled_events.update(|n| *n += 1))
                .child(toggle().test_id("tg-d-1").value("d1").child("D1"))
                .child(toggle().test_id("tg-d-2").value("d2").child("D2")),
        )
        // Theme & locale controls
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("switch-blueprint")
                        .on_press(move |_: &()| {
                            let _ = apply_design_theme(
                                DesignStyle::Blueprint,
                                std::iter::empty::<DesignTokens>(),
                            );
                            brand_name.set("blueprint");
                        })
                        .child("Blueprint"),
                )
                .child(
                    button()
                        .test_id("switch-locale")
                        .on_press(move |_: &()| {
                            set_ui_strings(UiStrings::new(
                                "关闭",
                                "加载中",
                                "请选择",
                                |title| format!("关闭 {title}"),
                            ));
                            locale_name.set("zh");
                        })
                        .child("Zh"),
                )
                .child(
                    button()
                        .test_id("reset-env")
                        .on_press(move |_: &()| {
                            reset_theme();
                            reset_ui_strings();
                            brand_name.set("soft");
                            locale_name.set("en");
                        })
                        .child("Reset"),
                ),
        )
        .child(text(move || {
            format!(
                "Tog:f={}|c={}({})|u={}({})|s={}({})|m={}({})|cg={}({})|dis={}|brand={}|loc={}",
                focused.get(),
                ctrl_events.get(),
                ctrl_last.get(),
                unctrl_events.get(),
                unctrl_last.get(),
                single_events.get(),
                single_last.get(),
                multi_events.get(),
                multi_last.get(),
                ctrl_group_events.get(),
                ctrl_group_req.get(),
                disabled_events.get(),
                brand_name.get(),
                locale_name.get(),
            )
        }))
}

#[test]
fn toggle_and_toggle_group_modes_keyboard_disabled_and_theme_locale_preservation() {
    let mut app = Headless::start(desktop_config::<ToggleFixture>(Os::MacOs, false, false))
        .expect("start toggle fixture");
    app.first_render().expect("first render");

    // 1. Controlled standalone toggle stays controlled until caller commits.
    assert_eq!(
        app.screen().accessibility_state("id:tog-ctrl").unwrap().pressed,
        Some(Checked::False)
    );
    app.press("id:tog-ctrl").unwrap();
    assert!(shows_sub(&app, "c=1(true)"));
    assert_eq!(
        app.screen().accessibility_state("id:tog-ctrl").unwrap().pressed,
        Some(Checked::False),
        "controlled Toggle must not mutate internal state without prop update"
    );
    app.press("id:commit-ctrl").unwrap();
    assert_eq!(
        app.screen().accessibility_state("id:tog-ctrl").unwrap().pressed,
        Some(Checked::True)
    );

    // 2. Uncontrolled standalone toggle updates internally with single delivery.
    assert_eq!(
        app.screen().accessibility_state("id:tog-unctrl").unwrap().pressed,
        Some(Checked::False)
    );
    app.press("id:tog-unctrl").unwrap();
    assert!(shows_sub(&app, "u=1(true)"));
    assert_eq!(
        app.screen().accessibility_state("id:tog-unctrl").unwrap().pressed,
        Some(Checked::True)
    );
    app.press("id:tog-unctrl").unwrap();
    assert!(shows_sub(&app, "u=2(false)"));
    assert_eq!(
        app.screen().accessibility_state("id:tog-unctrl").unwrap().pressed,
        Some(Checked::False)
    );

    // 3. Single-mode ToggleGroup: starts at default_value="left", pressing right switches,
    // pressing right again clears selection.
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-left").unwrap().pressed,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::False)
    );
    app.press("id:tg-s-right").unwrap();
    assert!(shows_sub(&app, "s=1(right)"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-left").unwrap().pressed,
        Some(Checked::False)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::True)
    );
    app.press("id:tg-s-right").unwrap();
    assert!(shows_sub(&app, "s=2()"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::False)
    );

    // 4. Multiple-mode ToggleGroup: independent multi-selection.
    app.press("id:tg-m-bold").unwrap();
    assert!(shows_sub(&app, "m=1(bold)"));
    app.press("id:tg-m-italic").unwrap();
    assert!(shows_sub(&app, "m=2(bold,italic)"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-bold").unwrap().pressed,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-italic").unwrap().pressed,
        Some(Checked::True)
    );
    app.press("id:tg-m-bold").unwrap();
    assert!(shows_sub(&app, "m=3(italic)"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-bold").unwrap().pressed,
        Some(Checked::False)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-italic").unwrap().pressed,
        Some(Checked::True)
    );

    // 5. Controlled ToggleGroup starting empty does not self-mutate until committed.
    app.press("id:tg-c-a").unwrap();
    assert!(shows_sub(&app, "cg=1(a)"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-c-a").unwrap().pressed,
        Some(Checked::False)
    );
    app.press("id:commit-ctrl-group").unwrap();
    assert_eq!(
        app.screen().accessibility_state("id:tg-c-a").unwrap().pressed,
        Some(Checked::True)
    );

    // 6. Disabled standalone toggle and disabled ToggleGroup suppress presses.
    assert!(app.screen().accessibility_state("id:tog-disabled").unwrap().disabled);
    assert!(app.screen().accessibility_state("id:tg-d-1").unwrap().disabled);
    let _ = app.press("id:tog-disabled");
    let _ = app.press("id:tg-d-1");
    let _ = app.press("id:tg-s-mid");
    assert!(shows_sub(&app, "dis=0"));

    // 7. Keyboard roving focus in ToggleGroup + Space activation.
    // Re-select left in tg-single so Tab enters at tg-s-left, then Right skips disabled mid to right!
    app.press("id:tg-s-left").unwrap();
    assert!(shows_sub(&app, "s=3(left)"));

    // Tab until we reach tg-single (one Tab stop for the group, entering on the pressed toggle).
    let mut reached = false;
    for _ in 0..12 {
        app.press_key("Tab").unwrap();
        if shows_sub(&app, "Tog:f=tg-s-left|") {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab must enter ToggleGroup at the pressed toggle");

    // Arrow Right skips disabled middle toggle and focuses right WITHOUT pressing it.
    app.press_key("right").unwrap();
    assert!(
        shows_sub(&app, "Tog:f=tg-s-right|"),
        "Right arrow must skip disabled toggle and focus right"
    );
    assert!(
        shows_sub(&app, "s=3(left)"),
        "Arrow navigation in ToggleGroup must not activate toggles"
    );

    // Space activates focused toggle with single-delivery change!
    app.press_key("space").unwrap();
    assert!(shows_sub(&app, "s=4(right)"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::True)
    );

    // 8. Theme + dark mode + locale switches preserve ToggleGroup selection!
    let light_bg = app
        .screen()
        .view_style("id:toggle-page")
        .unwrap()
        .unwrap()
        .background_color;
    app.press("id:switch-blueprint").unwrap();
    app.press("id:switch-locale").unwrap();
    app.set_environment("to-dark", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    let dark_bg = app
        .screen()
        .view_style("id:toggle-page")
        .unwrap()
        .unwrap()
        .background_color;
    assert_ne!(light_bg, dark_bg);
    assert!(shows_sub(&app, "brand=blueprint|loc=zh"));

    // Selection survived Blueprint + Dark + Chinese locale switch!
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-italic").unwrap().pressed,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-c-a").unwrap().pressed,
        Some(Checked::True)
    );

    // Reset theme & locale back to Soft Light English; selection still holds.
    app.set_environment("to-light", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Light;
    })
    .unwrap();
    app.press("id:reset-env").unwrap();
    assert!(shows_sub(&app, "brand=soft|loc=en"));
    assert_eq!(
        app.screen().accessibility_state("id:tg-s-right").unwrap().pressed,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility_state("id:tg-m-italic").unwrap().pressed,
        Some(Checked::True)
    );
}

// ---------------------------------------------------------------------------
// 5. Collapsible & CollapsibleTrigger: controlled/uncontrolled, looks,
//    pointer & keyboard toggle, reduced-motion reveal, theme/locale preservation
// ---------------------------------------------------------------------------

#[component]
fn CollapsibleFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let unctrl_events = signal(0usize);
    let unctrl_last = signal(false);

    let ctrl_open = signal(false);
    let ctrl_events = signal(0usize);
    let ctrl_req = signal(false);

    let heading_events = signal(0usize);
    let disabled_events = signal(0usize);
    let focused = signal("none");
    let unctrl_trigger_ref = track_focus(focused, "col-unctrl-trigger");

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        // 1. Uncontrolled Collapsible with default button trigger (context-connected)
        .child(
            collapsible()
                .test_id("col-unctrl")
                .default_open(false)
                .on_open_change(move |&open: &bool| {
                    unctrl_events.update(|n| *n += 1);
                    unctrl_last.set(open);
                })
                .trigger(
                    collapsible_trigger()
                        .test_id("col-unctrl-trigger")
                        .element_ref(&unctrl_trigger_ref)
                        .label("Details"),
                )
                .child(text("Uncontrolled details body").test_id("col-unctrl-body")),
        )
        // 2. Controlled Collapsible (explicit open on both Collapsible and CollapsibleTrigger)
        .child(
            view()
                .app_class("gap-2")
                .child(
                    collapsible()
                        .test_id("col-ctrl")
                        .open(move || CollapsibleOpen::Controlled(ctrl_open.get()))
                        .trigger(
                            collapsible_trigger()
                                .test_id("col-ctrl-trigger")
                                .open(move || CollapsibleOpen::Controlled(ctrl_open.get()))
                                .label("Controlled section")
                                .on_open_change(move |&next: &bool| {
                                    ctrl_events.update(|n| *n += 1);
                                    ctrl_req.set(next);
                                }),
                        )
                        .child(text("Controlled secret body").test_id("col-ctrl-body")),
                )
                .child(
                    button()
                        .test_id("commit-col-ctrl")
                        .on_press(move |_: &()| ctrl_open.set(ctrl_req.get_untracked()))
                        .child("Commit collapsible"),
                ),
        )
        // 3. Heading look trigger (sidebar group heading)
        .child(
            collapsible()
                .test_id("col-heading")
                .default_open(true)
                .on_open_change(move |_: &bool| heading_events.update(|n| *n += 1))
                .trigger(
                    collapsible_trigger()
                        .test_id("col-heading-trigger")
                        .look(CollapsibleTriggerLook::Heading)
                        .label("Working · 2"),
                )
                .child(text("Sidebar group items").test_id("col-heading-body")),
        )
        // 4. Disabled collapsible
        .child(
            collapsible()
                .test_id("col-disabled")
                .disabled(true)
                .on_open_change(move |_: &bool| disabled_events.update(|n| *n += 1))
                .trigger(
                    collapsible_trigger()
                        .test_id("col-disabled-trigger")
                        .label("Locked section"),
                )
                .child(text("Never revealed").test_id("col-disabled-body")),
        )
        .child(
            button()
                .test_id("col-switch-theme")
                .on_press(|_: &()| {
                    let _ = apply_design_theme(
                        DesignStyle::Studio,
                        std::iter::empty::<DesignTokens>(),
                    );
                    set_ui_strings(UiStrings::new(
                        "关闭",
                        "加载中",
                        "请选择",
                        |title| format!("关闭 {title}"),
                    ));
                })
                .child("Switch theme"),
        )
        .child(text(move || {
            format!(
                "Col:f={}|u={}({})|c={}({})|h={}|dis={}",
                focused.get(),
                unctrl_events.get(),
                unctrl_last.get(),
                ctrl_events.get(),
                ctrl_req.get(),
                heading_events.get(),
                disabled_events.get(),
            )
        }))
}

#[test]
fn collapsible_controlled_uncontrolled_keyboard_disabled_and_normal_reveal() {
    let mut app = Headless::start(desktop_manual_clock_config::<CollapsibleFixture>(
        Os::MacOs,
        false,
        false,
    ))
    .expect("start collapsible fixture");
    app.first_render().expect("first render");

    // 1. Uncontrolled starts closed and detached from tree.
    assert_eq!(
        app.screen()
            .accessibility_state("id:col-unctrl-trigger")
            .unwrap()
            .expanded,
        Some(false)
    );
    assert!(!app.shows("Uncontrolled details body"));
    assert!(!is_mounted_in_tree(&app, "col-unctrl-body"));

    // Pointer press opens with single delivery.
    app.press("id:col-unctrl-trigger").unwrap();
    assert!(shows_sub(&app, "u=1(true)"));
    assert_eq!(
        app.screen()
            .accessibility_state("id:col-unctrl-trigger")
            .unwrap()
            .expanded,
        Some(true)
    );
    assert!(app.shows("Uncontrolled details body"));
    assert!(is_mounted_in_tree(&app, "col-unctrl-body"));

    // Theme + dark + locale switch keeps Collapsible open!
    app.press("id:col-switch-theme").unwrap();
    app.set_environment("col-dark", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    assert!(app.shows("Uncontrolled details body"));
    assert_eq!(
        app.screen()
            .accessibility_state("id:col-unctrl-trigger")
            .unwrap()
            .expanded,
        Some(true)
    );

    // Normal motion reveal: closing clips content to 0 height immediately while keeping its node
    // attached during the closing spring reveal, then cleanly detaches once the timer finishes.
    app.press("id:col-unctrl-trigger").unwrap();
    assert!(shows_sub(&app, "u=2(false)"));
    assert_eq!(
        app.screen()
            .accessibility_state("id:col-unctrl-trigger")
            .unwrap()
            .expanded,
        Some(false)
    );
    assert!(!app.shows("Uncontrolled details body"));
    assert!(
        is_mounted_in_tree(&app, "col-unctrl-body"),
        "normal-motion reveal must keep body attached in tree while closing spring runs"
    );
    app.fast_forward(Duration::from_millis(600)).unwrap();
    assert!(
        !is_mounted_in_tree(&app, "col-unctrl-body"),
        "normal-motion reveal must detach body once spring settle timer finishes"
    );

    // 2. Keyboard activation via Tab + Space / Return.
    let mut reached = false;
    for _ in 0..8 {
        app.press_key("Tab").unwrap();
        if shows_sub(&app, "Col:f=col-unctrl-trigger|") {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab must focus CollapsibleTrigger");
    app.press_key("space").unwrap();
    assert!(shows_sub(&app, "u=3(true)"));
    assert!(app.shows("Uncontrolled details body"));
    assert!(is_mounted_in_tree(&app, "col-unctrl-body"));
    app.press_key("enter").unwrap();
    assert!(shows_sub(&app, "u=4(false)"));
    app.fast_forward(Duration::from_millis(600)).unwrap();
    assert!(!is_mounted_in_tree(&app, "col-unctrl-body"));

    // 3. Controlled collapsible does not self-mutate until caller commits.
    assert!(!app.shows("Controlled secret body"));
    app.press("id:col-ctrl-trigger").unwrap();
    assert!(shows_sub(&app, "c=1(true)"));
    assert!(!app.shows("Controlled secret body"));
    app.press("id:commit-col-ctrl").unwrap();
    assert!(app.shows("Controlled secret body"));

    // 4. Heading look trigger toggles open/closed.
    assert!(app.shows("Sidebar group items"));
    assert_eq!(
        app.screen()
            .accessibility(Some("id:col-heading-trigger"))
            .unwrap()
            .unwrap()
            .label
            .as_deref(),
        Some("Working · 2")
    );
    app.press("id:col-heading-trigger").unwrap();
    assert!(shows_sub(&app, "h=1"));
    app.fast_forward(Duration::from_millis(600)).unwrap();
    assert!(!is_mounted_in_tree(&app, "col-heading-body"));

    // 5. Disabled collapsible ignores presses.
    assert!(
        app.screen()
            .accessibility_state("id:col-disabled-trigger")
            .unwrap()
            .disabled
    );
    let _ = app.press("id:col-disabled-trigger");
    assert!(shows_sub(&app, "dis=0"));
    assert!(!app.shows("Never revealed"));
}

#[test]
fn collapsible_respects_reduced_motion_immediate_unmount() {
    let mut app = Headless::start(desktop_manual_clock_config::<CollapsibleFixture>(
        Os::MacOs,
        false,
        true,
    ))
    .expect("start reduced-motion collapsible fixture");
    app.first_render().expect("first render");

    // Open uncontrolled collapsible.
    app.press("id:col-unctrl-trigger").unwrap();
    assert!(app.shows("Uncontrolled details body"));
    assert!(is_mounted_in_tree(&app, "col-unctrl-body"));

    // Under reduce_motion = true, closing detaches IMMEDIATELY with ZERO spring reveal timer!
    app.press("id:col-unctrl-trigger").unwrap();
    assert!(
        !is_mounted_in_tree(&app, "col-unctrl-body"),
        "under reduce_motion, Collapsible must detach body immediately without reveal timer"
    );
    assert!(
        !app.screen().matches("id:col-unctrl-body").unwrap(),
        "under reduce_motion, Collapsible must hide content immediately without spring reveal"
    );
}

// ---------------------------------------------------------------------------
// 6. ResizablePanelGroup / ResizablePanel / ResizableHandle:
//    pointer drag, keyboard arrows/Shift/Home/End, orientations, constraints,
//    disabled, explicit & standalone ResizableHandle
// ---------------------------------------------------------------------------

#[component]
fn ResizableFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let h_events = signal(0usize);
    let h_sizes = signal(String::new());
    let h_left_events = signal(0usize);

    let v_events = signal(0usize);
    let v_sizes = signal(String::new());

    let explicit_events = signal(0usize);
    let explicit_steps = signal(0usize);

    let standalone_steps = signal(0i32);
    let disabled_events = signal(0usize);

    let focused = signal("none");
    let ex_handle_ref = track_focus(focused, "ex-handle");
    let solo_handle_ref = track_focus(focused, "standalone-handle");

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        // 1. Horizontal auto-handle group (601 x 120): left 200 [120..360], right flex [120..]
        .child(
            view().w(px(601.0)).h(px(120.0)).child(
                resizable_panel_group()
                    .test_id("h-group")
                    .direction(ResizableDirection::Horizontal)
                    .handle_accessibility_label("Resize horizontal panels")
                    .handle_test_id("h-handle")
                    .on_resize(move |sizes: &Vec<Points>| {
                        h_events.update(|n| *n += 1);
                        h_sizes.set(
                            sizes
                                .iter()
                                .map(|p| format!("{:.0}", p.0))
                                .collect::<Vec<_>>()
                                .join(","),
                        );
                    })
                    .child(
                        resizable_panel()
                            .test_id("h-left")
                            .size(px(200.0))
                            .size_range(px(120.0)..px(360.0))
                            .on_resize(move |_: &Points| h_left_events.update(|n| *n += 1))
                            .child(text("Left pane")),
                    )
                    .child(
                        resizable_panel()
                            .test_id("h-right")
                            .min_size(px(120.0))
                            .child(text("Right pane")),
                    ),
            ),
        )
        // 2. Vertical auto-handle group (400 x 301): top 120 [80..220], bottom flex [80..]
        .child(
            view().w(px(400.0)).h(px(301.0)).child(
                resizable_panel_group()
                    .test_id("v-group")
                    .direction(ResizableDirection::Vertical)
                    .handle_accessibility_label("Resize vertical panels")
                    .handle_test_id("v-handle")
                    .on_resize(move |sizes: &Vec<Points>| {
                        v_events.update(|n| *n += 1);
                        v_sizes.set(
                            sizes
                                .iter()
                                .map(|p| format!("{:.0}", p.0))
                                .collect::<Vec<_>>()
                                .join(","),
                        );
                    })
                    .child(
                        resizable_panel()
                            .test_id("v-top")
                            .size(px(120.0))
                            .size_range(px(80.0)..px(220.0))
                            .child(text("Top pane")),
                    )
                    .child(
                        resizable_panel()
                            .test_id("v-bottom")
                            .min_size(px(80.0))
                            .child(text("Bottom pane")),
                    ),
            ),
        )
        // 3. Explicit ResizableHandle with grip inside group (401 x 100)
        .child(
            view().w(px(401.0)).h(px(100.0)).child(
                resizable_panel_group()
                    .test_id("ex-group")
                    .direction(ResizableDirection::Horizontal)
                    .handle_accessibility_label("Resize explicit panels")
                    .on_resize(move |_: &Vec<Points>| explicit_events.update(|n| *n += 1))
                    .child(
                        resizable_panel()
                            .test_id("ex-left")
                            .size(px(160.0))
                            .size_range(px(100.0)..px(300.0))
                            .child(text("Ex left")),
                    )
                    .child(
                        resizable_handle()
                            .test_id("ex-handle")
                            .element_ref(&ex_handle_ref)
                            .with_handle(true)
                            .on_step(move |_: &Points| explicit_steps.update(|n| *n += 1)),
                    )
                    .child(
                        resizable_panel()
                            .test_id("ex-right")
                            .min_size(px(100.0))
                            .child(text("Ex right")),
                    ),
            ),
        )
        // 4. Disabled group & standalone handle
        .child(
            view()
                .app_class("flex-row gap-4")
                .child(
                    view().w(px(301.0)).h(px(60.0)).child(
                        resizable_panel_group()
                            .test_id("dis-group")
                            .disabled(true)
                            .handle_accessibility_label("Locked divider")
                            .handle_test_id("dis-handle")
                            .on_resize(move |_: &Vec<Points>| disabled_events.update(|n| *n += 1))
                            .child(
                                resizable_panel()
                                    .test_id("dis-left")
                                    .size(px(150.0))
                                    .child(text("Locked L")),
                            )
                            .child(
                                resizable_panel()
                                    .test_id("dis-right")
                                    .child(text("Locked R")),
                            ),
                    ),
                )
                .child(
                    view().relative().w(px(80.0)).h(px(60.0)).child(
                        resizable_handle()
                            .test_id("standalone-handle")
                            .element_ref(&solo_handle_ref)
                            .direction(ResizableDirection::Horizontal)
                            .accessibility_label("Standalone edge")
                            .on_step(move |&delta: &Points| {
                                standalone_steps.update(|s| *s += delta.0.round() as i32);
                            }),
                    ),
                ),
        )
        .child(text(move || {
            format!(
                "Res:f={}|h={}({})/p={}|v={}({})|ex={}/st={}|solo={}|dis={}",
                focused.get(),
                h_events.get(),
                h_sizes.get(),
                h_left_events.get(),
                v_events.get(),
                v_sizes.get(),
                explicit_events.get(),
                explicit_steps.get(),
                standalone_steps.get(),
                disabled_events.get(),
            )
        }))
}

#[test]
fn resizable_pointer_drag_keyboard_steps_orientations_constraints_and_disabled() {
    let mut app = Headless::start(desktop_config::<ResizableFixture>(Os::MacOs, false, false))
        .expect("start resizable fixture");
    app.first_render().expect("first render");

    // 1. Initial horizontal & vertical layout parity.
    assert_eq!(layout_size(&app, "id:h-left").0, 200.0);
    assert_eq!(layout_size(&app, "id:h-right").0, 400.0);
    assert_eq!(layout_size(&app, "id:v-top").1, 120.0);
    assert_eq!(layout_size(&app, "id:v-bottom").1, 180.0);

    // Handle accessibility role & label.
    let h_ax = app
        .screen()
        .accessibility(Some("id:h-handle-0"))
        .unwrap()
        .unwrap();
    assert_eq!(h_ax.role, Some(AccessibilityRole::Adjustable));
    assert_eq!(h_ax.label.as_deref(), Some("Resize horizontal panels"));

    // Explicit handle suppresses auto-handles -> ex-group has exactly 1 adjustable child.
    assert_eq!(
        app.screen().count("id:ex-group >> role:adjustable").unwrap(),
        1
    );

    // 2. Pointer drag on horizontal handle (+60 pt right): 200 -> 260, 400 -> 340, single delivery!
    app.drag(
        "id:h-handle-0",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 260.0);
    assert_eq!(layout_size(&app, "id:h-right").0, 340.0);
    assert!(shows_sub(&app, "h=1(260,340)/p=1"));

    // Pointer drag past max_size (360) clamps cleanly to 360.
    app.drag(
        "id:h-handle-0",
        point(px(250.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 360.0);
    assert!(shows_sub(&app, "h=2(360,240)/p=2"));

    // 3. Keyboard handle resizing on horizontal handle: first Tab focuses h-handle-0.
    app.press_key("Tab").unwrap();

    // Left arrow steps -10 pt (360 -> 350); Shift+Left steps -50 pt (350 -> 300).
    app.press_key("left").unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 350.0);
    assert!(shows_sub(&app, "h=3(350,250)/p=3"));

    app.press_key("shift+left").unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 300.0);
    assert!(shows_sub(&app, "h=4(300,300)/p=4"));

    // Home snaps to min_size (120), End snaps to max_size (360).
    app.press_key("home").unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 120.0);
    assert!(shows_sub(&app, "h=5(120,480)/p=5"));

    // Already at min -> Left arrow does nothing (no spurious resize event!).
    app.press_key("left").unwrap();
    assert!(shows_sub(&app, "h=5(120,480)/p=5"));

    app.press_key("end").unwrap();
    assert_eq!(layout_size(&app, "id:h-left").0, 360.0);
    assert!(shows_sub(&app, "h=6(360,240)/p=6"));

    // 4. Vertical handle: Tab moves to v-handle-0, Down (+10) & Shift+Down (+50) & pointer drag!
    app.press_key("Tab").unwrap();
    app.press_key("down").unwrap();
    assert_eq!(layout_size(&app, "id:v-top").1, 130.0);
    assert!(shows_sub(&app, "v=1(130,170)"));
    app.press_key("shift+down").unwrap();
    assert_eq!(layout_size(&app, "id:v-top").1, 180.0);
    assert!(shows_sub(&app, "v=2(180,120)"));
    app.drag(
        "id:v-handle-0",
        point(px(0.0), px(-30.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(layout_size(&app, "id:v-top").1, 150.0);
    assert!(shows_sub(&app, "v=3(150,150)"));

    // 5. Explicit ResizableHandle: keyboard step + pointer drag both resize ex-group.
    app.press_key("Tab").unwrap();
    assert!(shows_sub(&app, "Res:f=ex-handle|"));
    app.press_key("right").unwrap();
    assert_eq!(layout_size(&app, "id:ex-left").0, 170.0);
    assert!(shows_sub(&app, "ex=1/st=1"));
    app.drag(
        "id:ex-handle",
        point(px(30.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert_eq!(layout_size(&app, "id:ex-left").0, 200.0);
    assert!(shows_sub(&app, "ex=2/st=1"));

    // 6. Disabled handle is skipped by Tab (goes directly to standalone handle) and ignores drag.
    app.press_key("Tab").unwrap();
    assert!(
        shows_sub(&app, "Res:f=standalone-handle|"),
        "Tab must skip disabled ResizableHandle and land on standalone-handle"
    );

    // Standalone handle emits Step on arrow keys.
    app.press_key("right").unwrap();
    assert!(shows_sub(&app, "solo=10"));
    app.press_key("shift+left").unwrap();
    assert!(shows_sub(&app, "solo=-40"));

    // Drag on disabled handle does nothing.
    let _ = app.drag(
        "id:dis-handle-0",
        point(px(40.0), px(0.0)),
        DragOptions::default(),
    );
    assert_eq!(layout_size(&app, "id:dis-left").0, 150.0);
    assert!(shows_sub(&app, "dis=0"));
}

// ---------------------------------------------------------------------------
// 7. ScrollArea: vertical & horizontal scrolling, content_class, scrollbar_theme
// ---------------------------------------------------------------------------

#[component]
fn ScrollAreaFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let v_offset = signal(0i32);
    let h_offset = signal(0i32);

    view()
        .app_class("flex-1 gap-4 bg-background p-4")
        .child(
            scroll_area()
                .test_id("v-scroll")
                .app_class("h-[120px] w-[240px]")
                .content_class("gap-2 p-2")
                .on_scroll(move |offset: &Point<Points>| v_offset.set(offset.y.0.round() as i32))
                .child(view().h(px(500.0)).child(text("Tall vertical content"))),
        )
        .child(
            scroll_area()
                .test_id("h-scroll")
                .horizontal(true)
                .app_class("h-[80px] w-[240px]")
                .content_class("gap-2 p-2")
                .on_scroll(move |offset: &Point<Points>| h_offset.set(offset.x.0.round() as i32))
                .child(
                    view()
                        .w(px(600.0))
                        .h(px(40.0))
                        .child(text("Wide horizontal content")),
                ),
        )
        .child(
            scroll_area_style()
                .apply(
                    scroll()
                        .test_id("host-scroll")
                        .app_class("h-[80px] w-[240px]"),
                )
                .child(view().h(px(300.0)).child(text("Host styled scroll"))),
        )
        .child(text(move || {
            format!("Scroll:vy={}|hx={}", v_offset.get(), h_offset.get())
        }))
}

#[test]
fn scroll_area_scrolls_vertically_and_horizontally_with_scrollbar_theme() {
    let mut app = Headless::start(desktop_config::<ScrollAreaFixture>(Os::MacOs, false, false))
        .expect("start scroll area fixture");
    app.first_render().expect("first render");

    assert_eq!(layout_size(&app, "id:v-scroll"), (240.0, 120.0));
    assert_eq!(layout_size(&app, "id:h-scroll"), (240.0, 80.0));
    assert_eq!(layout_size(&app, "id:host-scroll"), (240.0, 80.0));

    app.scroll("id:v-scroll", px(150.0)).unwrap();
    assert!(app.shows("Scroll:vy=150|hx=0"));

    app.scroll("id:h-scroll", px(120.0)).unwrap();
    assert!(app.shows("Scroll:vy=150|hx=120"));
}

// ---------------------------------------------------------------------------
// 8. IconButton (`dev-ui` parity): props, 44pt vs 36pt compact, glyph size,
//    tooltip + shortcut, active/expanded/disabled, single-delivery press
// ---------------------------------------------------------------------------

#[component]
fn IconButtonParityFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let active = signal(false);
    let expanded = signal(false);
    let presses = signal(0usize);
    let disabled_presses = signal(0usize);

    view()
        .app_class("flex-1 gap-4 bg-background p-12")
        .child(
            view()
                .app_class("flex-row items-center gap-4")
                .child(
                    icon_button()
                        .test_id("ib-default")
                        .icon("copy")
                        .label("Copy snippet")
                        .shortcut("⌘C")
                        .active(active)
                        .expanded(move || Some(expanded.get()))
                        .on_press(move |_: &()| {
                            presses.update(|n| *n += 1);
                            active.set(!active.get_untracked());
                            expanded.set(!expanded.get_untracked());
                        }),
                )
                .child(
                    icon_button()
                        .test_id("ib-compact")
                        .icon("settings")
                        .label("Settings")
                        .compact(true)
                        .size(22.0)
                        .on_press(move |_: &()| presses.update(|n| *n += 1)),
                )
                .child(
                    icon_button()
                        .test_id("ib-disabled")
                        .icon("trash-2")
                        .label("Delete")
                        .disabled(true)
                        .on_press(move |_: &()| disabled_presses.update(|n| *n += 1)),
                )
                .child(
                    button()
                        .test_id("ib-blueprint")
                        .on_press(|_: &()| {
                            let _ = apply_design_theme(
                                DesignStyle::Blueprint,
                                std::iter::empty::<DesignTokens>(),
                            );
                        })
                        .child("Blueprint"),
                ),
        )
        .child(text(move || {
            format!(
                "IB:p={}|act={}|exp={}|dis={}",
                presses.get(),
                active.get(),
                expanded.get(),
                disabled_presses.get()
            )
        }))
}

#[test]
fn icon_button_preserves_full_dev_ui_parity() {
    let mut app = Headless::start(desktop_config::<IconButtonParityFixture>(
        Os::Linux,
        false,
        false,
    ))
    .expect("start icon button parity fixture");
    app.first_render().expect("first render");

    // 44 pt default target vs 36 pt compact target.
    assert_eq!(layout_size(&app, "id:ib-default"), (44.0, 44.0));
    assert_eq!(layout_size(&app, "id:ib-compact"), (36.0, 36.0));

    // Accessibility label, role, initial active/expanded/disabled states.
    let ax_def = app
        .screen()
        .accessibility(Some("id:ib-default"))
        .unwrap()
        .unwrap();
    assert_eq!(ax_def.role, Some(AccessibilityRole::Button));
    assert_eq!(ax_def.label.as_deref(), Some("Copy snippet"));
    assert!(!app.screen().selected("id:ib-default").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_state("id:ib-default")
            .unwrap()
            .expanded,
        Some(false)
    );
    assert!(
        app.screen()
            .accessibility_state("id:ib-disabled")
            .unwrap()
            .disabled
    );

    // Keyboard focus shows attached inverted tooltip with label + shortcut.
    app.press_key("Tab").unwrap();
    app.wait_for("text:Copy snippet").unwrap();
    assert!(app.shows("⌘C"));

    // Keyboard activation toggles active & expanded with single-delivery press.
    app.press_key("space").unwrap();
    assert!(app.shows("IB:p=1|act=true|exp=true|dis=0"));
    assert!(app.screen().selected("id:ib-default").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_state("id:ib-default")
            .unwrap()
            .expanded,
        Some(true)
    );

    // Pointer press on compact button delivers once; disabled button suppresses press.
    app.press("id:ib-compact").unwrap();
    assert!(app.shows("IB:p=2|act=true|exp=true|dis=0"));
    let _ = app.press("id:ib-disabled");
    assert!(app.shows("IB:p=2|act=true|exp=true|dis=0"));

    // Live theme switch preserves active/expanded state on IconButton.
    app.press("id:ib-blueprint").unwrap();
    assert!(app.screen().selected("id:ib-default").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_state("id:ib-default")
            .unwrap()
            .expanded,
        Some(true)
    );
}

#[component]
fn ResizableEdgeCasesFixture() -> impl IntoElement {
    let show_a = signal(true);
    let show_b = signal(true);
    let zero_sizes = signal(Vec::<f32>::new());
    let explicit_sizes = signal(Vec::<f32>::new());

    view()
        .app_class("flex-1 gap-4 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("toggle-a")
                        .on_press(move |_: &()| show_a.set(!show_a.get_untracked()))
                        .child("Toggle A"),
                )
                .child(
                    button()
                        .test_id("toggle-b")
                        .on_press(move |_: &()| show_b.set(!show_b.get_untracked()))
                        .child("Toggle B"),
                ),
        )
        // Group 1: zero-sized visible panel (minSize=0, size=0) with auto handle
        .child(
            resizable_panel_group()
                .test_id("zero-group")
                .app_class("h-24 w-[401px]")
                .handle_accessibility_label("Resize zero group")
                .handle_test_id("zero-handle")
                .keyboard_step(px(25.0))
                .on_resize(move |sizes: &Vec<Points>| {
                    zero_sizes.set(sizes.iter().map(|p| p.0).collect());
                })
                .child(
                    resizable_panel()
                        .test_id("zero-left")
                        .size(px(0.0))
                        .min_size(px(0.0))
                        .child(text("Zero left")),
                )
                .child(
                    resizable_panel()
                        .test_id("zero-right")
                        .min_size(px(100.0))
                        .child(text("Zero right")),
                ),
        )
        // Group 2: A, H1, B, H2, C explicit handles with dynamic panel visibility
        .child(
            resizable_panel_group()
                .test_id("explicit-vis-group")
                .app_class("h-24 w-[602px]")
                .handle_accessibility_label("Resize explicit group")
                .keyboard_step(px(20.0))
                .on_resize(move |sizes: &Vec<Points>| {
                    explicit_sizes.set(sizes.iter().map(|p| p.0).collect());
                })
                .child(
                    resizable_panel()
                        .test_id("panel-a")
                        .visible(show_a)
                        .size(px(200.0))
                        .min_size(px(100.0))
                        .child(text("Panel A")),
                )
                .child(resizable_handle().test_id("handle-1"))
                .child(
                    resizable_panel()
                        .test_id("panel-b")
                        .visible(show_b)
                        .size(px(200.0))
                        .min_size(px(100.0))
                        .child(text("Panel B")),
                )
                .child(resizable_handle().test_id("handle-2"))
                .child(
                    resizable_panel()
                        .test_id("panel-c")
                        .min_size(px(100.0))
                        .child(text("Panel C")),
                ),
        )
        .child(text(move || {
            format!(
                "Zero:{:?}|Explicit:{:?}",
                zero_sizes.get(),
                explicit_sizes.get()
            )
        }))
}

#[test]
fn resizable_supports_zero_sized_visible_panels_and_remaps_explicit_handles_when_panels_hide() {
    let mut app = Headless::start(desktop_config::<ResizableEdgeCasesFixture>(
        Os::Linux,
        false,
        false,
    ))
    .expect("start resizable edge cases fixture");
    app.first_render().expect("first render");

    // 1. Zero-sized visible panel still mounts its auto handle and can be expanded from 0 -> 50 and back to 0 -> 40.
    let zero_w = |a: &Headless| {
        a.screen()
            .layout("id:zero-left")
            .unwrap()
            .map_or(0.0, |l| l.bounds.size.width.0.round())
    };
    assert_eq!(zero_w(&app), 0.0);
    assert!(
        app.screen().layout("id:zero-handle-0").unwrap().is_some(),
        "auto handle must appear even when a visible panel starts at size 0"
    );
    app.drag(
        "id:zero-handle-0",
        point(px(50.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .expect("drag zero-left open");
    assert!((zero_w(&app) - 50.0).abs() <= 2.0);
    // Collapse back to 0 and expand again to prove post-layout 0 remains interactive.
    app.drag(
        "id:zero-handle-0",
        point(px(-50.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .expect("drag zero-left back to 0");
    assert_eq!(zero_w(&app), 0.0);
    app.drag(
        "id:zero-handle-0",
        point(px(40.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .expect("re-expand zero-left from 0");
    assert!((zero_w(&app) - 40.0).abs() <= 2.0);

    // 2. Hiding A suppresses H1 and remaps H2 to separate B and C cleanly.
    assert!(app.screen().layout("id:handle-1").unwrap().is_some());
    assert!(app.screen().layout("id:handle-2").unwrap().is_some());

    app.press("id:toggle-a").unwrap();
    assert!(
        app.screen().layout("id:handle-1").unwrap().is_none(),
        "H1 must be suppressed when leading panel A is hidden"
    );
    assert!(
        app.screen().layout("id:handle-2").unwrap().is_some(),
        "H2 must remain active between visible panels B and C"
    );
    let b_before = layout_size(&app, "id:panel-b").0;
    app.drag(
        "id:handle-2",
        point(px(40.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .expect("drag remapped H2 between B and C");
    let b_after = layout_size(&app, "id:panel-b").0;
    assert!(
        (b_after - b_before - 40.0).abs() <= 2.0,
        "H2 should resize B|C after A hides: before={b_before}, after={b_after}"
    );

    // 3. Restore A and hide B: H1 owns the collapsed A|C boundary while duplicate H2 is suppressed.
    app.press("id:toggle-a").unwrap();
    app.press("id:toggle-b").unwrap();
    assert!(
        app.screen().layout("id:handle-1").unwrap().is_some(),
        "H1 must remain active for collapsed A|C boundary: a={:?}, b={:?}, c={:?}, h1={:?}, h2={:?}",
        app.screen().layout("id:panel-a").unwrap(),
        app.screen().layout("id:panel-b").unwrap(),
        app.screen().layout("id:panel-c").unwrap(),
        app.screen().layout("id:handle-1").unwrap(),
        app.screen().layout("id:handle-2").unwrap(),
    );
    assert!(
        app.screen().layout("id:handle-2").unwrap().is_none(),
        "duplicate H2 must be suppressed when middle panel B is hidden"
    );
    let a_before = layout_size(&app, "id:panel-a").0;
    app.drag(
        "id:handle-1",
        point(px(30.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .expect("drag H1 across A|C when B is hidden");
    let a_after = layout_size(&app, "id:panel-a").0;
    assert!(
        (a_after - a_before - 30.0).abs() <= 2.0,
        "H1 should resize A|C when B is hidden: before={a_before}, after={a_after}"
    );
}

//! Headless Rust D4 Anchored Popups, Menus, HoverCard, and Toaster verification suite
//! (`nsh-testing` with `default-features = false`, ZERO QuickJS).
//!
//! Covers:
//! - `Popover`: controlled & uncontrolled state, trigger/content/external anchor placement,
//!   Escape & outside-press dismissal, desktop focus restoration, disappearing trigger cleanup,
//!   single-owner `overlay_count()` tracking.
//! - `DropdownMenu*` & `ContextMenu*`: `44 pt` iOS / `48 dp` Android phone rows & compact desktop
//!   rows, keyboard arrow navigation & disabled-item skipping, single-delivery item select,
//!   checkbox/radio/label/separator/shortcut/destructive/submenu variants, immediate exit so a
//!   menu-opened dialog takes the first Escape, Escape dismissal, disappearing trigger cleanup,
//!   zero unnamed pressables, and clean `overlay_count() == 0`.
//! - `HoverCard`: hover open & close delays, pointer handoff onto card, passive non-overlay
//!   behavior (`overlay_count() == 0`), reduced motion, clean unmount mid-timer & while open.
//! - `Toaster` / `Toast`: imperative `toast_show`/`toast_info`/`toast_success`/`toast_warning`/
//!   `toast_error`/`toast_loading`/`toast_dismiss`/`toast_clear` API, description/duration/action/
//!   cancel buttons, controlled mode + remount, `375 pt` phone safe-area insets (bottom & top),
//!   `360 pt` desktop width, narrow-panel layout, live `role="alert"` accessibility & reactive
//!   `UiStrings`, reduced motion, and strict per-engine isolation across concurrent runtimes.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use nsh_base::{Anchor, ToastTransitionStatus};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    ControlDefaults, DropdownMenuEvent, MenuCheckIndicator, MenuItemVariant, PopoverEvent,
    StatusColors, ToastKind, ToastSpec, ToastStore, ToastText, UiStrings, active_toast_count, button,
    context_menu, context_menu_checkbox_item, context_menu_item, context_menu_label,
    context_menu_separator, context_menu_sub, dropdown_menu, dropdown_menu_checkbox_item,
    dropdown_menu_item, dropdown_menu_label, dropdown_menu_separator, dropdown_menu_shortcut,
    dropdown_menu_sub, hover_card, hover_card_popup_classes, hover_card_style, menu_item_classes,
    menu_popup_classes, menu_style, menu_sub_trigger_classes, overlay_count, overlay_open, popover,
    popover_popup_classes, popover_style, set_ui_strings, toast, toast_box_classes, toast_clear,
    toast_dismiss, toast_error, toast_icon_classes, toast_info, toast_loading, toast_show,
    toast_style, toast_success, toast_warning, toaster, toaster_overlay_classes,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn rect(app: &Headless, selector: &str) -> (f32, f32, f32, f32) {
    let b = app
        .screen()
        .layout(selector)
        .unwrap_or_else(|e| panic!("layout query `{selector}` failed: {e}"))
        .unwrap_or_else(|| panic!("missing layout for `{selector}`"))
        .bounds;
    (b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0)
}

fn desktop_config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(1000.0), px(700.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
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
    config.environment.safe_area = EdgeInsets {
        top: px(47.0),
        right: px(0.0),
        bottom: px(34.0),
        left: px(0.0),
    };
    config
}

fn assert_no_unnamed_pressables(app: &Headless) {
    let root = app
        .screen()
        .accessibility(None)
        .expect("accessibility tree query failed")
        .expect("accessibility root missing");
    let mut unnamed = Vec::new();
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        let is_pressable = matches!(
            node.role,
            Some(
                AccessibilityRole::Button
                    | AccessibilityRole::Menuitem
                    | AccessibilityRole::MenuItemCheckbox
                    | AccessibilityRole::MenuItemRadio
                    | AccessibilityRole::Combobox
            )
        );
        let has_name = !node.name.trim().is_empty()
            || node
                .label
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
        if is_pressable
            && !has_name
            && let Some(role) = node.role
        {
            unnamed.push(role);
        }
        stack.extend(node.children.iter());
    }
    assert!(
        unnamed.is_empty(),
        "expected zero unnamed pressables, found: {unnamed:?}"
    );
}

// ---------------------------------------------------------------------------
// 1. Metadata, flat web-split, recipes, and outside-runtime safety
// ---------------------------------------------------------------------------

#[test]
fn native_module_registrations_docs_web_split_and_recipes() {
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert!(
        sets[0].undocumented().is_empty(),
        "nsh-design/native must have zero undocumented items: {:?}",
        sets[0].undocumented()
    );

    let comp_short_names: Vec<&str> = sets[0]
        .specs()
        .iter()
        .filter_map(|s| s.name.rsplit("::").next())
        .collect();
    for expected in [
        "Popover",
        "DropdownMenu",
        "ContextMenu",
        "DropdownMenuItem",
        "DropdownMenuCheckboxItem",
        "DropdownMenuLabel",
        "DropdownMenuSeparator",
        "DropdownMenuShortcut",
        "DropdownMenuSub",
        "HoverCard",
        "Toast",
        "Toaster",
    ] {
        assert!(
            comp_short_names.contains(&expected),
            "missing registered component `{expected}` in {comp_short_names:?}"
        );
    }

    let modules = sets[0].module_specs();
    let toast_store = modules
        .iter()
        .find(|m| m.name == "ToastStore")
        .expect("ToastStore module must be registered");
    for expected in ["push", "dismiss", "clear", "count"] {
        let f = toast_store
            .functions
            .iter()
            .find(|f| f.name == expected)
            .unwrap_or_else(|| panic!("missing ToastStore.{expected}"));
        assert!(!f.doc.trim().is_empty(), "ToastStore.{expected} lacks docs");
    }

    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] web splitting must remain intact");
    assert_eq!(split.0, "nsh-design/native");

    // Recipe assertions
    assert!(popover_popup_classes(Some("w-96")).contains("bg-popover"));
    assert!(popover_popup_classes(Some("w-96")).contains("w-72"));
    assert!(popover_popup_classes(Some("w-96")).contains("w-96"));
    assert_eq!(
        popover_style().extra_class("w-80").popup_class(),
        popover_popup_classes(Some("w-80"))
    );

    assert!(menu_popup_classes(None).contains("min-w-32"));
    assert!(menu_item_classes(true).contains("hover:bg-destructive/10"));
    assert!(!menu_item_classes(false).contains("hover:bg-destructive/10"));
    assert!(menu_sub_trigger_classes().contains("focus-visible:ring-[3px]"));
    assert_eq!(menu_style().popup_class(), menu_popup_classes(None));

    assert!(hover_card_popup_classes(None).contains("w-64"));
    assert_eq!(
        hover_card_style().extra_class("w-80").popup_class(),
        hover_card_popup_classes(Some("w-80"))
    );

    assert!(toast_box_classes().contains("max-w-90"));
    assert!(toast_box_classes().contains("motion-reduce:transition-none"));
    let separate = ControlDefaults {
        status_colors: Some(StatusColors::SeparateText),
        ..ControlDefaults::default()
    };
    assert!(toast_icon_classes(ToastKind::Success, &separate).contains("text-success-text"));
    assert!(toast_icon_classes(ToastKind::Error, &separate).contains("text-danger-text"));
    assert_eq!(
        toast_style().kind(ToastKind::Warning).icon_name(),
        "triangle-alert"
    );
    assert!(toaster_overlay_classes(Anchor::BottomRight).contains("safe-area-inset-bottom"));
    assert!(toaster_overlay_classes(Anchor::TopRight).contains("safe-area-inset-top"));

    // Outside-runtime safety for imperative toast store
    assert_eq!(active_toast_count(), 0);
    let id = toast_show(ToastSpec::success("Offline").id("off"));
    assert_eq!(id.as_ref(), "off");
    assert_eq!(active_toast_count(), 0);
    assert!(!toast_success("Quick").is_empty());
    toast_dismiss(Some("off"));
    toast_clear();
    let mut cx = ModuleCx::default();
    let pushed_id = ToastStore::push(
        Some("js-1".into()),
        ToastKind::Info,
        "Outside".into(),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        &mut cx,
    );
    assert_eq!(pushed_id, "js-1");
    assert!(!ToastStore::update_copy(
        "js-1".into(),
        "Updated".into(),
        None,
        None,
        &mut cx
    ));
    assert_eq!(ToastStore::count(&mut cx), 0);
    ToastStore::dismiss(Some("js-1".into()), &mut cx);
    ToastStore::clear(&mut cx);
}

// ---------------------------------------------------------------------------
// 2. Popover: controlled/uncontrolled, anchor, Escape, outside press, focus return, unmount
// ---------------------------------------------------------------------------

#[component]
fn PopoverFixture() -> impl IntoElement {
    let controlled_open = signal(false);
    let mount_uncontrolled = signal(true);
    let mount_anchor = signal(true);
    let cancel_count = signal(0u32);
    let external_anchor = element_ref();
    let trigger_ref = element_ref();
    let inside_button_ref = element_ref();

    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(text(move || {
            format!("Overlay:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(text(move || format!("Cancels:{}", cancel_count.get())))
        .child(
            button()
                .test_id("outside-btn")
                .on_press(|_: &()| {})
                .child("Outside"),
        )
        .child(
            button()
                .test_id("focus-pop-trigger")
                .on_press(move |_: &()| trigger_ref.focus())
                .child("Focus Trigger"),
        )
        .child(
            button()
                .test_id("toggle-controlled")
                .on_press(move |_: &()| controlled_open.set(!controlled_open.get_untracked()))
                .child("Toggle Controlled"),
        )
        .child(
            button()
                .test_id("toggle-mount")
                .on_press(move |_: &()| mount_uncontrolled.set(!mount_uncontrolled.get_untracked()))
                .child("Toggle Mount"),
        )
        .child(
            button()
                .test_id("toggle-anchor")
                .on_press(move |_: &()| mount_anchor.set(!mount_anchor.get_untracked()))
                .child("Toggle Anchor"),
        )
        .child(when(mount_anchor, move || {
            view()
                .test_id("external-anchor")
                .element_ref(&external_anchor)
                .app_class("ml-40 mt-4 h-10 w-32 bg-muted")
                .child(text("Anchor Box"))
        }))
        .child(when(mount_uncontrolled, move || {
            let inside_ref = inside_button_ref;
            popover()
                .test_id("uncontrolled-popover")
                .placement(Placement::Bottom)
                .align(Align::Start)
                .trigger(
                    button()
                        .test_id("pop-trigger")
                        .element_ref(&trigger_ref)
                        .child("Open Popover"),
                )
                .on_open(move |_: &()| {
                    inside_ref.focus();
                })
                .child(
                    view()
                        .test_id("pop-body")
                        .app_class("gap-2")
                        .child(text("Uncontrolled Content"))
                        .child(
                            button()
                                .test_id("pop-inner-btn")
                                .element_ref(&inside_button_ref)
                                .on_press(|_: &()| {})
                                .child("Inside Action"),
                        ),
                )
        }))
        .child(
            popover()
                .test_id("controlled-popover")
                .open(move || Some(controlled_open.get()))
                .anchor(external_anchor)
                .placement(Placement::Right)
                .popup_class("w-56")
                .trigger(button().test_id("ctrl-trigger").child("Ctrl Trigger"))
                .on_open_change(move |event: &PopoverEvent| {
                    if let PopoverEvent::OpenChange(next, _) = *event {
                        controlled_open.set(next);
                    }
                })
                .on_cancel(move |_: &()| cancel_count.set(cancel_count.get_untracked() + 1))
                .child(
                    view()
                        .test_id("ctrl-body")
                        .child(text("Anchored Controlled Content")),
                ),
        )
}

#[test]
fn popover_uncontrolled_controlled_anchor_escape_outside_focus_return_and_unmount() {
    let mut app = Headless::start(desktop_config::<PopoverFixture>()).unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    assert!(app.shows("Cancels:0"));

    // 1. Open uncontrolled popover -> overlay_count becomes 1, content mounts.
    app.press("id:pop-trigger").unwrap();
    app.wait_for("id:pop-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    assert!(app.shows("Uncontrolled Content"));

    // Escape closes popover and returns overlay_count to 0.
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // 2. Open again -> outside press closes popover and resets overlay_count to 0.
    app.press("id:pop-trigger").unwrap();
    app.wait_for("id:pop-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press("id:outside-btn").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // 3. Keyboard open (Space on focused trigger) -> focus moves inside -> Escape returns focus
    //    to trigger so a subsequent Space reopens the popover immediately!
    app.press("id:focus-pop-trigger").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("id:pop-inner-btn").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("id:pop-body").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // 4. Disappearing trigger / owner unmount while popover is open cleans up overlay_count -> 0.
    app.press("id:pop-trigger").unwrap();
    app.wait_for("id:pop-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();

    app.press("id:toggle-mount").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Remount and reopen cleanly.
    app.press("id:toggle-mount").unwrap();
    app.wait_for("id:pop-trigger").unwrap();
    app.press("id:pop-trigger").unwrap();
    app.wait_for("id:pop-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:pop-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // 5. Controlled popover anchored to external element positions to the right of external-anchor.
    app.press("id:toggle-controlled").unwrap();
    app.wait_for("id:ctrl-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    let (anchor_x, _, anchor_w, _) = rect(&app, "id:external-anchor");
    let (ctrl_x, _, _, _) = rect(&app, "id:ctrl-body");
    assert!(
        ctrl_x >= anchor_x + anchor_w - 1.0,
        "external anchor placement=Right expected ctrl_body.x ({ctrl_x}) >= anchor right ({})",
        anchor_x + anchor_w
    );

    // Escape closes controlled popover via on_open_change and records Cancel.
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:ctrl-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    app.wait_for("text:Cancels:1").unwrap();

    // 6. Disappearing external anchor while controlled popover is open must not panic and still
    //    cleans up overlay_count cleanly on Escape.
    app.press("id:toggle-controlled").unwrap();
    app.wait_for("id:ctrl-body").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press("id:toggle-anchor").unwrap();
    app.wait_for_gone("id:external-anchor", Duration::from_secs(1))
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:ctrl-body", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
}

// ---------------------------------------------------------------------------
// 3. DropdownMenu*: keyboard nav, disabled items, single-delivery, checkbox/radio,
//    submenu naming, menu -> dialog first Escape, phone 44/48 pt rows, unmount
// ---------------------------------------------------------------------------

#[component]
fn DropdownMenuFixture() -> impl IntoElement {
    let chosen = signal(SharedString::from("none"));
    let rename_clicks = signal(0u32);
    let disabled_clicks = signal(0u32);
    let check_clicks = signal(0u32);
    let wrap_lines = signal(false);
    let sort_mode = signal(SharedString::from("name"));
    let dialog_open = signal(false);
    let mount_menu = signal(true);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!("Overlay:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(text(move || format!("Chosen:{}", chosen.get())))
        .child(text(move || format!("Rename:{}", rename_clicks.get())))
        .child(text(move || format!("Disabled:{}", disabled_clicks.get())))
        .child(text(move || {
            format!("Check:{} Wrap:{}", check_clicks.get(), wrap_lines.get())
        }))
        .child(text(move || format!("Sort:{}", sort_mode.get())))
        .child(
            button()
                .test_id("toggle-menu-mount")
                .on_press(move |_: &()| mount_menu.set(!mount_menu.get_untracked()))
                .child("Toggle Menu Mount"),
        )
        .child(when(mount_menu, move || {
            dropdown_menu()
                .test_id("demo-menu")
                .trigger(
                    button()
                        .test_id("open-menu")
                        .accessibility_label("Actions Menu")
                        .child("Actions"),
                )
                .child(dropdown_menu_label().child("Edit"))
                .child(
                    dropdown_menu_item()
                        .test_id("item-disabled")
                        .label("Locked")
                        .disabled(true)
                        .on_select(move |_: &()| {
                            disabled_clicks.set(disabled_clicks.get_untracked() + 1);
                        }),
                )
                .child(
                    dropdown_menu_item()
                        .test_id("item-rename")
                        .label("Rename…")
                        .description("Change file name")
                        .icon("pencil")
                        .shortcut("F2")
                        .on_select(move |_: &()| {
                            rename_clicks.set(rename_clicks.get_untracked() + 1);
                            chosen.set(SharedString::from("rename"));
                            dialog_open.set(true);
                        }),
                )
                .child(
                    dropdown_menu_checkbox_item()
                        .test_id("item-wrap")
                        .label("Word Wrap")
                        .checked(wrap_lines)
                        .close_on_select(false)
                        .on_select(move |_: &()| {
                            check_clicks.set(check_clicks.get_untracked() + 1);
                            wrap_lines.set(!wrap_lines.get_untracked());
                        }),
                )
                .child(
                    dropdown_menu_checkbox_item()
                        .test_id("item-sort-date")
                        .label("Sort by Date")
                        .indicator(MenuCheckIndicator::Radio)
                        .checked(move || sort_mode.get().as_ref() == "date")
                        .close_on_select(false)
                        .on_select(move |_: &()| {
                            sort_mode.set(SharedString::from("date"));
                        }),
                )
                .child(dropdown_menu_separator())
                .child(
                    dropdown_menu_sub()
                        .trigger_test_id("demo-sub-view")
                        .label("View")
                        .icon("eye")
                        .child(
                            dropdown_menu_item()
                                .test_id("demo-zoom")
                                .label("Zoom In")
                                .on_select(move |_: &()| {
                                    chosen.set(SharedString::from("zoom"));
                                }),
                        ),
                )
                .child(
                    dropdown_menu_item()
                        .test_id("item-delete")
                        .label("Delete")
                        .variant(MenuItemVariant::Destructive)
                        .icon("trash-2")
                        .on_select(move |_: &()| {
                            chosen.set(SharedString::from("delete"));
                        }),
                )
                .child(dropdown_menu_shortcut().child("⌘⌫"))
        }))
        .child(when(dialog_open, move || {
            nsh_base::dialog()
                .test_id("opened-dialog")
                .close_on_escape(true)
                .on_cancel(move |_: &()| dialog_open.set(false))
                .on_close(move |_: &()| dialog_open.set(false))
                .child(view().app_class("p-4 bg-card").child(text("Dialog Opened")))
        }))
}

#[test]
fn dropdown_menu_keyboard_nav_disabled_single_delivery_submenu_and_first_escape_to_dialog() {
    let mut app = Headless::start(desktop_config::<DropdownMenuFixture>()).unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    assert!(app.shows("Chosen:none"));
    assert!(app.shows("Rename:0"));
    assert!(app.shows("Disabled:0"));

    // Open menu via pointer press.
    app.press("id:open-menu").unwrap();
    app.wait_for("id:item-rename").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();

    // Verify accessibility roles, combined label+description, checkbox/radio roles, submenu role/name, and zero unnamed pressables.
    assert_no_unnamed_pressables(&app);
    let rename_a11y = app
        .screen()
        .accessibility(Some("id:item-rename"))
        .unwrap()
        .expect("item-rename a11y");
    assert_eq!(rename_a11y.role, Some(AccessibilityRole::Menuitem));
    assert_eq!(rename_a11y.name.as_str(), "Rename…, Change file name");

    let wrap_a11y = app
        .screen()
        .accessibility(Some("id:item-wrap"))
        .unwrap()
        .expect("item-wrap a11y");
    assert_eq!(wrap_a11y.role, Some(AccessibilityRole::MenuItemCheckbox));

    let radio_a11y = app
        .screen()
        .accessibility(Some("id:item-sort-date"))
        .unwrap()
        .expect("item-sort-date a11y");
    assert_eq!(radio_a11y.role, Some(AccessibilityRole::MenuItemRadio));

    let sub_a11y = app
        .screen()
        .accessibility(Some("id:demo-sub-view"))
        .unwrap()
        .expect("demo-sub-view a11y");
    assert_eq!(sub_a11y.role, Some(AccessibilityRole::Menuitem));
    assert_eq!(sub_a11y.name.as_str(), "View");

    // Disabled item reports disabled=true, rejects presses, and must NOT fire callback or close menu.
    let disabled_a11y = app
        .screen()
        .accessibility(Some("id:item-disabled"))
        .unwrap()
        .expect("item-disabled a11y");
    assert!(disabled_a11y.disabled);
    assert!(app.press("id:item-disabled").is_err());
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Disabled:0"));
    assert!(app.shows("Overlay:true Count:1"));

    // Checkbox item with close_on_select(false) fires ONCE and keeps menu open.
    app.press("id:item-wrap").unwrap();
    app.wait_for("text:Check:1 Wrap:true").unwrap();
    assert!(app.shows("Overlay:true Count:1"));

    // Radio item toggles sort mode and keeps menu open.
    app.press("id:item-sort-date").unwrap();
    app.wait_for("text:Sort:date").unwrap();

    // Submenu opens and selects nested item cleanly (single delivery + overlay_count -> 0).
    app.press("id:demo-sub-view").unwrap();
    app.wait_for("id:demo-zoom").unwrap();
    app.press("id:demo-zoom").unwrap();
    app.wait_for("text:Chosen:zoom").unwrap();
    app.wait_for_gone("id:item-rename", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Keyboard Down skips disabled `item-disabled`, lands on `item-rename`, Enter fires ONCE and opens dialog;
    // the VERY FIRST Escape closes the dialog (proving menu leaves immediately with no exit transition).
    app.press("id:open-menu").unwrap();
    app.wait_for("id:item-rename").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("id:opened-dialog").unwrap();
    app.wait_for("text:Rename:1").unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("id:opened-dialog", Duration::from_secs(1))
        .unwrap();

    // Escape closes open DropdownMenu cleanly.
    app.press("id:open-menu").unwrap();
    app.wait_for("id:item-rename").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:item-rename", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Disappearing trigger cleanup while open.
    app.press("id:open-menu").unwrap();
    app.wait_for("id:item-rename").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press("id:toggle-menu-mount").unwrap();
    app.wait_for_gone("id:item-rename", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Remount works cleanly.
    app.press("id:toggle-menu-mount").unwrap();
    app.wait_for("id:open-menu").unwrap();
    app.press("id:open-menu").unwrap();
    app.wait_for("id:item-delete").unwrap();
    app.press("id:item-delete").unwrap();
    app.wait_for("text:Chosen:delete").unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
}

#[test]
fn dropdown_menu_phone_44_48_pt_and_desktop_compact_row_heights() {
    for (label, os, idiom, min_target) in [
        ("ios", Os::Ios, Idiom::Phone, 44.0_f32),
        ("android", Os::Android, Idiom::Phone, 48.0_f32),
        ("macos", Os::MacOs, Idiom::Desktop, 0.0_f32),
    ] {
        let mut config = EngineConfig::new(windowed_root::<DropdownMenuFixture>());
        config.viewport = size(px(1000.0), px(700.0));
        config.environment.os = os;
        config.environment.idiom = idiom;
        config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;

        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:open-menu").unwrap();
        app.press("id:open-menu").unwrap();
        app.wait_for("id:item-delete").unwrap();

        let (_, _, _, delete_h) = rect(&app, "id:item-delete");
        let (_, _, _, check_h) = rect(&app, "id:item-wrap");
        let (_, _, _, sub_h) = rect(&app, "id:demo-sub-view");
        let (_, _, _, rename_h) = rect(&app, "id:item-rename");

        if min_target > 0.0 {
            assert!(
                delete_h >= min_target,
                "{label}: expected single-line menu item height ({delete_h}) >= {min_target}"
            );
            assert!(
                check_h >= min_target,
                "{label}: expected checkbox menu item height ({check_h}) >= {min_target}"
            );
            assert!(
                rename_h >= min_target,
                "{label}: expected two-line menu item height ({rename_h}) >= {min_target}"
            );
            assert!(
                sub_h >= min_target,
                "{label}: expected submenu row height ({sub_h}) >= {min_target}"
            );
            assert_no_unnamed_pressables(&app);
        } else {
            assert!(
                delete_h < 44.0,
                "{label}: expected compact desktop menu item height ({delete_h}) < 44"
            );
            assert!(
                check_h < 44.0,
                "{label}: expected compact desktop checkbox item height ({check_h}) < 44"
            );
            assert!(
                sub_h < 44.0,
                "{label}: expected compact desktop submenu row height ({sub_h}) < 44"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 4. ContextMenu*: right-click, keyboard nav, disabled, single-delivery, Escape, unmount
// ---------------------------------------------------------------------------

#[component]
fn ContextMenuFixture() -> impl IntoElement {
    let selected = signal(SharedString::from("none"));
    let copy_count = signal(0u32);
    let disabled_count = signal(0u32);
    let pinned = signal(false);
    let ctx_disabled = signal(false);
    let mount_ctx = signal(true);
    let open_events = signal(0u32);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!("Overlay:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(text(move || {
            format!("Selected:{} Copy:{}", selected.get(), copy_count.get())
        }))
        .child(text(move || {
            format!(
                "Disabled:{} Pinned:{} Opens:{}",
                disabled_count.get(),
                pinned.get(),
                open_events.get()
            )
        }))
        .child(
            button()
                .test_id("toggle-ctx-disabled")
                .on_press(move |_: &()| ctx_disabled.set(!ctx_disabled.get_untracked()))
                .child("Toggle Disabled"),
        )
        .child(
            button()
                .test_id("toggle-ctx-mount")
                .on_press(move |_: &()| mount_ctx.set(!mount_ctx.get_untracked()))
                .child("Toggle Mount"),
        )
        .child(when(mount_ctx, move || {
            context_menu()
                .test_id("demo-ctx")
                .disabled(ctx_disabled)
                .on_open_change(move |event: &DropdownMenuEvent| {
                    if let DropdownMenuEvent::OpenChange(true, _) = *event {
                        open_events.set(open_events.get_untracked() + 1);
                    }
                })
                .trigger(
                    view()
                        .test_id("ctx-trigger")
                        .app_class("h-24 w-64 items-center justify-center rounded-md border border-border bg-card")
                        .child(text("Right-click target")),
                )
                .child(context_menu_label().child("Card"))
                .child(
                    context_menu_item()
                        .test_id("ctx-disabled-item")
                        .label("Unavailable")
                        .disabled(true)
                        .on_select(move |_: &()| {
                            disabled_count.set(disabled_count.get_untracked() + 1);
                        }),
                )
                .child(
                    context_menu_item()
                        .test_id("ctx-copy")
                        .label("Copy")
                        .icon("copy")
                        .shortcut("⌘C")
                        .on_select(move |_: &()| {
                            copy_count.set(copy_count.get_untracked() + 1);
                            selected.set(SharedString::from("copy"));
                        }),
                )
                .child(
                    context_menu_checkbox_item()
                        .test_id("ctx-pin")
                        .label("Pin")
                        .checked(pinned)
                        .close_on_select(false)
                        .on_select(move |_: &()| pinned.set(!pinned.get_untracked())),
                )
                .child(context_menu_separator())
                .child(
                    context_menu_sub()
                        .trigger_test_id("ctx-sub-more")
                        .label("More")
                        .child(
                            context_menu_item()
                                .test_id("ctx-archive")
                                .label("Archive")
                                .on_select(move |_: &()| {
                                    selected.set(SharedString::from("archive"));
                                }),
                        ),
                )
        }))
}

#[test]
fn context_menu_right_click_keyboard_disabled_escape_and_disappearing_trigger() {
    let mut app = Headless::start(desktop_config::<ContextMenuFixture>()).unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    assert!(app.shows("Selected:none Copy:0"));

    // Right-click opens ContextMenu and increments overlay_count.
    app.right_click("id:ctx-trigger").unwrap();
    app.wait_for("id:ctx-copy").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    assert_no_unnamed_pressables(&app);

    // Disabled item exposes disabled=true, rejects presses, and must NOT fire callback.
    let ctx_dis = app
        .screen()
        .accessibility(Some("id:ctx-disabled-item"))
        .unwrap()
        .expect("ctx-disabled-item a11y");
    assert!(ctx_dis.disabled);
    assert!(app.press("id:ctx-disabled-item").is_err());
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Disabled:0 Pinned:false Opens:1"));

    // Arrow down skips disabled item -> lands on Copy -> Enter selects ONCE and closes.
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for_gone("id:ctx-copy", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();
    app.wait_for("text:Selected:copy Copy:1").unwrap();

    // Escape closes ContextMenu cleanly.
    app.right_click("id:ctx-trigger").unwrap();
    app.wait_for("id:ctx-copy").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:ctx-copy", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Disappearing trigger while open drops overlay_count back to 0 cleanly.
    app.right_click("id:ctx-trigger").unwrap();
    app.wait_for("id:ctx-copy").unwrap();
    app.wait_for("text:Overlay:true Count:1").unwrap();
    app.press("id:toggle-ctx-mount").unwrap();
    app.wait_for_gone("id:ctx-copy", Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0").unwrap();

    // Remount, disable ContextMenu -> right-click does nothing.
    app.press("id:toggle-ctx-mount").unwrap();
    app.wait_for("id:ctx-trigger").unwrap();
    app.press("id:toggle-ctx-disabled").unwrap();
    app.right_click("id:ctx-trigger").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert!(!app.shows("Copy"));
    assert!(app.shows("Overlay:false Count:0"));
}

#[component]
fn ContextMenuRowSizeFixture() -> impl IntoElement {
    let open = signal(true);
    view().app_class("flex-1 bg-background p-4").child(
        context_menu()
            .open(move || Some(open.get()))
            .on_open_change(move |event: &DropdownMenuEvent| {
                if let DropdownMenuEvent::OpenChange(next, _) = *event {
                    open.set(next);
                }
            })
            .trigger(view().test_id("ctx-size-trigger").app_class("h-12 w-40"))
            .child(context_menu_item().test_id("ctx-row-item").label("Copy"))
            .child(
                context_menu_checkbox_item()
                    .test_id("ctx-row-check")
                    .label("Pin")
                    .checked(true),
            )
            .child(
                context_menu_sub()
                    .trigger_test_id("ctx-row-sub")
                    .label("More")
                    .child(context_menu_item().label("Archive")),
            ),
    )
}

#[test]
fn context_menu_phone_44_48_pt_and_desktop_compact_row_heights() {
    for (label, os, idiom, min_target) in [
        ("ios", Os::Ios, Idiom::Phone, 44.0_f32),
        ("android", Os::Android, Idiom::Phone, 48.0_f32),
        ("macos", Os::MacOs, Idiom::Desktop, 0.0_f32),
    ] {
        let mut config = EngineConfig::new(windowed_root::<ContextMenuRowSizeFixture>());
        config.viewport = size(px(1000.0), px(700.0));
        config.environment.os = os;
        config.environment.idiom = idiom;
        config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;

        let mut app = Headless::start(config).unwrap();
        app.wait_for("id:ctx-row-item").unwrap();

        let (_, _, _, item_h) = rect(&app, "id:ctx-row-item");
        let (_, _, _, check_h) = rect(&app, "id:ctx-row-check");
        let (_, _, _, sub_h) = rect(&app, "id:ctx-row-sub");

        if min_target > 0.0 {
            assert!(
                item_h >= min_target,
                "{label}: expected context menu item height ({item_h}) >= {min_target}"
            );
            assert!(
                check_h >= min_target,
                "{label}: expected context menu checkbox height ({check_h}) >= {min_target}"
            );
            assert!(
                sub_h >= min_target,
                "{label}: expected context menu submenu height ({sub_h}) >= {min_target}"
            );
            assert_no_unnamed_pressables(&app);
        } else {
            assert!(
                item_h < 44.0,
                "{label}: expected compact desktop context menu item height ({item_h}) < 44"
            );
            assert!(
                check_h < 44.0,
                "{label}: expected compact desktop context menu checkbox height ({check_h}) < 44"
            );
            assert!(
                sub_h < 44.0,
                "{label}: expected compact desktop context menu submenu height ({sub_h}) < 44"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 5. HoverCard: open/close delays, pointer handoff, passive overlay_count,
//    reduced motion, clean unmount mid-delay & while open
// ---------------------------------------------------------------------------

#[component]
fn HoverCardFixture() -> impl IntoElement {
    let mount_card = signal(true);

    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(text(move || {
            format!("Overlay:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(
            view()
                .test_id("hover-away")
                .app_class("h-10 w-40 bg-muted")
                .child(text("Away Area")),
        )
        .child(
            button()
                .test_id("toggle-hover-mount")
                .on_press(move |_: &()| mount_card.set(!mount_card.get_untracked()))
                .child("Toggle HoverCard"),
        )
        .child(when(mount_card, move || {
            hover_card()
                .test_id("demo-hover-card")
                .open_delay(200.0)
                .close_delay(200.0)
                .placement(Placement::Bottom)
                .trigger(
                    view()
                        .test_id("hover-trigger")
                        .app_class("h-10 w-40 items-center justify-center rounded-md bg-card")
                        .child(text("@northstar")),
                )
                .child(
                    view()
                        .test_id("hover-card-body")
                        .app_class("gap-1")
                        .child(text("Northstar Design System"))
                        .child(text("Hover preview content")),
                )
        }))
}

#[test]
fn hover_card_open_close_delays_passive_overlay_and_clean_unmount() {
    let mut app = Headless::start(desktop_config::<HoverCardFixture>()).unwrap();
    app.wait_for("id:hover-trigger").unwrap();

    // Hover trigger: not open immediately (open_delay = 200ms).
    app.hover("id:hover-trigger").unwrap();
    assert!(!app.shows("Northstar Design System"));

    // After open_delay elapses, HoverCard opens — and MUST NOT affect overlay_count().
    app.wait_for_within("id:hover-card-body", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Northstar Design System"));
    assert!(app.shows("Overlay:false Count:0"));

    // Moving pointer into the card keeps it open past close_delay.
    app.hover("id:hover-card-body").unwrap();
    app.wait(Duration::from_millis(260)).unwrap();
    assert!(app.shows("Northstar Design System"));

    // Moving pointer away does not close immediately; closes after close_delay.
    app.hover("id:hover-away").unwrap();
    assert!(app.shows("Northstar Design System"));
    app.wait_for_gone("id:hover-card-body", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Overlay:false Count:0"));

    // Unmount mid-open-delay cancels pending timer cleanly without panic.
    app.hover("id:hover-trigger").unwrap();
    app.press("id:toggle-hover-mount").unwrap();
    app.wait(Duration::from_millis(260)).unwrap();
    assert!(!app.shows("Northstar Design System"));

    // Remount, open, and unmount while open -> clean teardown.
    app.press("id:toggle-hover-mount").unwrap();
    app.wait_for("id:hover-trigger").unwrap();
    app.hover("id:hover-trigger").unwrap();
    app.wait_for_within("id:hover-card-body", Duration::from_secs(2))
        .unwrap();
    app.press("id:toggle-hover-mount").unwrap();
    app.wait_for_gone("id:hover-card-body", Duration::from_secs(1))
        .unwrap();
    assert!(app.shows("Overlay:false Count:0"));
}

#[test]
fn hover_card_respects_reduced_motion() {
    let mut config = desktop_config::<HoverCardFixture>();
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:hover-trigger").unwrap();

    app.hover("id:hover-trigger").unwrap();
    app.wait_for_within("id:hover-card-body", Duration::from_secs(2))
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:hover-card-body", Duration::from_secs(1))
        .unwrap();
    assert!(app.shows("Overlay:false Count:0"));
}

// ---------------------------------------------------------------------------
// 6. Toaster / Toast: imperative API, action/cancel, live accessibility,
//    phone safe-area insets, narrow panel, reduced motion, per-engine isolation,
//    controlled mode + remount
// ---------------------------------------------------------------------------

#[component]
fn ImperativeToasterFixture() -> impl IntoElement {
    let action_hits = signal(0u32);
    let cancel_hits = signal(0u32);
    let placement = signal(Anchor::BottomRight);
    let last_id = Rc::new(Cell::new(None::<SharedString>));
    let last_for_loading = Rc::clone(&last_id);
    let last_for_replace = Rc::clone(&last_id);
    let last_for_dismiss = Rc::clone(&last_id);

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!("Toasts:{} Overlay:{}", active_toast_count(), overlay_count())
        }))
        .child(text(move || {
            format!("Action:{} Cancel:{}", action_hits.get(), cancel_hits.get())
        }))
        .child(
            button()
                .test_id("btn-info")
                .on_press(|_: &()| {
                    let _ = toast_info("Info message");
                })
                .child("Info"),
        )
        .child(
            button()
                .test_id("btn-success")
                .on_press(|_: &()| {
                    let _ = ToastSpec::success("Saved")
                        .id("saved")
                        .description("Synced to cloud")
                        .persistent()
                        .show();
                })
                .child("Success"),
        )
        .child(
            button()
                .test_id("btn-warning")
                .on_press(|_: &()| {
                    let _ = toast_warning("Disk almost full");
                })
                .child("Warning"),
        )
        .child(
            button()
                .test_id("btn-error")
                .on_press(|_: &()| {
                    let _ = toast_error("Upload failed");
                })
                .child("Error"),
        )
        .child(
            button()
                .test_id("btn-loading")
                .on_press(move |_: &()| {
                    let id = toast_loading("Deploying…");
                    last_for_loading.set(Some(id));
                })
                .child("Loading"),
        )
        .child(
            button()
                .test_id("btn-replace-loading")
                .on_press(move |_: &()| {
                    if let Some(id) = last_for_replace.take() {
                        let _ = ToastSpec::success("Deployed").id(id).persistent().show();
                    }
                })
                .child("Finish Loading"),
        )
        .child(
            button()
                .test_id("btn-action-toast")
                .on_press(move |_: &()| {
                    let _ = ToastSpec::info("Item archived")
                        .id("act")
                        .description("You can undo this")
                        .persistent()
                        .action("Undo", move || {
                            action_hits.set(action_hits.get_untracked() + 1);
                        })
                        .cancel("Keep", move || {
                            cancel_hits.set(cancel_hits.get_untracked() + 1);
                        })
                        .show();
                })
                .child("Action Toast"),
        )
        .child(
            button()
                .test_id("btn-short-toast")
                .on_press(|_: &()| {
                    let _ = ToastSpec::info("Ephemeral")
                        .id("short")
                        .duration(Some(Duration::from_millis(350)))
                        .dismiss_label("Custom Dismiss Ephemeral")
                        .show();
                })
                .child("Short Toast"),
        )
        .child(
            button()
                .test_id("btn-dismiss-one")
                .on_press(move |_: &()| {
                    if let Some(id) = last_for_dismiss.take() {
                        toast_dismiss(Some(&id));
                    } else {
                        toast_dismiss(Some("saved"));
                    }
                })
                .child("Dismiss One"),
        )
        .child(
            button()
                .test_id("btn-clear-all")
                .on_press(|_: &()| toast_clear())
                .child("Clear All"),
        )
        .child(
            button()
                .test_id("btn-top-right")
                .on_press(move |_: &()| placement.set(Anchor::TopRight))
                .child("Top Right"),
        )
        .child(
            button()
                .test_id("btn-locale-fr")
                .on_press(|_: &()| {
                    set_ui_strings(UiStrings::new("Fermer", "Chargement", "Choisir", |t| {
                        format!("Ignorer {t}")
                    }));
                })
                .child("FR Locale"),
        )
        .child(toaster().placement(placement))
}

#[test]
fn toaster_imperative_api_actions_accessibility_auto_dismiss_and_locale() {
    let mut config = desktop_config::<ImperativeToasterFixture>();
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:Toasts:0 Overlay:0").unwrap();
    assert!(app.shows("Action:0 Cancel:0"));

    // Enqueue success toast with description.
    app.press("id:btn-success").unwrap();
    app.wait_for("id:toast-stack").unwrap();
    assert!(app.shows("Saved"));
    assert!(app.shows("Synced to cloud"));
    assert!(app.shows("Toasts:1 Overlay:0"));

    // Desktop width matches 360 pt (max-w-90) and live alert accessibility + dismiss label.
    let (_, _, stack_w, _) = rect(&app, "id:toast-stack");
    assert_eq!(stack_w, 360.0);

    let alert_a11y = app
        .screen()
        .accessibility(Some("id:toast-item-saved"))
        .unwrap()
        .expect("toast alert a11y");
    assert_eq!(alert_a11y.role, Some(AccessibilityRole::Alert));
    assert_eq!(alert_a11y.name.as_str(), "Saved");

    let close_a11y = app
        .screen()
        .accessibility(Some("id:toast-item-saved-close"))
        .unwrap()
        .expect("toast close a11y");
    assert_eq!(close_a11y.name.as_str(), "Dismiss Saved");
    assert_no_unnamed_pressables(&app);

    // Live UiStrings update updates close button accessible name reactively.
    app.press("id:btn-locale-fr").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    let close_fr = app
        .screen()
        .accessibility(Some("id:toast-item-saved-close"))
        .unwrap()
        .expect("toast close fr a11y");
    assert_eq!(close_fr.name.as_str(), "Ignorer Saved");

    // Escape does NOT dismiss Toaster when close_on_escape is false (default).
    app.press_key("escape").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Saved"));

    // Dismiss via close button removes immediately under reduced motion.
    app.press("id:toast-item-saved-close").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:Toasts:0 Overlay:0").unwrap();

    // Loading toast -> replaced in-place by Success with same id -> dismissed.
    app.press("id:btn-loading").unwrap();
    app.wait_for("text:Deploying…").unwrap();
    app.press("id:btn-replace-loading").unwrap();
    app.wait_for("text:Deployed").unwrap();
    assert!(!app.shows("Deploying…"));
    app.press("id:btn-clear-all").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();

    // Action button fires once and dismisses toast.
    app.press("id:btn-action-toast").unwrap();
    app.wait_for("id:toast-item-act-action").unwrap();
    app.press("id:toast-item-act-action").unwrap();
    app.wait_for("text:Action:1 Cancel:0").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();

    // Cancel button fires once and dismisses toast.
    app.press("id:btn-action-toast").unwrap();
    app.wait_for("id:toast-item-act-cancel").unwrap();
    app.press("id:toast-item-act-cancel").unwrap();
    app.wait_for("text:Action:1 Cancel:1").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();

    // Short duration toast shows with custom dismiss_label and auto-dismisses cleanly.
    app.press("id:btn-short-toast").unwrap();
    app.wait_for("text:Ephemeral").unwrap();
    let short_close = app
        .screen()
        .accessibility(Some("id:toast-item-short-close"))
        .unwrap()
        .expect("short toast close a11y");
    assert_eq!(short_close.name.as_str(), "Custom Dismiss Ephemeral");
    app.wait_for_gone("id:toast-overlay", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Toasts:0 Overlay:0"));

    // Info / warning / error kinds all enqueue & clear cleanly.
    app.press("id:btn-info").unwrap();
    app.press("id:btn-warning").unwrap();
    app.press("id:btn-error").unwrap();
    app.wait_for("text:Toasts:3 Overlay:0").unwrap();
    app.press("id:btn-clear-all").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();
    assert!(app.shows("Toasts:0 Overlay:0"));
}

#[test]
fn toaster_phone_375pt_safe_area_insets_and_narrow_panel_layout() {
    // 1. 375x812 phone with top=47, bottom=34 safe areas (matches overlays.test.tsx:121-128).
    let mut phone = Headless::start(phone_config::<ImperativeToasterFixture>(Os::Ios)).unwrap();
    phone.wait_for("id:btn-success").unwrap();
    phone.press("id:btn-success").unwrap();
    phone.wait_for("id:toast-stack").unwrap();

    let (sx, sy, sw, sh) = rect(&phone, "id:toast-stack");
    assert_eq!(sx, 16.0);
    assert_eq!(sx + sw, 359.0);
    assert_eq!(sy + sh, 812.0 - 34.0 - 16.0);

    // Switch placement to TopRight -> stays below top safe area (47 + 16 = 63).
    phone.press("id:btn-top-right").unwrap();
    phone.wait(Duration::from_millis(40)).unwrap();
    let (tx, ty, tw, _) = rect(&phone, "id:toast-stack");
    assert_eq!(tx, 16.0);
    assert_eq!(tx + tw, 359.0);
    assert_eq!(ty, 47.0 + 16.0);

    // 2. Narrow panel layout (280x600 desktop side panel): fits within 16 pt horizontal gutters.
    let mut narrow_cfg = desktop_config::<ImperativeToasterFixture>();
    narrow_cfg.viewport = size(px(280.0), px(600.0));
    let mut narrow = Headless::start(narrow_cfg).unwrap();
    narrow.wait_for("id:btn-success").unwrap();
    narrow.press("id:btn-success").unwrap();
    narrow.wait_for("id:toast-stack").unwrap();

    let (nx, _, nw, _) = rect(&narrow, "id:toast-stack");
    assert_eq!(nx, 16.0);
    assert_eq!(nx + nw, 280.0 - 16.0);
    let (cx, _, cw, _) = rect(&narrow, "id:toast-item-saved-close");
    assert!(
        cx + cw <= 280.0 - 16.0,
        "close button must not overflow narrow panel: ({cx}, {cw})"
    );
}

#[component]
fn IsolatedEngineToastFixture() -> impl IntoElement {
    let label = signal(SharedString::from("none"));

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || format!("Count:{}", active_toast_count())))
        .child(text(move || format!("Tag:{}", label.get())))
        .child(
            button()
                .test_id("push-a")
                .on_press(move |_: &()| {
                    label.set(SharedString::from("A"));
                    let _ = ToastSpec::success("Only In Engine A")
                        .id("only-a")
                        .persistent()
                        .show();
                })
                .child("Push A"),
        )
        .child(
            button()
                .test_id("push-b")
                .on_press(move |_: &()| {
                    label.set(SharedString::from("B"));
                    let _ = ToastSpec::error("Only In Engine B")
                        .id("only-b")
                        .persistent()
                        .show();
                })
                .child("Push B"),
        )
        .child(
            button()
                .test_id("clear")
                .on_press(|_: &()| toast_clear())
                .child("Clear"),
        )
        .child(toaster())
}

#[test]
fn toaster_is_strictly_isolated_per_engine_with_zero_process_globals() {
    let mut cfg_a = desktop_config::<IsolatedEngineToastFixture>();
    cfg_a.environment.reduce_motion = true;
    let mut cfg_b = desktop_config::<IsolatedEngineToastFixture>();
    cfg_b.environment.reduce_motion = true;

    let mut engine_a = Headless::start(cfg_a).unwrap();
    let mut engine_b = Headless::start(cfg_b).unwrap();

    engine_a.wait_for("text:Count:0").unwrap();
    engine_b.wait_for("text:Count:0").unwrap();

    // Enqueue in Engine A: MUST NOT leak into Engine B.
    engine_a.press("id:push-a").unwrap();
    engine_a.wait_for("text:Only In Engine A").unwrap();
    assert!(engine_a.shows("Count:1"));

    engine_b.wait(Duration::from_millis(30)).unwrap();
    assert!(engine_b.shows("Count:0"));
    assert!(!engine_b.shows("Only In Engine A"));

    // Enqueue in Engine B: MUST NOT leak into Engine A.
    engine_b.press("id:push-b").unwrap();
    engine_b.wait_for("text:Only In Engine B").unwrap();
    assert!(engine_b.shows("Count:1"));

    engine_a.wait(Duration::from_millis(30)).unwrap();
    assert!(engine_a.shows("Count:1"));
    assert!(!engine_a.shows("Only In Engine B"));

    // Clearing Engine B MUST NOT affect Engine A.
    engine_b.press("id:clear").unwrap();
    engine_b
        .wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();
    assert!(engine_b.shows("Count:0"));

    engine_a.wait(Duration::from_millis(30)).unwrap();
    assert!(engine_a.shows("Count:1"));
    assert!(engine_a.shows("Only In Engine A"));
}

#[component]
fn ControlledToasterFixture() -> impl IntoElement {
    let shown = signal(false);
    let title_lang = signal(SharedString::from("Saved"));
    let dismissed_count = Arc::new(AtomicUsize::new(0));
    let dismissed_for_toast = Arc::clone(&dismissed_count);
    let dismissed_display = signal(0usize);

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!("Shown:{} Dismissed:{}", shown.get(), dismissed_display.get())
        }))
        .child(text(move || format!("Overlay:{}", overlay_count())))
        .child(
            button()
                .test_id("show-controlled-toast")
                .on_press(move |_: &()| shown.set(true))
                .child("Show"),
        )
        .child(
            button()
                .test_id("switch-lang")
                .on_press(move |_: &()| title_lang.set(SharedString::from("Enregistré")))
                .child("Lang"),
        )
        .child(
            toaster()
                .controlled(true)
                .has_toasts(shown)
                .child(
                    toast()
                        .test_id("ctrl-toast")
                        .close_test_id("ctrl-toast-close")
                        .kind(ToastKind::Success)
                        .title(title_lang)
                        .transition_status(ToastTransitionStatus::Present)
                        .on_dismiss(move |_: &()| {
                            let n = dismissed_for_toast.fetch_add(1, Ordering::SeqCst) + 1;
                            dismissed_display.set(n);
                            shown.set(false);
                        }),
                ),
        )
}

#[test]
fn controlled_toaster_mounts_updates_reactively_unmounts_and_remounts_cleanly() {
    let mut app = Headless::start(desktop_config::<ControlledToasterFixture>()).unwrap();
    app.wait_for("text:Shown:false Dismissed:0").unwrap();
    assert!(app.shows("Overlay:0"));
    assert!(!app.screen().matches("id:toast-overlay").unwrap());

    // First mount
    app.press("id:show-controlled-toast").unwrap();
    app.wait_for("id:ctrl-toast").unwrap();
    assert!(app.shows("Saved"));
    assert!(app.shows("Overlay:0"));

    // Reactive title update
    app.press("id:switch-lang").unwrap();
    app.wait_for("text:Enregistré").unwrap();

    // Dismiss -> unmounts overlay cleanly
    app.press("id:ctrl-toast-close").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:Shown:false Dismissed:1").unwrap();
    assert!(app.shows("Overlay:0"));

    // Remount -> works cleanly with zero stale state
    app.press("id:show-controlled-toast").unwrap();
    app.wait_for("id:ctrl-toast").unwrap();
    assert!(app.shows("Enregistré"));
    app.press("id:ctrl-toast-close").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:Shown:false Dismissed:2").unwrap();
    assert!(app.shows("Overlay:0"));

    // Sanity check ToastText dynamic helper directly
    let dynamic_copy = ToastText::dynamic(|| SharedString::from("Dynamic text"));
    assert_eq!(dynamic_copy.read().as_ref(), "Dynamic text");
}

#[test]
fn toaster_normal_motion_lifecycle_enters_dismisses_and_unmounts() {
    let mut config = desktop_config::<ImperativeToasterFixture>();
    config.environment.reduce_motion = false;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:Toasts:0 Overlay:0").unwrap();

    app.press("id:btn-success").unwrap();
    app.wait_for("id:toast-item-saved").unwrap();
    assert!(app.shows("Saved"));
    assert!(app.shows("Toasts:1 Overlay:0"));

    // Dismissing triggers normal exit duration (200 ms) and unmounts cleanly.
    app.press("id:toast-item-saved-close").unwrap();
    app.wait_for_gone("id:toast-overlay", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Toasts:0 Overlay:0").unwrap();
}

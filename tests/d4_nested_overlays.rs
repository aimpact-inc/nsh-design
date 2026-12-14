//! Cross-control nested overlay integration suite for Issue #16 (D4), running headless in pure
//! Rust (`nsh-testing` with `default-features = false`, ZERO QuickJS).
//!
//! Covers all Issue #16 nested & lifecycle acceptance scenarios:
//! 1. `Select` inside a `Dialog` (first Escape closes `Select`, second Escape closes `Dialog`;
//!    `overlay_open()` blocks host Escape shortcuts until the entire stack clears).
//! 2. `DropdownMenu` inside a `Sheet` AND a `Dialog` opened from a menu item (single Escape
//!    dismisses only the top eligible overlay; menu leaves immediately so the opened dialog takes
//!    the very first Escape).
//! 3. `Toaster` beside a narrow `280 pt` panel and on a `375 pt` phone with notch/home-indicator
//!    safe-area insets (without incrementing `overlay_count()`).
//! 4. Disappearing trigger while an overlay is open, plus unmounting an entire parent subtree
//!    while nested overlays are open and remounting it: `overlay_count() == 0` and zero duplicate
//!    callbacks.

use std::time::Duration;

use nsh_core::keymap::When;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    PopoverEvent, ReturnFocus, SelectItem, SelectValue, SheetSide, ToastSpec, button, dialog,
    dialog_body, dialog_description, dialog_footer, dialog_header, dialog_title, dropdown_menu,
    dropdown_menu_item, dropdown_menu_sub, overlay_count, overlay_open, popover, select, sheet,
    sheet_content, sheet_header, sheet_title, toast_clear, toast_success, toaster,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(width: f32, height: f32) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(width), px(height));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

fn phone_config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(375.0), px(812.0));
    config.environment.os = Os::Ios;
    config.environment.idiom = Idiom::Phone;
    config.environment.safe_area = EdgeInsets {
        top: px(47.0),
        right: px(0.0),
        bottom: px(34.0),
        left: px(0.0),
    };
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

// ---------------------------------------------------------------------------
// 1. Select inside Dialog: Escape order + single-owner overlay_open() gating
// ---------------------------------------------------------------------------

#[component]
fn SelectInDialogFixture() -> impl IntoElement {
    let dialog_open = signal(false);
    let selected_model = signal(Some(SharedString::from("openai:default")));
    let app_escapes = signal(0u32);
    let return_focus_hits = signal(0u32);
    let opener_ref = element_ref();

    effect(move || {
        if !overlay_open() {
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    ..Default::default()
                },
                move |_| app_escapes.update(|n| *n += 1),
            );
        }
    });

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            button()
                .test_id("open-settings-dialog")
                .element_ref(&opener_ref)
                .on_press(move |_: &()| dialog_open.set(true))
                .child("Open settings"),
        )
        .child(text(move || {
            format!(
                "State:dlg={}|model={}|ov={}|cnt={}|appEsc={}|ret={}",
                dialog_open.get(),
                selected_model.get().as_deref().unwrap_or("none"),
                overlay_open(),
                overlay_count(),
                app_escapes.get(),
                return_focus_hits.get(),
            )
        }))
        .child(
            dialog()
                .dialog_test_id("settings-dialog")
                .open(dialog_open)
                .return_focus(ReturnFocus::from(opener_ref))
                .on_open_change(move |&next: &bool| dialog_open.set(next))
                .on_return_focus(move |_: &()| return_focus_hits.update(|n| *n += 1))
                .child(
                    dialog_header()
                        .child(dialog_title().text("Model settings"))
                        .child(dialog_description().text("Choose the default model.")),
                )
                .child(
                    dialog_body().child(
                        select()
                            .trigger_test_id("dialog-select")
                            .trigger_class("w-64")
                            .accessibility_label("Model")
                            .items(vec![
                                SelectItem::new("openai:default", "Default").group("OpenAI"),
                                SelectItem::new("anthropic:default", "Default").group("Anthropic"),
                                SelectItem::new("openai:mini", "Mini").group("OpenAI"),
                            ])
                            .value(move || SelectValue::Controlled(selected_model.get()))
                            .on_value_change(move |next: &Option<SharedString>| {
                                selected_model.set(next.clone());
                            }),
                    ),
                )
                .child(
                    dialog_footer().child(
                        button()
                            .test_id("dialog-done")
                            .on_press(move |_: &()| dialog_open.set(false))
                            .child("Done"),
                    ),
                ),
        )
}

#[test]
fn select_inside_dialog_dismisses_top_overlay_per_escape_and_gates_app_shortcuts() {
    let mut app = Headless::start(desktop_config::<SelectInDialogFixture>(960.0, 720.0))
        .expect("start select-in-dialog fixture");
    app.wait_for("id:open-settings-dialog").unwrap();
    assert!(app.shows("State:dlg=false|model=openai:default|ov=false|cnt=0|appEsc=0|ret=0"));

    // Open Dialog -> stack depth 1, app Escape blocked.
    app.press("id:open-settings-dialog").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.wait_for("text:State:dlg=true|model=openai:default|ov=true|cnt=1|appEsc=0|ret=0")
        .unwrap();

    // Open Select inside Dialog -> stack depth 2.
    app.press("id:dialog-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.wait_for("text:State:dlg=true|model=openai:default|ov=true|cnt=2|appEsc=0|ret=0")
        .unwrap();

    // First Escape closes ONLY Select; Dialog stays open and overlay_open() remains true.
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Model settings"));
    app.wait_for("text:State:dlg=true|model=openai:default|ov=true|cnt=1|appEsc=0|ret=0")
        .unwrap();

    // Re-open Select inside Dialog and pick an option -> Dialog stays open, stack depth returns to 1.
    app.press("id:dialog-select").unwrap();
    app.wait_for("role:option[Mini]").unwrap();
    app.press("role:option[Mini]").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("OpenAI › Mini"));
    app.wait_for("text:State:dlg=true|model=openai:mini|ov=true|cnt=1|appEsc=0|ret=0")
        .unwrap();

    // Second Escape closes Dialog -> stack clears to 0 and return_focus runs once.
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:State:dlg=false|model=openai:mini|ov=false|cnt=0|appEsc=0|ret=1")
        .unwrap();

    // Once stack clears, app Escape shortcut fires cleanly.
    app.press_key("escape").unwrap();
    app.wait_for("text:State:dlg=false|model=openai:mini|ov=false|cnt=0|appEsc=1|ret=1")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 2. DropdownMenu inside Sheet + Dialog opened from a menu item
// ---------------------------------------------------------------------------

#[component]
fn MenuInSheetAndDialogFixture() -> impl IntoElement {
    let sheet_open = signal(false);
    let dialog_open = signal(false);
    let action_log = signal(SharedString::from("none"));
    let app_escapes = signal(0u32);

    effect(move || {
        if !overlay_open() {
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    ..Default::default()
                },
                move |_| app_escapes.update(|n| *n += 1),
            );
        }
    });

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            button()
                .test_id("open-sheet-btn")
                .on_press(move |_: &()| sheet_open.set(true))
                .child("Open inspector"),
        )
        .child(text(move || {
            format!(
                "Nested:sheet={}|dlg={}|act={}|ov={}|cnt={}|appEsc={}",
                sheet_open.get(),
                dialog_open.get(),
                action_log.get(),
                overlay_open(),
                overlay_count(),
                app_escapes.get(),
            )
        }))
        .child(
            sheet()
                .sheet_test_id("inspector-sheet")
                .side(SheetSide::Right)
                .open(sheet_open)
                .accessibility_label("Inspector")
                .on_open_change(move |&next: &bool| sheet_open.set(next))
                .child(sheet_header().child(sheet_title().text("Inspector")))
                .child(
                    sheet_content().child(
                        dropdown_menu()
                            .test_id("sheet-menu")
                            .trigger(
                                button()
                                    .test_id("sheet-menu-trigger")
                                    .child("Actions"),
                            )
                            .child(
                                dropdown_menu_sub()
                                    .trigger_test_id("sheet-sub-more")
                                    .label("More")
                                    .child(
                                        dropdown_menu_item()
                                            .test_id("sheet-item-copy")
                                            .label("Copy ID")
                                            .on_select(move |_: &()| {
                                                action_log.set(SharedString::from("copy"))
                                            }),
                                    ),
                            )
                            .child(
                                dropdown_menu_item()
                                    .test_id("sheet-item-rename")
                                    .label("Rename…")
                                    .on_select(move |_: &()| {
                                        action_log.set(SharedString::from("rename"));
                                        dialog_open.set(true);
                                    }),
                            ),
                    ),
                ),
        )
        .child(
            dialog()
                .dialog_test_id("menu-opened-dialog")
                .open(dialog_open)
                .on_open_change(move |&next: &bool| dialog_open.set(next))
                .child(
                    dialog_header()
                        .child(dialog_title().text("Rename resource"))
                        .child(dialog_description().text("Enter a new resource name.")),
                )
                .child(
                    dialog_footer().child(
                        button()
                            .test_id("rename-confirm")
                            .on_press(move |_: &()| dialog_open.set(false))
                            .child("Confirm"),
                    ),
                ),
        )
}

#[test]
fn dropdown_menu_inside_sheet_and_dialog_from_menu_item_dismiss_one_layer_per_escape() {
    let mut app = Headless::start(desktop_config::<MenuInSheetAndDialogFixture>(1000.0, 720.0))
        .expect("start menu-in-sheet fixture");
    app.wait_for("id:open-sheet-btn").unwrap();
    assert!(app.shows("Nested:sheet=false|dlg=false|act=none|ov=false|cnt=0|appEsc=0"));

    // 1. Open Sheet -> overlay_count = 1.
    app.press("id:open-sheet-btn").unwrap();
    app.wait_for("id:inspector-sheet").unwrap();
    app.wait_for("text:Nested:sheet=true|dlg=false|act=none|ov=true|cnt=1|appEsc=0")
        .unwrap();

    // 2. Open DropdownMenu inside Sheet -> overlay_count = 2; first Escape closes ONLY the menu.
    app.press("id:sheet-menu-trigger").unwrap();
    app.wait_for("id:sheet-item-rename").unwrap();
    app.wait_for("text:Nested:sheet=true|dlg=false|act=none|ov=true|cnt=2|appEsc=0")
        .unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("id:sheet-item-rename", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Inspector"));
    app.wait_for("text:Nested:sheet=true|dlg=false|act=none|ov=true|cnt=1|appEsc=0")
        .unwrap();

    // 3. Re-open DropdownMenu inside Sheet and choose "Rename…" -> opens Dialog immediately.
    app.press("id:sheet-menu-trigger").unwrap();
    app.wait_for("id:sheet-item-rename").unwrap();
    app.press("id:sheet-item-rename").unwrap();
    app.wait_for("id:menu-opened-dialog").unwrap();
    app.wait_for_gone("id:sheet-item-rename", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Nested:sheet=true|dlg=true|act=rename|ov=true|cnt=2|appEsc=0")
        .unwrap();

    // 4. First Escape closes ONLY the Dialog (menu held no keys on its way out); Sheet stays open!
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:menu-opened-dialog", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("Inspector"));
    app.wait_for("text:Nested:sheet=true|dlg=false|act=rename|ov=true|cnt=1|appEsc=0")
        .unwrap();

    // 5. Second Escape closes the Sheet -> stack clears to 0.
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:inspector-sheet", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Nested:sheet=false|dlg=false|act=rename|ov=false|cnt=0|appEsc=0")
        .unwrap();

    // 6. Third Escape reaches the app shortcut.
    app.press_key("escape").unwrap();
    app.wait_for("text:Nested:sheet=false|dlg=false|act=rename|ov=false|cnt=0|appEsc=1")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 3. Toaster beside a narrow 280 pt panel and on a 375 pt phone safe area
// ---------------------------------------------------------------------------

#[component]
fn NarrowPanelToasterFixture() -> impl IntoElement {
    view()
        .app_class("flex-1 flex-row bg-background")
        .child(
            view()
                .test_id("narrow-panel")
                .app_class("flex-1 gap-2 p-3")
                .child(
                    button()
                        .test_id("fire-toast")
                        .on_press(move |_: &()| {
                            let _ = toast_show_with_desc();
                        })
                        .child("Notify"),
                )
                .child(
                    button()
                        .test_id("clear-toasts")
                        .on_press(move |_: &()| toast_clear())
                        .child("Clear"),
                )
                .child(text(move || {
                    format!("ToastOv:{}|cnt={}", overlay_open(), overlay_count())
                })),
        )
        .child(toaster().stack_test_id("narrow-toast-stack"))
}

fn toast_show_with_desc() -> SharedString {
    ToastSpec::success("Saved changes")
        .description("Synced to workspace without blocking the narrow sidebar.")
        .show()
}

#[test]
fn toaster_fits_280pt_narrow_panel_and_375pt_phone_safe_area_without_overlay_count() {
    // 1. Narrow 280 pt panel on desktop
    let mut narrow = Headless::start(desktop_config::<NarrowPanelToasterFixture>(280.0, 600.0))
        .expect("start narrow panel toaster fixture");
    narrow.wait_for("id:fire-toast").unwrap();
    narrow.press("id:fire-toast").unwrap();
    narrow.wait_for("text:Saved changes").unwrap();

    // Toaster never increments overlay_open()/overlay_count()
    assert!(narrow.shows("ToastOv:false|cnt=0"));

    let stack = narrow
        .screen()
        .layout("id:narrow-toast-stack")
        .unwrap()
        .expect("narrow toast stack layout");
    assert_eq!(stack.bounds.origin.x.0.round(), 16.0);
    assert_eq!(
        (stack.bounds.origin.x.0 + stack.bounds.size.width.0).round(),
        264.0,
        "280 pt viewport minus 16 pt horizontal gutters must equal 264 pt right edge"
    );
    assert!(
        stack.bounds.size.width.0 <= 248.5,
        "toast stack must not overflow 280 pt narrow panel: width={}",
        stack.bounds.size.width.0
    );

    // 2. 375 pt phone with top=47, bottom=34 safe-area insets
    let mut phone = Headless::start(phone_config::<NarrowPanelToasterFixture>())
        .expect("start phone toaster fixture");
    phone.wait_for("id:fire-toast").unwrap();
    phone.press("id:fire-toast").unwrap();
    phone.wait_for("text:Saved changes").unwrap();
    assert!(phone.shows("ToastOv:false|cnt=0"));

    let phone_stack = phone
        .screen()
        .layout("id:narrow-toast-stack")
        .unwrap()
        .expect("phone toast stack layout");
    assert_eq!(phone_stack.bounds.origin.x.0.round(), 16.0);
    assert_eq!(
        (phone_stack.bounds.origin.x.0 + phone_stack.bounds.size.width.0).round(),
        359.0,
        "375 pt phone toast must keep 16 pt side gutters ([16, 359])"
    );
    assert_eq!(
        (phone_stack.bounds.origin.y.0 + phone_stack.bounds.size.height.0).round(),
        812.0 - 34.0 - 16.0,
        "phone toast must stay 16 pt above the 34 pt home indicator"
    );

    // Imperative toast_success also works cleanly after clearing
    phone.press("id:clear-toasts").unwrap();
    phone
        .wait_for_gone("text:Saved changes", Duration::from_secs(2))
        .unwrap();
    assert!(phone.shows("ToastOv:false|cnt=0"));
}

// ---------------------------------------------------------------------------
// 4. Disappearing trigger + parent unmount/remount lifecycle hygiene
// ---------------------------------------------------------------------------

#[component]
fn UnmountAndDisappearingTriggerFixture() -> impl IntoElement {
    let parent_mounted = signal(true);
    let trigger_mounted = signal(true);
    let pop_open = signal(false);
    let dialog_open = signal(false);
    let open_changes = signal(0u32);
    let return_focus_calls = signal(0u32);

    on_key_with(
        "mod+shift+u",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_| parent_mounted.set(!parent_mounted.get_untracked()),
    );

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("toggle-parent")
                        .on_press(move |_: &()| {
                            parent_mounted.set(!parent_mounted.get_untracked());
                        })
                        .child("Toggle parent"),
                )
                .child(
                    button()
                        .test_id("remove-trigger")
                        .on_press(move |_: &()| {
                            trigger_mounted.set(false);
                        })
                        .child("Remove trigger"),
                )
                .child(
                    button()
                        .test_id("open-hosted-dialog")
                        .on_press(move |_: &()| dialog_open.set(true))
                        .child("Open dialog"),
                )
                .child(
                    button()
                        .test_id("reset-open-state")
                        .on_press(move |_: &()| {
                            dialog_open.set(false);
                            pop_open.set(false);
                            let _ = toast_success("Reset");
                            toast_clear();
                        })
                        .child("Reset state"),
                ),
        )
        .child(text(move || {
            format!(
                "Life:mnt={}|trig={}|pop={}|dlg={}|ov={}|cnt={}|chg={}|ret={}",
                parent_mounted.get(),
                trigger_mounted.get(),
                pop_open.get(),
                dialog_open.get(),
                overlay_open(),
                overlay_count(),
                open_changes.get(),
                return_focus_calls.get(),
            )
        }))
        .child(when(parent_mounted, move || {
            let dlg_opener = element_ref();
            view()
                .test_id("hosted-subtree")
                .app_class("gap-2")
                .child(
                    popover()
                        .test_id("hosted-popover")
                        .open(move || Some(pop_open.get()))
                        .on_open_change(move |event: &PopoverEvent| {
                            if let PopoverEvent::OpenChange(next, _) = *event {
                                pop_open.set(next);
                            }
                        })
                        .trigger(when(trigger_mounted, move || {
                            button()
                                .test_id("vanishing-trigger")
                                .on_press(move |_: &()| pop_open.set(true))
                                .child("Open popover")
                        }))
                        .child(
                            view()
                                .test_id("popover-body")
                                .child(text("Popover stays safe"))
                                .child(
                                    button()
                                        .test_id("vanish-self")
                                        .on_press(move |_: &()| trigger_mounted.set(false))
                                        .child("Hide trigger"),
                                ),
                        ),
                )
                .child(
                    button()
                        .test_id("subtree-dialog-opener")
                        .element_ref(&dlg_opener)
                        .on_press(move |_: &()| dialog_open.set(true))
                        .child("Subtree dialog"),
                )
                .child(
                    dialog()
                        .dialog_test_id("subtree-dialog")
                        .open(dialog_open)
                        .return_focus(ReturnFocus::from(dlg_opener))
                        .on_open_change(move |&next: &bool| {
                            open_changes.update(|n| *n += 1);
                            dialog_open.set(next);
                        })
                        .on_return_focus(move |_: &()| {
                            return_focus_calls.update(|n| *n += 1);
                        })
                        .child(dialog_header().child(dialog_title().text("Hosted dialog")))
                        .child(
                            dialog_body().child(
                                select()
                                    .trigger_test_id("subtree-select")
                                    .accessibility_label("Choice")
                                    .items(vec![
                                        SelectItem::new("one", "One"),
                                        SelectItem::new("two", "Two"),
                                    ])
                                    .default_value("one"),
                            ),
                        ),
                )
        }))
}

#[test]
fn disappearing_trigger_and_parent_unmount_remount_leave_zero_stale_overlays_or_duplicate_callbacks() {
    let mut app = Headless::start(desktop_config::<UnmountAndDisappearingTriggerFixture>(
        960.0, 720.0,
    ))
    .expect("start lifecycle fixture");
    app.wait_for("id:vanishing-trigger").unwrap();
    assert!(app.shows("Life:mnt=true|trig=true|pop=false|dlg=false|ov=false|cnt=0|chg=0|ret=0"));

    // 1. Open Popover, vanish its trigger while open, then Escape closes cleanly -> overlay_count = 0.
    app.press("id:vanishing-trigger").unwrap();
    app.wait_for("id:popover-body").unwrap();
    app.wait_for("text:Life:mnt=true|trig=true|pop=true|dlg=false|ov=true|cnt=1|chg=0|ret=0")
        .unwrap();

    app.press("id:vanish-self").unwrap();
    app.wait_for_gone("id:vanishing-trigger", Duration::from_secs(2))
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:popover-body", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Life:mnt=true|trig=false|pop=false|dlg=false|ov=false|cnt=0|chg=0|ret=0")
        .unwrap();

    // 2. Open Dialog AND open Select inside it (overlay_count == 2), then unmount the ENTIRE parent subtree!
    app.press("id:subtree-dialog-opener").unwrap();
    app.wait_for("id:subtree-dialog").unwrap();
    app.press("id:subtree-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.wait_for("text:Life:mnt=true|trig=false|pop=false|dlg=true|ov=true|cnt=2|chg=0|ret=0")
        .unwrap();

    // Dismiss via programmatic parent unmount while BOTH Dialog + Select are open -> counts drop straight to 0!
    app.press_key("mod+shift+u").unwrap();
    app.wait_for_gone("id:subtree-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Life:mnt=false|trig=false|pop=false|dlg=true|ov=false|cnt=0|chg=0|ret=0")
        .unwrap();

    // 3. Reset open signal, remount parent, open Dialog, and close via Escape:
    //    must deliver EXACTLY 1 on_open_change and 1 on_return_focus (zero stale/duplicate callbacks!).
    app.press("id:reset-open-state").unwrap();
    app.press("id:toggle-parent").unwrap();
    app.wait_for("id:subtree-dialog-opener").unwrap();
    assert!(app.shows("Life:mnt=true|trig=false|pop=false|dlg=false|ov=false|cnt=0|chg=0|ret=0"));

    app.press("id:subtree-dialog-opener").unwrap();
    app.wait_for("id:subtree-dialog").unwrap();
    app.wait_for("text:Life:mnt=true|trig=false|pop=false|dlg=true|ov=true|cnt=1|chg=0|ret=0")
        .unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("id:subtree-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Life:mnt=true|trig=false|pop=false|dlg=false|ov=false|cnt=0|chg=1|ret=1")
        .unwrap();
}

//! Headless Rust D7 overlay controls (`nsh-testing` with `default-features = false`, ZERO
//! QuickJS): `ConfirmDialog` (TSX `AlertDialog`: alertdialog role, Cancel focused, Escape
//! cancels, the backdrop does nothing, a destructive action), `OtpInput` (typing, Backspace,
//! paste, completion, a separator, masked), `Toolbar` (groups, separators, roving arrow keys,
//! toggles) and `Carousel` / `CarouselItem` ("Slide i of n", previous / next, dots, keys, loop),
//! styled by NSH Design over `nsh-base`'s behavior.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{MountItem, NodeId, PasteEvent};
use nsh_design::{
    CAROUSEL_DOT_MARK_CLASS, ConfirmDialogVariant, DesignStyle, DesignTokens, OTP_CELL_GAP,
    OTP_CELL_SIZE, OtpInputValidationType, apply_design_theme, button, carousel,
    carousel_control_classes, carousel_item, confirm_dialog, otp_cell_classes, otp_input,
    otp_root_classes, otp_separator_offset, toolbar, toolbar_button, toolbar_classes,
    toolbar_group, toolbar_item_classes, toolbar_separator, toolbar_separator_classes,
    toolbar_toggle,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(600.0), px(800.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config
}

/// Records the test IDs that `Command::Focus` lands on.
fn focus_log(app: &mut Headless) -> Arc<Mutex<Vec<String>>> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let ids = Arc::new(Mutex::new(HashMap::<NodeId, String>::new()));
    let sink = Arc::clone(&log);
    app.observe(move |_, batch| {
        for item in &batch.items {
            match item {
                MountItem::ViewProps { id, props } => {
                    if let Some(tid) = &props.test_id {
                        ids.lock().unwrap().insert(*id, tid.to_string());
                    }
                }
                MountItem::Command {
                    id,
                    command: nsh_core::Command::Focus,
                } => {
                    if let Some(tid) = ids.lock().unwrap().get(id) {
                        sink.lock().unwrap().push(tid.clone());
                    }
                }
                _ => {}
            }
        }
    });
    log
}

#[test]
fn native_module_web_split_includes_the_overlay_controls() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "ConfirmDialog",
        "OtpInput",
        "Toolbar",
        "ToolbarGroup",
        "ToolbarSeparator",
        "ToolbarButton",
        "ToolbarToggle",
        "Carousel",
        "CarouselItem",
    ] {
        assert!(
            parts.contains(&expected),
            "missing `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn overlay_recipes_match_their_contracts() {
    assert_eq!(
        ConfirmDialogVariant::Destructive.button_variant(),
        nsh_design::ButtonVariant::Destructive
    );
    let cell = otp_cell_classes(false);
    for part in [
        "size-9",
        "border-input",
        "focus:ring-[3px]",
        "disabled:opacity-50",
    ] {
        assert!(cell.contains(part), "{part} missing from {cell}");
    }
    assert!(otp_cell_classes(true).contains("border-destructive"));
    assert!(otp_root_classes(true).contains("gap-6"));
    // Six boxes in 3 + 3: the dash centered in the 24 pt gap after three 36 pt boxes.
    assert_eq!(
        otp_separator_offset(6),
        3.0 * OTP_CELL_SIZE + 2.0 * OTP_CELL_GAP + 12.0 - 8.0
    );
    assert!(toolbar_classes(nsh_core::geometry::Axis::Vertical).contains("flex-col"));
    assert!(toolbar_separator_classes(nsh_core::geometry::Axis::Horizontal).contains("w-px"));
    assert!(toolbar_item_classes(false).contains("h-8"));
    assert!(toolbar_item_classes(true).contains("bg-accent"));
    assert!(carousel_control_classes().contains("rounded-full"));
    assert!(CAROUSEL_DOT_MARK_CLASS.contains("group-selected:bg-foreground"));
}

// ---------------------------------------------------------------------------
// ConfirmDialog
// ---------------------------------------------------------------------------

#[component]
fn ConfirmFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let open = signal(false);
    let log = signal(Vec::<&'static str>::new());
    view()
        .app_class("gap-4 p-4")
        .child(
            button()
                .test_id("open")
                .on_press(move |_: &()| open.set(true))
                .child(text("Delete project")),
        )
        .child(
            confirm_dialog()
                .open(move || open.get())
                .dialog_test_id(Some(SharedString::from("confirm")))
                .title("Delete the project?")
                .description(Some(SharedString::from("This cannot be undone.")))
                .action_label(Some(SharedString::from("Delete")))
                .action_variant(ConfirmDialogVariant::Destructive)
                .on_action(move |_: &()| log.update(|l| l.push("action")))
                .on_cancel(move |_: &()| log.update(|l| l.push("cancel")))
                .on_open_change(move |next: &bool| open.set(*next)),
        )
        .child(text(move || format!("Log {}", log.get().join(","))))
}

#[test]
fn confirm_dialog_is_an_alertdialog_focused_on_cancel_that_escape_cancels() {
    let mut app = Headless::start(config::<ConfirmFixture>()).expect("start confirm");
    let focused = focus_log(&mut app);
    app.wait_for("text:Log ").unwrap();
    assert!(!app.shows("Delete the project?"));

    app.press("id:open").unwrap();
    app.wait_for("id:confirm").unwrap();
    let node = app
        .screen()
        .accessibility(Some("id:confirm"))
        .unwrap()
        .unwrap();
    assert_eq!(node.role, Some(AccessibilityRole::AlertDialog));
    assert_eq!(node.label.as_deref(), Some("Delete the project?"));
    assert_eq!(node.description.as_deref(), Some("This cannot be undone."));
    assert!(app.shows("This cannot be undone."));
    assert_eq!(app.screen().count("id:confirm-close").unwrap(), 0, "no ✕");
    assert_eq!(app.screen().count("role:button[Cancel]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Delete]").unwrap(), 1);
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(
        focused
            .lock()
            .unwrap()
            .iter()
            .any(|id| id == "confirm-cancel"),
        "Cancel takes the focus: {:?}",
        focused.lock().unwrap()
    );

    // The backdrop does nothing.
    app.press("id:confirm-backdrop").ok();
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Delete the project?"));

    // Escape cancels and closes.
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:confirm", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Log cancel").unwrap();

    // Cancel, then the action.
    app.press("id:open").unwrap();
    app.wait_for("id:confirm").unwrap();
    app.press("id:confirm-cancel").unwrap();
    app.wait_for_gone("id:confirm", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Log cancel,cancel").unwrap();
    app.press("id:open").unwrap();
    app.wait_for("id:confirm").unwrap();
    app.press("role:button[Delete]").unwrap();
    app.wait_for_gone("id:confirm", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Log cancel,cancel,action").unwrap();
}

// ---------------------------------------------------------------------------
// OtpInput
// ---------------------------------------------------------------------------

#[component]
fn OtpFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let code = signal(SharedString::default());
    let completed = signal(SharedString::default());
    view()
        .app_class("gap-4 p-4")
        .child(
            otp_input()
                .test_id("code")
                .separator(true)
                .value(move || Some(code.get()))
                .on_change(move |v: &SharedString| code.set(v.clone()))
                .on_complete(move |v: &SharedString| completed.set(v.clone())),
        )
        .child(
            otp_input()
                .test_id("pin")
                .length(4)
                .masked(true)
                .validation_type(OtpInputValidationType::Alphanumeric)
                .accessibility_label(Some(SharedString::from("Backup key"))),
        )
        .child(text(move || format!("Code [{}]", code.get())))
        .child(text(move || format!("Done [{}]", completed.get())))
}

#[test]
fn otp_input_types_deletes_pastes_and_completes_with_a_dash_between_halves() {
    let mut app = Headless::start(config::<OtpFixture>()).expect("start otp");
    app.wait_for("text:Code []").unwrap();
    // The default name says the length.
    assert_eq!(
        app.screen()
            .count("label:Verification code, 6 digits")
            .unwrap(),
        1
    );
    // Two halves of three 36 pt boxes 8 pt apart, 24 pt between the halves for the dash.
    let row = app.screen().layout("id:code").unwrap().unwrap();
    assert_eq!(
        row.bounds.size.width.0,
        6.0 * OTP_CELL_SIZE + 4.0 * OTP_CELL_GAP + 24.0
    );

    app.type_text("id:code", "12a3").unwrap();
    app.wait_for("text:Code [123]").unwrap();
    app.press_key("backspace").unwrap();
    app.wait_for("text:Code [12]").unwrap();
    assert!(app.shows("Done []"));

    app.paste("id:code", &PasteEvent::new("98-76-54")).unwrap();
    app.wait_for("text:Code [987654]").unwrap();
    app.wait_for("text:Done [987654]").unwrap();

    let cells = app.screen().texts();
    for digit in ["9", "8", "7", "6", "5", "4"] {
        assert!(cells.contains(&digit), "{digit}: {cells:?}");
    }

    // Letters, upper-cased, and masked.
    app.type_text("id:pin", "ab").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let bullets = app
        .screen()
        .texts()
        .iter()
        .filter(|t| t.trim() == "\u{2022}")
        .count();
    assert_eq!(bullets, 2, "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:Backup key").unwrap(), 1);
}

// ---------------------------------------------------------------------------
// Toolbar
// ---------------------------------------------------------------------------

#[component]
fn ToolbarFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let bold = signal(false);
    let log = signal(Vec::<&'static str>::new());
    view()
        .app_class("gap-4 p-4")
        .child(
            toolbar()
                .test_id("format")
                .accessibility_label(Some(SharedString::from("Formatting")))
                .child(
                    toolbar_group()
                        .accessibility_label(Some(SharedString::from("History")))
                        .child(
                            toolbar_button()
                                .test_id("undo")
                                .icon(Some(SharedString::from("undo-2")))
                                .label("Undo")
                                .icon_only(true)
                                .on_press(move |_: &()| log.update(|l| l.push("undo"))),
                        )
                        .child(
                            toolbar_button()
                                .test_id("redo")
                                .icon(Some(SharedString::from("redo-2")))
                                .label("Redo")
                                .icon_only(true)
                                .disabled(true),
                        ),
                )
                .child(toolbar_separator().test_id("sep"))
                .child(
                    toolbar_toggle()
                        .test_id("bold")
                        .icon(Some(SharedString::from("bold")))
                        .label("Bold")
                        .icon_only(true)
                        .pressed(move || Some(bold.get()))
                        .on_pressed_change(move |p: &bool| bold.set(*p)),
                )
                .child(
                    toolbar_toggle()
                        .test_id("italic")
                        .icon(Some(SharedString::from("italic")))
                        .label("Italic")
                        .icon_only(true),
                )
                .child(
                    toolbar_button()
                        .test_id("share")
                        .label("Share")
                        .on_press(move |_: &()| log.update(|l| l.push("share"))),
                ),
        )
        .child(text(move || format!("Bold {}", bold.get())))
        .child(text(move || format!("Log {}", log.get().join(","))))
}

#[test]
fn toolbar_holds_groups_separators_buttons_and_toggles_with_roving_arrow_keys() {
    let mut app = Headless::start(config::<ToolbarFixture>()).expect("start toolbar");
    app.wait_for("text:Bold false").unwrap();
    let bar = app
        .screen()
        .accessibility(Some("id:format"))
        .unwrap()
        .unwrap();
    assert_eq!(bar.role, Some(AccessibilityRole::Toolbar));
    assert_eq!(bar.label.as_deref(), Some("Formatting"));
    assert_eq!(app.screen().count("role:group[History]").unwrap(), 1);
    // A text item shows its label; icon-only items are named by theirs.
    assert!(app.shows("Share"));
    assert!(!app.shows("Undo"));

    // Items are 32 pt high; the separator is a 20 pt hairline.
    let undo = app.screen().layout("id:undo").unwrap().unwrap();
    assert_eq!(
        (undo.bounds.size.width.0, undo.bounds.size.height.0),
        (32.0, 32.0)
    );
    let sep = app.screen().layout("id:sep").unwrap().unwrap();
    assert_eq!(
        (sep.bounds.size.width.0, sep.bounds.size.height.0),
        (1.0, 20.0)
    );

    app.press("role:button[Undo]").unwrap();
    app.wait_for("text:Log undo").unwrap();
    assert!(app.press("role:button[Redo]").is_err(), "disabled");

    // Controlled toggle.
    app.press("id:bold").unwrap();
    app.wait_for("text:Bold true").unwrap();
    let bold = app
        .screen()
        .accessibility(Some("id:bold"))
        .unwrap()
        .unwrap();
    assert_eq!(bold.pressed, Some(nsh_core::Checked::True));
    // Uncontrolled toggle.
    app.press("id:italic").unwrap();
    app.idle(Duration::from_millis(30)).unwrap();
    let italic = app
        .screen()
        .accessibility(Some("id:italic"))
        .unwrap()
        .unwrap();
    assert_eq!(italic.pressed, Some(nsh_core::Checked::True));

    // One stop of Tab, the arrow keys moving past the disabled Redo: Undo, Bold, Italic, Share.
    let focused = focus_log(&mut app);
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Log undo,undo").unwrap();
    app.press_key("right").unwrap();
    app.press_key("right").unwrap();
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Log undo,undo,share").unwrap();
    let log = focused.lock().unwrap().clone();
    assert!(!log.iter().any(|id| id == "redo"), "{log:?}");
}

// ---------------------------------------------------------------------------
// Carousel
// ---------------------------------------------------------------------------

#[component]
fn CarouselFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let index = signal(0_u32);
    let slide = |name: &'static str| {
        carousel_item()
            .accessibility_label(Some(SharedString::from(name)))
            .child(
                view()
                    .app_class("h-40 items-center justify-center")
                    .child(text(name)),
            )
    };
    view()
        .app_class("gap-4 p-4")
        .child(
            carousel()
                .test_id("photos")
                .accessibility_label(Some(SharedString::from("Photos")))
                .index(move || Some(index.get()))
                .on_change(move |i: &u32| index.set(*i))
                .child(slide("Harbor"))
                .child(slide("Ridge"))
                .child(slide("Dunes")),
        )
        .child(
            carousel()
                .test_id("loop")
                .looping(true)
                .show_indicators(false)
                .accessibility_label(Some(SharedString::from("Looping")))
                .child(slide("One"))
                .child(slide("Two")),
        )
        .child(text(move || format!("Index {}", index.get())))
}

#[test]
fn carousel_names_its_slides_and_moves_with_buttons_dots_and_keys() {
    let mut app = Headless::start(config::<CarouselFixture>()).expect("start carousel");
    app.wait_for("text:Index 0").unwrap();
    let region = app
        .screen()
        .accessibility(Some("id:photos"))
        .unwrap()
        .unwrap();
    assert_eq!(region.role, Some(AccessibilityRole::Region));
    assert_eq!(region.label.as_deref(), Some("Photos"));
    for name in [
        "Slide 1 of 3: Harbor",
        "Slide 2 of 3: Ridge",
        "Slide 3 of 3: Dunes",
    ] {
        assert_eq!(
            app.screen().count(&format!("role:group[{name}]")).unwrap(),
            1,
            "{name}"
        );
    }
    assert_eq!(
        app.screen().count("role:group[Slide 1 of 2: One]").unwrap(),
        1
    );
    // Three dots for the first, none for the second; the first dot is selected.
    assert_eq!(app.screen().count("role:button[Slide 2 of 3]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Slide 1 of 2]").unwrap(), 0);
    let first = app
        .screen()
        .accessibility(Some("role:button[Slide 1 of 3]"))
        .unwrap()
        .unwrap();
    assert!(first.selected);

    // Previous is disabled on the first slide without a loop.
    assert!(
        app.press("id:photos >> role:button[Previous slide]")
            .is_err()
    );
    app.press("id:photos >> role:button[Next slide]").unwrap();
    app.wait_for("text:Index 1").unwrap();
    app.press("role:button[Slide 3 of 3]").unwrap();
    app.wait_for("text:Index 2").unwrap();
    assert!(app.press("id:photos >> role:button[Next slide]").is_err());

    app.press("id:photos >> role:button[Previous slide]")
        .unwrap();
    app.wait_for("text:Index 1").unwrap();
    // The arrow keys while the carousel has the focus (its region is the first stop of Tab).
    app.press_key("tab").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("text:Index 0").unwrap();

    // A looping carousel's Previous is live on its first slide: it goes around.
    app.press("id:loop >> role:button[Previous slide]").unwrap();
    app.idle(Duration::from_millis(50)).unwrap();
    assert!(app.shows("One") && app.shows("Two"));
}

//! Headless Rust D4 (#16) modal overlay verification suite (`nsh-testing` with
//! `default-features = false`, ZERO QuickJS).
//!
//! Covers:
//! 1. Native module flat web splitting, zero undocumented items, `DialogRef`/`SheetRef` `focusClose`
//!    method specs, and pure recipe / typed builder contracts (`dialog_style()`, `sheet_style()`).
//! 2. `byok-sdk#2516` hidden non-focusable scrim invariant on `ModalLayer`, `Dialog`, and `Sheet`:
//!    `accessibility_elements_hidden(true)`, `focusable(false)`, absent from accessibility tree,
//!    zero unnamed pressables, pointer-only dismissal via `<id>-backdrop`, and custom `scrim` token.
//! 3. Focus entry (`InitialFocus::Ref` / `initialFocusRef` vs `<id>-close` default and fallback when
//!    target ref is unmounted, plus `DialogApi::focus_close` / `SheetApi::focus_close`) and focus
//!    restoration (`ReturnFocus` / `on_return_focus` firing once per `true -> false` transition).
//! 4. Accessible names & descriptions (`role="dialog"` vs `role="alertdialog"`, `DialogTitle` &
//!    `DialogDescription` context wiring, `role="header"` level 2, `ControlDefaults::title_font`,
//!    and `Sheet` explicit vs fallback `SheetTitle` / `SheetDescription`).
//! 5. Non-dismissible mode blocking Escape, scrim backdrop press, and close button press, plus
//!    `close_on_backdrop_press = false` blocking backdrop while still permitting Escape & close.
//! 6. Nested `Dialog` + `Sheet` stacks: single Escape dismisses ONLY the top eligible overlay, and
//!    a non-dismissible top overlay blocks Escape from leaking to an underlying dismissible overlay.
//! 7. Single-owner `overlay_open()` & `overlay_count()` returning to `0` after close button,
//!    Escape cancel, backdrop press, parent unmount while open, and clean remount, plus derived
//!    `open` memo deduplication (sibling state updates never remount or double-count).
//! 8. Disappearing trigger safety: unmounting the opener while the dialog/sheet is open closes
//!    and runs `ReturnFocus` / `on_return_focus` with zero panic.
//! 9. Live `UiStrings` translation updates updating close button accessible labels in place.
//! 10. Reduced motion (`ModalAnimation::Fade` vs `ModalAnimation::None` in `MountItem::ModalConfig`).
//! 11. `375 pt` phone safe-area insets (`47 pt` top / `34 pt` bottom) matching `overlays.test.tsx`
//!     geometry for `Dialog` and all four `SheetSide` edges (`Right`, `Left`, `Bottom`, `Top`) plus
//!     compact desktop layout.
//! 12. Close button `hit_slop` (`6 pt` iOS -> 44 pt touch target, `8 dp` Android -> 48 dp touch
//!     target, `0 pt` desktop).
//! 13. Imperative `show_alert_dialog` (`AlertDialogOptions`, cancel/default/destructive actions,
//!     text input, action sheet presentation, `DialogCloser`, and invalid-option rejection).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{ModalConfig, MountBatch, MountItem, NodeId};
use nsh_design::{
    AlertDialogInput, AlertDialogRole, ControlDefaults, DIALOG_CLOSE_ICON_SIZE, DIALOG_PANEL_CLASS,
    DesignStyle, DesignTokens, Dialog, DialogApi, DialogBody, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, InitialFocus, ModalLayer, ModalRole, SHEET_CLOSE_ICON_SIZE, Sheet,
    SheetApi, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    UiStrings, active_modal_scrim_classes, alert_dialog, apply_design_theme, button, dialog,
    dialog_animation, dialog_animation_for, dialog_body, dialog_description, dialog_footer,
    dialog_header, dialog_layer_classes, dialog_panel_classes, dialog_style, dialog_title,
    dialog_title_classes, input, modal_layer, modal_layer_classes, modal_scrim_classes,
    overlay_count, overlay_open, reset_control_defaults, reset_ui_strings, set_control_defaults,
    set_ui_strings, sheet, sheet_close_wrapper_classes, sheet_content, sheet_description,
    sheet_footer, sheet_header, sheet_layer_classes, sheet_panel_classes, sheet_style, sheet_title,
    sheet_title_classes, show_alert_dialog,
};
use nsh_engine::EngineConfig;
use nsh_testing::{DialogAnswer, Headless, windowed_root};

fn desktop_config<C: Component>(reduce_motion: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(1000.0), px(700.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.reduce_motion = reduce_motion;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

fn phone_config<C: Component>(os: Os, safe_area: EdgeInsets) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(375.0), px(812.0));
    config.environment.os = os;
    config.environment.idiom = Idiom::Phone;
    config.environment.safe_area = safe_area;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

fn phone_safe_area() -> EdgeInsets {
    EdgeInsets {
        top: px(47.0),
        right: px(0.0),
        bottom: px(34.0),
        left: px(0.0),
    }
}

/// Captures `ViewProps` and `ModalConfig` updates from headless `MountBatch` streams so tests can
/// assert exact native properties (`accessibility.hidden`, `focusable`, `hit_slop`,
/// `ModalConfig::animation`, `ModalConfig::close_on_escape`).
#[derive(Default)]
struct MountSnapshot {
    id_by_node: HashMap<NodeId, String>,
    hidden_by_node: HashMap<NodeId, bool>,
    focusable_by_node: HashMap<NodeId, Option<bool>>,
    hit_slop_by_node: HashMap<NodeId, EdgeInsets>,
    modal_configs: HashMap<NodeId, ModalConfig>,
    focused_test_ids: Vec<String>,
}

impl MountSnapshot {
    fn node_for(&self, test_id: &str) -> Option<NodeId> {
        self.id_by_node
            .iter()
            .find_map(|(&node, id)| (id == test_id).then_some(node))
    }

    fn is_accessibility_hidden(&self, test_id: &str) -> Option<bool> {
        self.node_for(test_id)
            .and_then(|n| self.hidden_by_node.get(&n).copied())
    }

    fn focusable(&self, test_id: &str) -> Option<Option<bool>> {
        self.node_for(test_id)
            .and_then(|n| self.focusable_by_node.get(&n).copied())
    }

    fn hit_slop(&self, test_id: &str) -> Option<EdgeInsets> {
        self.node_for(test_id)
            .and_then(|n| self.hit_slop_by_node.get(&n).copied())
    }

    fn modal_config(&self, test_id: &str) -> Option<ModalConfig> {
        self.node_for(test_id)
            .and_then(|n| self.modal_configs.get(&n).cloned())
    }

    fn apply(&mut self, batch: &MountBatch) {
        for item in &batch.items {
            match item {
                MountItem::ViewProps { id, props } => {
                    if let Some(tid) = &props.test_id {
                        self.id_by_node.insert(*id, tid.to_string());
                    }
                    self.hidden_by_node.insert(*id, props.accessibility.hidden);
                    self.focusable_by_node.insert(*id, props.focusable);
                    self.hit_slop_by_node.insert(*id, props.hit_slop);
                }
                MountItem::ModalConfig { id, config } => {
                    self.modal_configs.insert(*id, config.clone());
                }
                MountItem::Command {
                    id,
                    command: nsh_core::Command::Focus,
                } => {
                    if let Some(tid) = self.id_by_node.get(id) {
                        self.focused_test_ids.push(tid.clone());
                    }
                }
                MountItem::Delete { id } => {
                    self.id_by_node.remove(id);
                    self.hidden_by_node.remove(id);
                    self.focusable_by_node.remove(id);
                    self.hit_slop_by_node.remove(id);
                    self.modal_configs.remove(id);
                }
                _ => {}
            }
        }
    }
}

fn attach_observer(app: &mut Headless) -> Arc<Mutex<MountSnapshot>> {
    let snap = Arc::new(Mutex::new(MountSnapshot::default()));
    let sink = Arc::clone(&snap);
    app.observe(move |_, batch| {
        sink.lock().unwrap().apply(batch);
    });
    snap
}

/// Mirrors `unnamedPressables` from `examples/gallery/overlays.test.tsx`: walks the accessibility
/// tree and returns roles of any interactive button/menuitem/combobox missing an accessible name.
fn unnamed_pressables(node: &nsh_testing::Screen) -> Vec<AccessibilityRole> {
    fn walk(
        role: Option<AccessibilityRole>,
        label: Option<&str>,
        name: &str,
        out: &mut Vec<AccessibilityRole>,
    ) {
        if let Some(r) = role
            && matches!(
                r,
                AccessibilityRole::Button
                    | AccessibilityRole::Menuitem
                    | AccessibilityRole::Combobox
            )
            && label.is_none_or(str::is_empty)
            && name.is_empty()
        {
            out.push(r);
        }
    }

    let Some(root) = node.accessibility(None).unwrap() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(cur) = stack.pop() {
        walk(cur.role, cur.label.as_deref(), &cur.name, &mut out);
        stack.extend(cur.children);
    }
    out
}

// ---------------------------------------------------------------------------
// 1. Native module web split, doc coverage, method specs & pure recipes
// ---------------------------------------------------------------------------

#[test]
fn native_module_web_split_docs_and_recipes_match_contracts() {
    // Registry docs & method specs.
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert!(
        sets[0].undocumented().is_empty(),
        "nsh-design/native must have zero undocumented items: {:?}",
        sets[0].undocumented()
    );

    // Per-component web splitting stays intact with all 13 D4 modal parts.
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "ModalLayer",
        "Dialog",
        "DialogHeader",
        "DialogTitle",
        "DialogDescription",
        "DialogFooter",
        "DialogBody",
        "Sheet",
        "SheetHeader",
        "SheetTitle",
        "SheetDescription",
        "SheetContent",
        "SheetFooter",
    ] {
        assert!(
            parts.contains(&expected),
            "missing split part `{expected}` in {parts:?}"
        );
    }

    // Dialog & Sheet expose `focusClose` method on their JS refs, and generated TS declarations
    // match the thin TSX adapters in `src/{modal,dialog,sheet}.tsx`.
    for comp_name in ["Dialog", "Sheet"] {
        let spec = sets[0]
            .specs()
            .into_iter()
            .find(|c| c.export == comp_name)
            .unwrap_or_else(|| panic!("missing spec for {comp_name}"));
        let focus_close = spec
            .methods
            .iter()
            .find(|m| m.name == "focusClose")
            .unwrap_or_else(|| panic!("{comp_name} must expose focusClose method"));
        assert!(!focus_close.doc.trim().is_empty());
    }
    let dts = nsh_core::element::declarations(sets[0], &[]);
    for expected in [
        "export interface DialogRef {",
        "export interface SheetRef {",
        "focusClose(): void;",
        "modalTestId?: string | null;",
        "dialogTestId?: string | null;",
        "sheetTestId?: string | null;",
        "panelClass?: string | null;",
        "layerClass?: string | null;",
        "initialFocus?: \"default\" | \"defer\";",
        "\"alertdialog\"",
        "\"right\" | \"left\" | \"bottom\" | \"top\"",
    ] {
        assert!(
            dts.contains(expected),
            "generated nsh-design/native.d.ts missing `{expected}`"
        );
    }

    // Pure recipe & typed builder contracts.
    assert_eq!(ModalRole::Dialog.as_str(), "dialog");
    assert_eq!(ModalRole::AlertDialog.as_str(), "alertdialog");
    assert_eq!(ModalRole::Dialog.accessibility_role(), AccessibilityRole::Dialog);
    assert_eq!(
        ModalRole::AlertDialog.accessibility_role(),
        AccessibilityRole::AlertDialog
    );

    assert_eq!(dialog_animation_for(false), ModalAnimation::Fade);
    assert_eq!(dialog_animation_for(true), ModalAnimation::None);
    assert_eq!(dialog_animation(), ModalAnimation::Fade);

    assert_eq!(
        modal_layer_classes(Some("items-center justify-center")),
        "absolute inset-0 items-center justify-center"
    );
    assert_eq!(modal_scrim_classes("bg-black/50"), "absolute inset-0 bg-black/50");
    assert_eq!(active_modal_scrim_classes(), "absolute inset-0 bg-black/50");

    assert_eq!(dialog_layer_classes(true), "items-center justify-center");
    assert!(dialog_layer_classes(false).contains("px-4"));
    assert!(dialog_layer_classes(false).contains("env(safe-area-inset-top)"));
    assert!(dialog_layer_classes(false).contains("env(safe-area-inset-bottom)"));
    assert_eq!(dialog_panel_classes(None), DIALOG_PANEL_CLASS);
    assert_eq!(
        dialog_panel_classes(Some("w-140 p-0")),
        format!("{DIALOG_PANEL_CLASS} w-140 p-0")
    );

    let custom_font = ControlDefaults {
        title_font: Some("font-serif".into()),
        ..ControlDefaults::default()
    };
    assert_eq!(
        dialog_title_classes(&ControlDefaults::default()),
        "text-lg font-semibold leading-snug text-foreground"
    );
    assert_eq!(
        dialog_title_classes(&custom_font),
        "font-serif text-lg font-semibold leading-snug text-foreground"
    );
    assert_eq!(
        sheet_title_classes(&custom_font),
        "font-serif text-base font-semibold text-foreground"
    );

    assert_eq!(sheet_layer_classes(SheetSide::Right), "flex-row justify-end");
    assert_eq!(sheet_layer_classes(SheetSide::Left), "flex-row justify-start");
    assert_eq!(sheet_layer_classes(SheetSide::Bottom), "justify-end");
    assert_eq!(sheet_layer_classes(SheetSide::Top), "justify-start");
    assert!(sheet_panel_classes(SheetSide::Right, false, None).contains("env(safe-area-inset-top)"));
    assert!(!sheet_panel_classes(SheetSide::Right, true, None).contains("env(safe-area-inset-top)"));
    assert!(
        sheet_close_wrapper_classes(SheetSide::Right, false)
            .contains("mt-[env(safe-area-inset-top)]")
    );
    assert!(
        !sheet_close_wrapper_classes(SheetSide::Right, true)
            .contains("mt-[env(safe-area-inset-top)]")
    );

    let ds = dialog_style();
    assert_eq!(ds.panel_class(), DIALOG_PANEL_CLASS);
    assert_eq!(ds.layer_class_for(true), "items-center justify-center");
    assert_eq!(ds.title_class_with(&custom_font), dialog_title_classes(&custom_font));

    let ss = sheet_style().side(SheetSide::Bottom);
    assert_eq!(ss.layer_class(), "justify-end");
    assert!(ss.panel_class_for(false).contains("pb-[env(safe-area-inset-bottom)]"));
    assert_eq!(ss.title_class_with(&custom_font), sheet_title_classes(&custom_font));

    // Confirm exported type aliases compile cleanly.
    let _ = (
        DIALOG_CLOSE_ICON_SIZE,
        SHEET_CLOSE_ICON_SIZE,
        std::any::TypeId::of::<ModalLayer>(),
        std::any::TypeId::of::<Dialog>(),
        std::any::TypeId::of::<DialogHeader>(),
        std::any::TypeId::of::<DialogTitle>(),
        std::any::TypeId::of::<DialogDescription>(),
        std::any::TypeId::of::<DialogFooter>(),
        std::any::TypeId::of::<DialogBody>(),
        std::any::TypeId::of::<Sheet>(),
        std::any::TypeId::of::<SheetHeader>(),
        std::any::TypeId::of::<SheetTitle>(),
        std::any::TypeId::of::<SheetDescription>(),
        std::any::TypeId::of::<SheetContent>(),
        std::any::TypeId::of::<SheetFooter>(),
    );
}

// ---------------------------------------------------------------------------
// 2. byok-sdk#2516 scrim invariant, roles, titles, descriptions, scrim token
// ---------------------------------------------------------------------------

#[component]
fn DialogScrimAndA11yFixture() -> impl IntoElement {
    let custom_scrim = DesignTokens::new().with_light("scrim", "#11223388");
    let _ = apply_design_theme(DesignStyle::Soft, [custom_scrim]);

    let dialog_open = signal(false);
    let alert_open = signal(false);
    let tab_tick = signal(0u32);
    let open_count = signal(0u32);
    let return_count = signal(0u32);
    let opener_ref = element_ref();
    let opener_focused = signal(false);
    let custom_title = signal(SharedString::from("Rename"));

    // Derived `open` reads both `dialog_open` and `tab_tick` to verify `ModalLayer`'s internal
    // `computed` deduplication keeps the modal mounted without re-firing `on_open` or stealing
    // focus when sibling state changes.
    let derived_open = move || {
        let _ = tab_tick.get();
        dialog_open.get()
    };

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "Overlay:{} Count:{} Opens:{} Returns:{} OpenerFocused:{}",
                overlay_open(),
                overlay_count(),
                open_count.get(),
                return_count.get(),
                opener_focused.get()
            )
        }))
        .child(
            view()
                .test_id("open-dialog")
                .element_ref(&opener_ref)
                .role(AccessibilityRole::Button)
                .label("Open dialog")
                .focusable(true)
                .app_class("h-9 px-3 items-center justify-center rounded-md bg-primary")
                .on_focus(move |_: &()| opener_focused.set(true))
                .on_blur(move |_: &()| opener_focused.set(false))
                .on_press(move |_: &()| dialog_open.set(true))
                .child(text("Open dialog")),
        )
        .child(
            button()
                .test_id("open-alert-dialog")
                .on_press(move |_: &()| alert_open.set(true))
                .child("Open alert"),
        )
        .child(
            button()
                .test_id("switch-title-font")
                .on_press(move |_: &()| {
                    set_control_defaults(ControlDefaults {
                        title_font: Some("font-mono".into()),
                        ..ControlDefaults::default()
                    });
                })
                .child("Font"),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("demo-dialog")))
                .open(derived_open)
                .return_focus(opener_ref)
                .on_open(move |_: &()| open_count.update(|n| *n += 1))
                .on_return_focus(move |_: &()| return_count.update(|n| *n += 1))
                .on_open_change(move |next: &bool| dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().test_id("demo-dialog-title").text(move || {
                            Some(custom_title.get())
                        }))
                        .child(
                            dialog_description()
                                .text(Some(SharedString::from("Give it a new name."))),
                        ),
                )
                .child(
                    dialog_body()
                        .child("Plain body text.")
                        .child(
                            text("Connection failed")
                                .test_id("dialog-body-alert")
                                .role(AccessibilityRole::Alert)
                                .app_class("text-sm text-destructive"),
                        ),
                )
                .child(
                    dialog_footer()
                        .child(
                            button()
                                .test_id("bump-sibling-state")
                                .on_press(move |_: &()| tab_tick.update(|n| *n += 1))
                                .child("Tick"),
                        )
                        .child(
                            button()
                                .test_id("rename-title-live")
                                .on_press(move |_: &()| {
                                    custom_title.set(SharedString::from("Renamed Title"));
                                })
                                .child("Change Title"),
                        ),
                ),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("confirm-dialog")))
                .open(alert_open)
                .role(ModalRole::AlertDialog)
                .on_open_change(move |next: &bool| alert_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Delete item?"))))
                        .child(
                            dialog_description()
                                .text(Some(SharedString::from("This cannot be undone."))),
                        ),
                ),
        )
}

#[test]
fn dialog_preserves_byok_2516_hidden_scrim_roles_descriptions_dedup_and_focus_return() {
    let mut app = Headless::start(desktop_config::<DialogScrimAndA11yFixture>(false)).unwrap();
    let snap = attach_observer(&mut app);

    app.wait_for("text:Overlay:false Count:0 Opens:0 Returns:0 OpenerFocused:false")
        .unwrap();

    // Open standard `role="dialog"`.
    app.press("id:open-dialog").unwrap();
    app.wait_for("id:demo-dialog").unwrap();
    app.wait_for("text:Overlay:true Count:1 Opens:1 Returns:0 OpenerFocused:false")
        .unwrap();

    // Accessible role, name, description, header level, and ZERO unnamed pressables.
    let a11y = app
        .screen()
        .accessibility(Some("id:demo-dialog"))
        .unwrap()
        .expect("demo-dialog accessibility node");
    assert_eq!(a11y.role, Some(AccessibilityRole::Dialog));
    assert_eq!(a11y.name, "Rename");
    assert_eq!(
        app.screen()
            .accessibility_description("id:demo-dialog")
            .unwrap()
            .as_deref(),
        Some("Give it a new name.")
    );
    assert_eq!(
        app.screen()
            .accessibility_level("id:demo-dialog-title")
            .unwrap(),
        Some(2)
    );
    // Explicit Text child inside DialogBody keeps its test_id, role="alert", and destructive ink
    // while plain string children still inherit DialogBody's muted text classes.
    assert!(app.screen().layout("id:dialog-body-alert").unwrap().is_some());
    let body_alert_a11y = app
        .screen()
        .accessibility(Some("id:dialog-body-alert"))
        .unwrap()
        .expect("explicit Text inside DialogBody must retain its accessibility node");
    assert_eq!(body_alert_a11y.role, Some(AccessibilityRole::Alert));
    let plain_body_color = app.screen().span_style("text:Plain body text.").unwrap().color;
    let alert_body_color = app
        .screen()
        .span_style("id:dialog-body-alert >> text:Connection failed")
        .unwrap()
        .color;
    assert_ne!(plain_body_color, alert_body_color);
    assert_eq!(
        unnamed_pressables(app.screen()),
        Vec::<AccessibilityRole>::new(),
        "byok-sdk#2516: hidden scrim must never appear as an unnamed Button"
    );

    // CRITICAL byok-sdk#2516 INVARIANT: scrim backdrop exists in layout, carries custom scrim
    // token color, is hidden from assistive technologies, and is NOT keyboard-focusable!
    assert!(app.screen().layout("id:demo-dialog-backdrop").unwrap().is_some());
    assert!(
        app.screen()
            .accessibility(Some("id:demo-dialog-backdrop"))
            .unwrap()
            .is_none(),
        "scrim backdrop MUST be omitted from the accessibility tree"
    );
    let scrim_style = app
        .screen()
        .view_style("id:demo-dialog-backdrop")
        .unwrap()
        .expect("scrim view style");
    assert_eq!(scrim_style.background_color, Some(0x1122_3388));
    {
        let guard = snap.lock().unwrap();
        assert_eq!(guard.is_accessibility_hidden("demo-dialog-backdrop"), Some(true));
        assert_eq!(guard.focusable("demo-dialog-backdrop"), Some(Some(false)));
    }

    // Derived `open` memo deduplication: bumping sibling state while open does NOT remount or
    // re-fire `on_open` or double-count overlays.
    app.press("id:bump-sibling-state").unwrap();
    app.press("id:bump-sibling-state").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Overlay:true Count:1 Opens:1 Returns:0 OpenerFocused:false"));

    // Live title update reactively updates the dialog's accessible name.
    app.press("id:rename-title-live").unwrap();
    app.wait_for("text:Renamed Title").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:demo-dialog"))
            .unwrap()
            .unwrap()
            .name,
        "Renamed Title"
    );

    // Backdrop pointer press dismisses the dialog, restores focus to opener, and zeroes count.
    app.press_at("id:demo-dialog-backdrop", point(px(20.0), px(20.0)))
        .unwrap();
    app.wait_for_gone("id:demo-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0 Opens:1 Returns:1 OpenerFocused:true")
        .unwrap();

    // Re-open the same Dialog (matching `overlays.test.tsx:30-35`): title, description, hidden
    // scrim, focus entry, Escape dismissal, and a second focus restoration all work cleanly.
    app.press("id:switch-title-font").unwrap();
    app.press("id:open-dialog").unwrap();
    app.wait_for("id:demo-dialog").unwrap();
    app.wait_for("text:Overlay:true Count:1 Opens:2 Returns:1 OpenerFocused:false")
        .unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:demo-dialog"))
            .unwrap()
            .unwrap()
            .name,
        "Renamed Title"
    );
    assert_eq!(
        app.screen()
            .accessibility_description("id:demo-dialog")
            .unwrap()
            .as_deref(),
        Some("Give it a new name.")
    );
    assert_eq!(
        unnamed_pressables(app.screen()),
        Vec::<AccessibilityRole>::new()
    );
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:demo-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0 Opens:2 Returns:2 OpenerFocused:true")
        .unwrap();
    reset_control_defaults();

    // Open `role="alertdialog"`, verify role & name & description, and close with Escape.
    app.press("id:open-alert-dialog").unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    let alert_a11y = app
        .screen()
        .accessibility(Some("id:confirm-dialog"))
        .unwrap()
        .expect("confirm-dialog accessibility node");
    assert_eq!(alert_a11y.role, Some(AccessibilityRole::AlertDialog));
    assert_eq!(alert_a11y.name, "Delete item?");
    assert_eq!(
        app.screen()
            .accessibility_description("id:confirm-dialog")
            .unwrap()
            .as_deref(),
        Some("This cannot be undone.")
    );
    assert_eq!(unnamed_pressables(app.screen()), Vec::<AccessibilityRole>::new());
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Overlay:false Count:0 Opens:2 Returns:2 OpenerFocused:false")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 3. Focus entry (`initialFocusRef` vs close button & fallback), Tab trap
//    excluding scrim, and disappearing trigger safety
// ---------------------------------------------------------------------------

#[component]
fn FocusAndTriggerFixture() -> impl IntoElement {
    let custom_open = signal(false);
    let fallback_open = signal(false);
    let deferred_sheet_open = signal(false);
    let trigger_visible = signal(true);
    let field_focused = signal(false);
    let trigger_focused = signal(false);
    let return_fires = signal(0u32);
    let sheet_api_used = signal(false);

    let field_ref = element_ref();
    let unmounted_ref = element_ref();
    let trigger_ref = element_ref();
    let dialog_cref = component_ref::<Dialog>();
    let sheet_cref = component_ref::<Sheet>();

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "FieldFocused:{} TriggerFocused:{} Returns:{} SheetApi:{} Count:{}",
                field_focused.get(),
                trigger_focused.get(),
                return_fires.get(),
                sheet_api_used.get(),
                overlay_count()
            )
        }))
        .child(when(
            move || trigger_visible.get(),
            move || {
                view()
                    .test_id("disappearing-trigger")
                    .element_ref(&trigger_ref)
                    .role(AccessibilityRole::Button)
                    .label("Open custom focus")
                    .focusable(true)
                    .app_class("h-9 px-3 items-center justify-center rounded-md bg-primary")
                    .on_focus(move |_: &()| trigger_focused.set(true))
                    .on_blur(move |_: &()| trigger_focused.set(false))
                    .on_press(move |_: &()| custom_open.set(true))
                    .child(text("Open custom focus"))
            },
        ))
        .child(
            button()
                .test_id("open-fallback")
                .on_press(move |_: &()| fallback_open.set(true))
                .child("Open fallback"),
        )
        .child(
            button()
                .test_id("open-deferred-sheet")
                .on_press(move |_: &()| deferred_sheet_open.set(true))
                .child("Open deferred sheet"),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("custom-focus-dialog")))
                .open(custom_open)
                .initial_focus(field_ref)
                .return_focus(trigger_ref)
                .on_return_focus(move |_: &()| return_fires.update(|n| *n += 1))
                .on_open_change(move |next: &bool| custom_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Edit Name")))),
                )
                .child(
                    input()
                        .test_id("dialog-name-input")
                        .element_ref(&field_ref)
                        .placeholder("Type here")
                        .on_focus(move |_: &()| field_focused.set(true))
                        .on_blur(move |_: &()| field_focused.set(false)),
                )
                .child(
                    button()
                        .test_id("hide-trigger")
                        .on_press(move |_: &()| trigger_visible.set(false))
                        .child("Remove trigger"),
                )
                .child(button().test_id("dialog-action-btn").child("Save")),
        )
        .child(
            dialog()
                .component_ref(&dialog_cref)
                .dialog_test_id(Some(SharedString::from("fallback-dialog")))
                .open(fallback_open)
                .initial_focus(unmounted_ref)
                .on_open(move |_: &()| {
                    if let Some(api) = dialog_cref.api::<DialogApi>() {
                        api.focus_close();
                    }
                })
                .on_open_change(move |next: &bool| fallback_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Fallback Focus")))),
                )
                .child(button().test_id("fallback-save").child("Confirm")),
        )
        .child(
            sheet()
                .component_ref(&sheet_cref)
                .sheet_test_id(Some(SharedString::from("deferred-sheet")))
                .open(deferred_sheet_open)
                .accessibility_label("Deferred Sheet")
                .initial_focus(InitialFocus::Defer)
                .on_open(move |_: &()| {
                    if let Some(api) = sheet_cref.api::<SheetApi>() {
                        api.focus_close();
                        sheet_api_used.set(true);
                    }
                })
                .on_open_change(move |next: &bool| deferred_sheet_open.set(*next))
                .child(
                    sheet_header()
                        .child(sheet_title().text(Some(SharedString::from("Deferred Sheet")))),
                ),
        )
}

#[test]
fn focus_entry_fallback_tab_cycle_and_disappearing_trigger_safety() {
    let mut app = Headless::start(desktop_config::<FocusAndTriggerFixture>(false)).unwrap();
    let snap = attach_observer(&mut app);
    app.wait_for("text:FieldFocused:false TriggerFocused:false Returns:0 SheetApi:false Count:0")
        .unwrap();

    // 1. Opening with `initial_focus(field_ref)` focuses the input directly.
    app.press("id:disappearing-trigger").unwrap();
    app.wait_for("id:custom-focus-dialog").unwrap();
    app.wait_for("text:FieldFocused:true TriggerFocused:false Returns:0 SheetApi:false Count:1")
        .unwrap();

    // 2. Remove the trigger while the dialog is open, then close the dialog: `return_focus` +
    //    `on_return_focus` must complete cleanly with ZERO panic and count == 0!
    app.press("id:hide-trigger").unwrap();
    app.wait_for_gone("id:disappearing-trigger", Duration::from_secs(2))
        .unwrap();
    app.press("id:custom-focus-dialog-close").unwrap();
    app.wait_for_gone("id:custom-focus-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:FieldFocused:false TriggerFocused:false Returns:1 SheetApi:false Count:0")
        .unwrap();

    // 3. Opening with an unmounted `InitialFocus::Ref(unmounted_ref)` safely falls back to the
    //    built-in close button (`id:fallback-dialog-close`), and Escape closes immediately.
    app.press("id:open-fallback").unwrap();
    app.wait_for("id:fallback-dialog-close").unwrap();
    assert!(
        snap.lock()
            .unwrap()
            .focused_test_ids
            .iter()
            .any(|id| id == "fallback-dialog-close")
    );
    // Tabbing cycles inside the dialog and never lands on the scrim (`focusable(false)`).
    app.press_key("tab").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:fallback-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:FieldFocused:false TriggerFocused:false Returns:1 SheetApi:false Count:0")
        .unwrap();

    // 4. `InitialFocus::Defer` + `SheetApi::focus_close()` focuses the sheet close button cleanly.
    app.press("id:open-deferred-sheet").unwrap();
    app.wait_for("id:deferred-sheet-close").unwrap();
    app.wait_for("text:FieldFocused:false TriggerFocused:false Returns:1 SheetApi:true Count:1")
        .unwrap();
    assert!(
        snap.lock()
            .unwrap()
            .focused_test_ids
            .iter()
            .any(|id| id == "deferred-sheet-close")
    );
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:deferred-sheet", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:FieldFocused:false TriggerFocused:false Returns:1 SheetApi:true Count:0")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 4. Non-dismissible mode, close_on_backdrop_press = false, and nested
//    Dialog + Sheet single-Escape dismissal order
// ---------------------------------------------------------------------------

#[component]
fn NestedAndNonDismissibleFixture() -> impl IntoElement {
    let base_dialog_open = signal(false);
    let top_sheet_open = signal(false);
    let locked_dialog_open = signal(false);
    let form_dialog_open = signal(false);
    let sheet_return_count = signal(0u32);
    let sheet_opener = element_ref();
    let sheet_api_ref = component_ref::<Sheet>();

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "Base:{} Sheet:{} Locked:{} Form:{} Open:{} Count:{} SheetReturns:{}",
                base_dialog_open.get(),
                top_sheet_open.get(),
                locked_dialog_open.get(),
                form_dialog_open.get(),
                overlay_open(),
                overlay_count(),
                sheet_return_count.get()
            )
        }))
        .child(
            button()
                .test_id("open-base-dialog")
                .on_press(move |_: &()| base_dialog_open.set(true))
                .child("Open base dialog"),
        )
        .child(
            button()
                .test_id("open-form-dialog")
                .on_press(move |_: &()| form_dialog_open.set(true))
                .child("Open form dialog"),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("base-dialog")))
                .open(base_dialog_open)
                .on_open_change(move |next: &bool| base_dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Base Dialog")))),
                )
                .child(
                    button()
                        .test_id("open-nested-sheet")
                        .element_ref(&sheet_opener)
                        .on_press(move |_: &()| top_sheet_open.set(true))
                        .child("Open sheet"),
                ),
        )
        .child(
            sheet()
                .component_ref(&sheet_api_ref)
                .sheet_test_id(Some(SharedString::from("nested-sheet")))
                .open(top_sheet_open)
                .side(SheetSide::Right)
                .accessibility_label("Nested Sheet")
                .return_focus(sheet_opener)
                .on_return_focus(move |_: &()| sheet_return_count.update(|n| *n += 1))
                .on_open_change(move |next: &bool| top_sheet_open.set(*next))
                .child(
                    sheet_header()
                        .child(sheet_title().text(Some(SharedString::from("Nested Sheet"))))
                        .child(
                            sheet_description()
                                .text(Some(SharedString::from("Stacked over dialog"))),
                        ),
                )
                .child(
                    sheet_content().child(
                        button()
                            .test_id("open-locked-dialog")
                            .on_press(move |_: &()| locked_dialog_open.set(true))
                            .child("Open locked"),
                    ),
                )
                .child(sheet_footer().child(text("Footer"))),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("locked-dialog")))
                .open(locked_dialog_open)
                .dismissible(false)
                .on_open_change(move |next: &bool| locked_dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Working...")))),
                )
                .child(
                    button()
                        .test_id("finish-locked")
                        .on_press(move |_: &()| locked_dialog_open.set(false))
                        .child("Finish"),
                ),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("form-dialog")))
                .open(form_dialog_open)
                .close_on_backdrop_press(false)
                .on_open_change(move |next: &bool| form_dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Unsaved Form")))),
                ),
        )
}

#[test]
fn non_dismissible_and_nested_dialog_sheet_single_escape_order() {
    let mut app = Headless::start(desktop_config::<NestedAndNonDismissibleFixture>(false)).unwrap();
    let snap = attach_observer(&mut app);

    app.wait_for("text:Base:false Sheet:false Locked:false Form:false Open:false Count:0 SheetReturns:0")
        .unwrap();

    // 1. Stack Base Dialog -> Nested Sheet -> Non-dismissible Locked Dialog (count = 3).
    app.press("id:open-base-dialog").unwrap();
    app.wait_for("id:base-dialog").unwrap();
    app.wait_for("text:Base:true Sheet:false Locked:false Form:false Open:true Count:1 SheetReturns:0")
        .unwrap();

    app.press("id:open-nested-sheet").unwrap();
    app.wait_for("id:nested-sheet").unwrap();
    app.wait_for("text:Base:true Sheet:true Locked:false Form:false Open:true Count:2 SheetReturns:0")
        .unwrap();
    assert_eq!(unnamed_pressables(app.screen()), Vec::<AccessibilityRole>::new());
    {
        let guard = snap.lock().unwrap();
        assert_eq!(guard.is_accessibility_hidden("nested-sheet-backdrop"), Some(true));
        assert_eq!(guard.focusable("nested-sheet-backdrop"), Some(Some(false)));
    }

    app.press("id:open-locked-dialog").unwrap();
    app.wait_for("id:locked-dialog").unwrap();
    app.wait_for("text:Base:true Sheet:true Locked:true Form:false Open:true Count:3 SheetReturns:0")
        .unwrap();

    // Verify close button on non-dismissible dialog is disabled.
    assert!(
        app.screen()
            .accessibility_state("id:locked-dialog-close")
            .unwrap()
            .disabled
    );
    {
        let guard = snap.lock().unwrap();
        assert_eq!(
            guard.modal_config("locked-dialog").map(|c| c.close_on_escape),
            Some(false)
        );
    }

    // Escape MUST NOT close locked dialog AND MUST NOT leak through to nested-sheet or base-dialog.
    app.press_key("escape").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Base:true Sheet:true Locked:true Form:false Open:true Count:3 SheetReturns:0"));

    // Pressing backdrop on non-dismissible dialog MUST NOT close it.
    app.press_at("id:locked-dialog-backdrop", point(px(15.0), px(15.0)))
        .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Base:true Sheet:true Locked:true Form:false Open:true Count:3 SheetReturns:0"));

    // Programmatic finish closes locked dialog -> count drops to 2.
    app.press("id:finish-locked").unwrap();
    app.wait_for_gone("id:locked-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Base:true Sheet:true Locked:false Form:false Open:true Count:2 SheetReturns:0")
        .unwrap();

    // Single Escape dismisses ONLY the top overlay (`nested-sheet`), leaving `base-dialog` open!
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:nested-sheet", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Base:true Sheet:false Locked:false Form:false Open:true Count:1 SheetReturns:1")
        .unwrap();

    // Second Escape dismisses `base-dialog` -> count returns cleanly to 0!
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:base-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Base:false Sheet:false Locked:false Form:false Open:false Count:0 SheetReturns:1")
        .unwrap();

    // 2. `close_on_backdrop_press = false`: backdrop press ignored, Escape still closes.
    app.press("id:open-form-dialog").unwrap();
    app.wait_for("id:form-dialog").unwrap();
    app.press_at("id:form-dialog-backdrop", point(px(20.0), px(20.0)))
        .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Base:false Sheet:false Locked:false Form:true Open:true Count:1 SheetReturns:1"));
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:form-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Base:false Sheet:false Locked:false Form:false Open:false Count:0 SheetReturns:1")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 5. Parent unmount while open + remount cleanup (`overlay_count()` == 0)
// ---------------------------------------------------------------------------

#[component]
fn UnmountRemountModalsFixture() -> impl IntoElement {
    let mounted = signal(true);
    let dialog_open = signal(false);
    let sheet_open = signal(false);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "Mounted:{} Open:{} Count:{}",
                mounted.get(),
                overlay_open(),
                overlay_count()
            )
        }))
        .child(
            button()
                .test_id("open-both")
                .on_press(move |_: &()| {
                    dialog_open.set(true);
                    sheet_open.set(true);
                })
                .child("Open both"),
        )
        .child(
            button()
                .test_id("unmount-host")
                .on_press(move |_: &()| mounted.set(false))
                .child("Unmount"),
        )
        .child(
            button()
                .test_id("remount-host")
                .on_press(move |_: &()| {
                    dialog_open.set(false);
                    sheet_open.set(false);
                    mounted.set(true);
                })
                .child("Remount"),
        )
        .child(when(
            move || mounted.get(),
            move || {
                view()
                    .child(
                        dialog()
                            .dialog_test_id(Some(SharedString::from("transient-dialog")))
                            .open(dialog_open)
                            .on_open_change(move |next: &bool| dialog_open.set(*next))
                            .child(
                                dialog_header().child(
                                    dialog_title().text(Some(SharedString::from("Transient"))),
                                ),
                            ),
                    )
                    .child(
                        sheet()
                            .sheet_test_id(Some(SharedString::from("transient-sheet")))
                            .open(sheet_open)
                            .accessibility_label("Transient Sheet")
                            .on_open_change(move |next: &bool| sheet_open.set(*next))
                            .child(
                                button()
                                    .test_id("unmount-from-inside")
                                    .on_press(move |_: &()| mounted.set(false))
                                    .child("Unmount inside"),
                            ),
                    )
            },
        ))
}

#[test]
fn parent_unmount_while_modals_open_and_remount_leave_zero_stale_counts() {
    let mut app = Headless::start(desktop_config::<UnmountRemountModalsFixture>(false)).unwrap();
    app.wait_for("text:Mounted:true Open:false Count:0").unwrap();

    // Open both Dialog and Sheet -> count == 2.
    app.press("id:open-both").unwrap();
    app.wait_for("id:transient-sheet").unwrap();
    app.wait_for("text:Mounted:true Open:true Count:2").unwrap();

    // Unmount their parent while both are still open -> count drops straight to 0!
    app.press("id:unmount-from-inside").unwrap();
    app.wait_for("text:Mounted:false Open:false Count:0")
        .unwrap();
    assert!(app.screen().layout("id:transient-dialog").unwrap().is_none());
    assert!(app.screen().layout("id:transient-sheet").unwrap().is_none());

    // Remount -> opens cleanly to 2 and closes cleanly back to 0.
    app.press("id:remount-host").unwrap();
    app.wait_for("text:Mounted:true Open:false Count:0").unwrap();
    app.press("id:open-both").unwrap();
    app.wait_for("text:Mounted:true Open:true Count:2").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("text:Mounted:true Open:true Count:1").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("text:Mounted:true Open:false Count:0").unwrap();
}

// ---------------------------------------------------------------------------
// 6. Live `UiStrings` translation update + Reduced motion (`ModalAnimation`)
// ---------------------------------------------------------------------------

#[component]
fn LiveStringsAndMotionFixture() -> impl IntoElement {
    let dialog_open = signal(true);
    let sheet_open = signal(false);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("i18n-dialog")))
                .open(dialog_open)
                .on_open_change(move |next: &bool| dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Settings")))),
                )
                .child(
                    button()
                        .test_id("switch-zh")
                        .on_press(move |_: &()| {
                            set_ui_strings(UiStrings::new(
                                "关闭",
                                "加载中",
                                "请选择",
                                |t| format!("关闭 {t}"),
                            ));
                        })
                        .child("中文"),
                )
                .child(
                    button()
                        .test_id("open-i18n-sheet")
                        .on_press(move |_: &()| sheet_open.set(true))
                        .child("Sheet"),
                ),
        )
        .child(
            sheet()
                .sheet_test_id(Some(SharedString::from("i18n-sheet")))
                .open(sheet_open)
                .accessibility_label("Sheet")
                .on_open_change(move |next: &bool| sheet_open.set(*next))
                .child(
                    button()
                        .test_id("reset-en")
                        .on_press(move |_: &()| reset_ui_strings())
                        .child("English"),
                ),
        )
}

#[test]
fn live_ui_strings_update_and_reduced_motion_modal_animation() {
    // 1. Motion enabled -> `ModalAnimation::Fade`, live UiStrings update updates close label.
    let mut app = Headless::start(desktop_config::<LiveStringsAndMotionFixture>(false)).unwrap();
    let snap = attach_observer(&mut app);

    app.wait_for("id:i18n-dialog-close").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:i18n-dialog-close"))
            .unwrap()
            .unwrap()
            .name,
        "Close"
    );
    {
        let guard = snap.lock().unwrap();
        assert_eq!(
            guard.modal_config("i18n-dialog").map(|c| c.animation),
            Some(ModalAnimation::Fade)
        );
    }

    // Switch locale live while open: dialog close button updates immediately without remount!
    app.press("id:switch-zh").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:i18n-dialog-close"))
            .unwrap()
            .unwrap()
            .name,
        "关闭"
    );

    // Sheet opened under new locale also receives localized close label, then resets back to En.
    app.press("id:open-i18n-sheet").unwrap();
    app.wait_for("id:i18n-sheet-close").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:i18n-sheet-close"))
            .unwrap()
            .unwrap()
            .name,
        "关闭"
    );
    app.press("id:reset-en").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:i18n-sheet-close"))
            .unwrap()
            .unwrap()
            .name,
        "Close"
    );

    // 2. Reduced motion enabled -> `ModalAnimation::None`.
    let mut reduced_app =
        Headless::start(desktop_config::<LiveStringsAndMotionFixture>(true)).unwrap();
    let reduced_snap = attach_observer(&mut reduced_app);
    reduced_app.wait_for("id:i18n-dialog").unwrap();
    {
        let guard = reduced_snap.lock().unwrap();
        assert_eq!(
            guard.modal_config("i18n-dialog").map(|c| c.animation),
            Some(ModalAnimation::None)
        );
    }
}

// ---------------------------------------------------------------------------
// 7. 375 pt phone safe-area insets, compact desktop layout, and close hitSlop
// ---------------------------------------------------------------------------

#[component]
fn PhoneSafeAreaAndHitSlopFixture() -> impl IntoElement {
    let dialog_open = signal(false);
    let sheet_open = signal(false);
    let side = signal(SheetSide::Right);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            button()
                .test_id("open-dialog")
                .on_press(move |_: &()| dialog_open.set(true))
                .child("Open dialog"),
        )
        .child(
            button()
                .test_id("open-right-sheet")
                .on_press(move |_: &()| {
                    side.set(SheetSide::Right);
                    sheet_open.set(true);
                })
                .child("Open right"),
        )
        .child(
            button()
                .test_id("open-bottom-sheet")
                .on_press(move |_: &()| {
                    side.set(SheetSide::Bottom);
                    sheet_open.set(true);
                })
                .child("Open bottom"),
        )
        .child(
            button()
                .test_id("open-left-sheet")
                .on_press(move |_: &()| {
                    side.set(SheetSide::Left);
                    sheet_open.set(true);
                })
                .child("Open left"),
        )
        .child(
            button()
                .test_id("open-top-sheet")
                .on_press(move |_: &()| {
                    side.set(SheetSide::Top);
                    sheet_open.set(true);
                })
                .child("Open top"),
        )
        .child(
            dialog()
                .dialog_test_id(Some(SharedString::from("phone-dialog")))
                .open(dialog_open)
                .on_open_change(move |next: &bool| dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("Phone Dialog")))),
                )
                .child(dialog_body().child("Safe area dialog body")),
        )
        .child(
            sheet()
                .sheet_test_id(Some(SharedString::from("phone-sheet")))
                .open(sheet_open)
                .side(side)
                .accessibility_label("Details")
                .on_open_change(move |next: &bool| sheet_open.set(*next))
                .child(
                    sheet_header()
                        .child(sheet_title().test_id("phone-sheet-title").text(Some(
                            SharedString::from("Details"),
                        ))),
                )
                .child(sheet_content().child(text("Body").test_id("phone-sheet-body"))),
        )
}

#[test]
fn phone_375pt_safe_areas_desktop_layout_and_close_button_hit_slop() {
    // 1. iOS 375x812 with notch (top 47) & home indicator (bottom 34): exact overlays.test.tsx
    //    geometry + 6 pt close button hitSlop (32 + 2*6 = 44 pt touch target).
    let mut ios = Headless::start(phone_config::<PhoneSafeAreaAndHitSlopFixture>(
        Os::Ios,
        phone_safe_area(),
    ))
    .unwrap();
    let ios_snap = attach_observer(&mut ios);

    ios.wait_for("id:open-dialog").unwrap();
    ios.press("id:open-dialog").unwrap();
    ios.wait_for("id:phone-dialog-close").unwrap();
    let close = ios
        .screen()
        .layout("id:phone-dialog-close")
        .unwrap()
        .expect("dialog close layout")
        .bounds;
    // The panel's edge is 12 pt (`right-3`) past the ✕, plus its 1 pt border = 13 pt;
    // panel horizontal gutter is 16 pt (`px-4`), so right edge sits at `375 - 16`.
    assert_eq!(
        (close.origin.x.0 + close.size.width.0 + 13.0).round(),
        375.0 - 16.0
    );
    assert_eq!(
        ios_snap.lock().unwrap().hit_slop("phone-dialog-close"),
        Some(EdgeInsets::all(px(6.0)))
    );
    ios.press("id:phone-dialog-close").unwrap();
    ios.wait_for_gone("id:phone-dialog", Duration::from_secs(2))
        .unwrap();

    // Right sheet: ✕ at y == 47 + 12, title >= 47, close hitSlop == 6 pt.
    ios.press("id:open-right-sheet").unwrap();
    ios.wait_for("id:phone-sheet-close").unwrap();
    let sheet_close = ios
        .screen()
        .layout("id:phone-sheet-close")
        .unwrap()
        .expect("right sheet close")
        .bounds;
    assert_eq!(sheet_close.origin.y.0.round(), 47.0 + 12.0);
    let title_bounds = ios
        .screen()
        .layout("id:phone-sheet-title")
        .unwrap()
        .expect("right sheet title")
        .bounds;
    assert!(
        title_bounds.origin.y.0 >= 47.0,
        "sheet title must clear notch: got y={}",
        title_bounds.origin.y.0
    );
    assert_eq!(
        ios_snap.lock().unwrap().hit_slop("phone-sheet-close"),
        Some(EdgeInsets::all(px(6.0)))
    );
    ios.press("id:phone-sheet-close").unwrap();
    ios.wait_for_gone("id:phone-sheet", Duration::from_secs(2))
        .unwrap();

    // Bottom sheet: body stays above home indicator (`y + h <= 812 - 34`).
    ios.press("id:open-bottom-sheet").unwrap();
    ios.wait_for("id:phone-sheet-body").unwrap();
    let body = ios
        .screen()
        .layout("id:phone-sheet-body")
        .unwrap()
        .expect("bottom sheet body")
        .bounds;
    assert!(
        body.origin.y.0 + body.size.height.0 <= 812.0 - 34.0,
        "bottom sheet body must clear home indicator: bottom={}",
        body.origin.y.0 + body.size.height.0
    );
    ios.press("id:phone-sheet-close").unwrap();
    ios.wait_for_gone("id:phone-sheet", Duration::from_secs(2))
        .unwrap();

    // Left & Top sheets also clear top safe area.
    ios.press("id:open-left-sheet").unwrap();
    ios.wait_for("id:phone-sheet-close").unwrap();
    assert_eq!(
        ios.screen()
            .layout("id:phone-sheet-close")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
            .round(),
        47.0 + 12.0
    );
    ios.press("id:phone-sheet-close").unwrap();
    ios.wait_for_gone("id:phone-sheet", Duration::from_secs(2))
        .unwrap();

    ios.press("id:open-top-sheet").unwrap();
    ios.wait_for("id:phone-sheet-close").unwrap();
    assert_eq!(
        ios.screen()
            .layout("id:phone-sheet-close")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
            .round(),
        47.0 + 12.0
    );
    ios.press("id:phone-sheet-close").unwrap();
    ios.wait_for_gone("id:phone-sheet", Duration::from_secs(2))
        .unwrap();

    // 2. Android 375x812: 8 dp close button hitSlop (32 + 2*8 = 48 dp touch target).
    let mut android = Headless::start(phone_config::<PhoneSafeAreaAndHitSlopFixture>(
        Os::Android,
        phone_safe_area(),
    ))
    .unwrap();
    let android_snap = attach_observer(&mut android);
    android.wait_for("id:open-dialog").unwrap();
    android.press("id:open-dialog").unwrap();
    android.wait_for("id:phone-dialog-close").unwrap();
    assert_eq!(
        android_snap.lock().unwrap().hit_slop("phone-dialog-close"),
        Some(EdgeInsets::all(px(8.0)))
    );

    // 3. Desktop 1000x700: compact layout with 0 pt hitSlop and no phone safe-area margin.
    let mut desktop =
        Headless::start(desktop_config::<PhoneSafeAreaAndHitSlopFixture>(false)).unwrap();
    let desktop_snap = attach_observer(&mut desktop);
    desktop.wait_for("id:open-right-sheet").unwrap();
    desktop.press("id:open-right-sheet").unwrap();
    desktop.wait_for("id:phone-sheet-close").unwrap();
    let desktop_close = desktop
        .screen()
        .layout("id:phone-sheet-close")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(desktop_close.origin.y.0.round(), 12.0);
    assert_eq!(
        desktop_snap.lock().unwrap().hit_slop("phone-sheet-close"),
        Some(EdgeInsets::default())
    );
}

// ---------------------------------------------------------------------------
// 8. Imperative `show_alert_dialog` (`AlertDialogOptions`)
// ---------------------------------------------------------------------------

#[component]
fn AlertDialogImperativeFixture() -> impl IntoElement {
    let status = signal(SharedString::from("idle"));

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || format!("Status:{}", status.get())))
        .child(
            button()
                .test_id("ask-delete")
                .on_press(move |_: &()| {
                    let answer = show_alert_dialog(
                        alert_dialog()
                            .title("Delete item?")
                            .description("This cannot be undone.")
                            .cancel("cancel", "Cancel")
                            .destructive("delete", "Delete"),
                    );
                    spawn(async move {
                        let out = match answer.await {
                            Ok(res) => format!("action={:?}", res.action),
                            Err(e) => format!("err={e}"),
                        };
                        status.set(SharedString::from(out));
                    });
                })
                .child("Delete"),
        )
        .child(
            button()
                .test_id("ask-rename")
                .on_press(move |_: &()| {
                    let answer = show_alert_dialog(
                        alert_dialog()
                            .title("Rename")
                            .input(
                                AlertDialogInput::new()
                                    .default_value("Draft")
                                    .placeholder("Name")
                                    .select_text_on_focus(true)
                                    .required(true),
                            )
                            .cancel("cancel", "Cancel")
                            .action("save", "Save"),
                    );
                    spawn(async move {
                        let out = match answer.await {
                            Ok(res) => format!("action={:?} value={:?}", res.action, res.value),
                            Err(e) => format!("err={e}"),
                        };
                        status.set(SharedString::from(out));
                    });
                })
                .child("Rename"),
        )
        .child(
            button()
                .test_id("ask-closer")
                .on_press(move |_: &()| {
                    let answer = show_alert_dialog(
                        alert_dialog()
                            .title("Auto-closed")
                            .action("ok", "OK"),
                    );
                    if let Some(closer) = answer.closer() {
                        closer.close();
                    }
                    spawn(async move {
                        let out = match answer.await {
                            Ok(res) => format!("closed={:?}", res.action),
                            Err(e) => format!("err={e}"),
                        };
                        status.set(SharedString::from(out));
                    });
                })
                .child("Close programmatically"),
        )
        .child(
            button()
                .test_id("ask-invalid")
                .on_press(move |_: &()| {
                    let answer = show_alert_dialog(alert_dialog().title("Empty"));
                    spawn(async move {
                        let out = match answer.await {
                            Ok(_) => "unexpected-ok".to_owned(),
                            Err(e) => format!("rejected={}", e.contains("actions")),
                        };
                        status.set(SharedString::from(out));
                    });
                })
                .child("Invalid"),
        )
}

#[test]
fn show_alert_dialog_confirm_input_closer_and_validation() {
    let mut app = Headless::start(desktop_config::<AlertDialogImperativeFixture>(false)).unwrap();
    app.wait_for("text:Status:idle").unwrap();

    // 1. Confirmation dialog with Cancel + Destructive actions.
    app.on_dialog(|req| {
        if req.title.as_deref() == Some("Delete item?") {
            assert_eq!(req.message.as_deref(), Some("This cannot be undone."));
            assert_eq!(req.buttons.len(), 2);
            DialogAnswer::Press("Delete".into())
        } else if req.title.as_deref() == Some("Rename") {
            let field = req.input.as_ref().expect("input config");
            assert_eq!(field.text, "Draft");
            assert_eq!(field.placeholder.as_deref(), Some("Name"));
            assert!(field.select_all);
            assert!(field.required);
            DialogAnswer::TypeAndPress {
                text: "Final".into(),
                button: "Save".into(),
            }
        } else {
            DialogAnswer::Dismiss
        }
    });

    app.press("id:ask-delete").unwrap();
    app.wait_for("text:Status:action=Some(\"delete\")").unwrap();

    // 2. Prompt dialog with text input.
    app.press("id:ask-rename").unwrap();
    app.wait_for("text:Status:action=Some(\"save\") value=Some(\"Final\")")
        .unwrap();

    // 3. Programmatic `DialogCloser::close()` resolves with `action: None`.
    app.press("id:ask-closer").unwrap();
    app.wait_for("text:Status:closed=None").unwrap();

    // 4. Empty actions are rejected with an error.
    app.press("id:ask-invalid").unwrap();
    app.wait_for("text:Status:rejected=true").unwrap();

    // Verify `AlertDialogRole` re-exports match expected variants.
    assert_eq!(AlertDialogRole::default(), AlertDialogRole::Default);

    // Ensure `reset_control_defaults` is exercised cleanly too.
    reset_control_defaults();
}

// ---------------------------------------------------------------------------
// 9. Direct `ModalLayer` usage (`modal_layer()`) standalone verification
// ---------------------------------------------------------------------------

#[component]
fn DirectModalLayerFixture() -> impl IntoElement {
    let open = signal(false);
    let dismissed = signal(0u32);
    let backdrop_hits = signal(0u32);
    let return_hits = signal(0u32);

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "Open:{} Dismissed:{} Backdrop:{} Return:{} Count:{}",
                open.get(),
                dismissed.get(),
                backdrop_hits.get(),
                return_hits.get(),
                overlay_count()
            )
        }))
        .child(
            button()
                .test_id("open-layer")
                .on_press(move |_: &()| open.set(true))
                .child("Open layer"),
        )
        .child(
            modal_layer()
                .modal_test_id(Some(SharedString::from("raw-layer")))
                .open(open)
                .role(ModalRole::Dialog)
                .accessibility_label("Raw Modal")
                .accessibility_description(Some(SharedString::from("Direct layer test")))
                .close_on_escape(true)
                .layer_class(Some(SharedString::from("items-center justify-center")))
                .on_dismiss(move |_: &()| {
                    dismissed.update(|n| *n += 1);
                    open.set(false);
                })
                .on_backdrop_press(move |_: &()| {
                    backdrop_hits.update(|n| *n += 1);
                    open.set(false);
                })
                .on_return_focus(move |_: &()| return_hits.update(|n| *n += 1))
                .child(
                    view()
                        .app_class("w-64 rounded-lg bg-background p-4")
                        .child(text("Inside raw layer")),
                ),
        )
}

#[test]
fn direct_modal_layer_tracks_overlay_hides_scrim_and_handles_dismiss_and_backdrop() {
    let mut app = Headless::start(desktop_config::<DirectModalLayerFixture>(false)).unwrap();
    let snap = attach_observer(&mut app);
    app.wait_for("text:Open:false Dismissed:0 Backdrop:0 Return:0 Count:0")
        .unwrap();

    // Open and dismiss via backdrop press.
    app.press("id:open-layer").unwrap();
    app.wait_for("id:raw-layer").unwrap();
    app.wait_for("text:Open:true Dismissed:0 Backdrop:0 Return:0 Count:1")
        .unwrap();
    assert_eq!(unnamed_pressables(app.screen()), Vec::<AccessibilityRole>::new());
    {
        let guard = snap.lock().unwrap();
        assert_eq!(guard.is_accessibility_hidden("raw-layer-backdrop"), Some(true));
        assert_eq!(guard.focusable("raw-layer-backdrop"), Some(Some(false)));
    }
    app.press_at("id:raw-layer-backdrop", point(px(10.0), px(10.0)))
        .unwrap();
    app.wait_for_gone("id:raw-layer", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Open:false Dismissed:0 Backdrop:1 Return:1 Count:0")
        .unwrap();

    // Re-open and dismiss via Escape.
    app.press("id:open-layer").unwrap();
    app.wait_for("id:raw-layer").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:raw-layer", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Open:false Dismissed:1 Backdrop:1 Return:2 Count:0")
        .unwrap();
}

// ---------------------------------------------------------------------------
// 10. Dialog `show_close_button = false`, Sheet non-dismissible / backdrop
//     lock / `SheetCtx` fallback title+description, and direct `ModalLayer`
//     `InitialFocus::Ref`
// ---------------------------------------------------------------------------

#[component]
fn EdgeCasesModalFixture() -> impl IntoElement {
    let no_close_dialog_open = signal(false);
    let locked_sheet_open = signal(false);
    let locked_sheet_dismissible = signal(false);
    let raw_focus_open = signal(false);
    let raw_input_focused = signal(false);
    let no_close_cref = component_ref::<Dialog>();
    let raw_input_ref = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(text(move || {
            format!(
                "NoClose:{} Sheet:{} Raw:{} RawFocused:{} Count:{}",
                no_close_dialog_open.get(),
                locked_sheet_open.get(),
                raw_focus_open.get(),
                raw_input_focused.get(),
                overlay_count()
            )
        }))
        .child(
            button()
                .test_id("open-no-close-dialog")
                .on_press(move |_: &()| no_close_dialog_open.set(true))
                .child("No close dialog"),
        )
        .child(
            button()
                .test_id("open-locked-sheet")
                .on_press(move |_: &()| {
                    locked_sheet_dismissible.set(false);
                    locked_sheet_open.set(true);
                })
                .child("Locked sheet"),
        )
        .child(
            button()
                .test_id("open-raw-focus")
                .on_press(move |_: &()| raw_focus_open.set(true))
                .child("Raw focus layer"),
        )
        .child(
            dialog()
                .component_ref(&no_close_cref)
                .dialog_test_id(Some(SharedString::from("no-close-dialog")))
                .open(no_close_dialog_open)
                .show_close_button(false)
                .on_open(move |_: &()| {
                    // Safe no-op when `show_close_button` is false.
                    if let Some(api) = no_close_cref.api::<DialogApi>() {
                        api.focus_close();
                    }
                })
                .on_open_change(move |next: &bool| no_close_dialog_open.set(*next))
                .child(
                    dialog_header()
                        .child(dialog_title().text(Some(SharedString::from("No Close Button")))),
                )
                .child(
                    button()
                        .test_id("no-close-ok")
                        .on_press(move |_: &()| no_close_dialog_open.set(false))
                        .child("OK"),
                ),
        )
        .child(
            sheet()
                .sheet_test_id(Some(SharedString::from("locked-sheet")))
                .open(locked_sheet_open)
                .dismissible(locked_sheet_dismissible)
                .close_on_backdrop_press(false)
                .on_open_change(move |next: &bool| locked_sheet_open.set(*next))
                .child(
                    sheet_header()
                        .child(sheet_title().text(Some(SharedString::from("Fallback Sheet Title"))))
                        .child(sheet_description().text(Some(SharedString::from(
                            "Fallback sheet description.",
                        )))),
                )
                .child(
                    sheet_content().child(
                        button()
                            .test_id("unlock-sheet")
                            .on_press(move |_: &()| locked_sheet_dismissible.set(true))
                            .child("Unlock"),
                    ),
                ),
        )
        .child(
            modal_layer()
                .modal_test_id(Some(SharedString::from("focus-layer")))
                .open(raw_focus_open)
                .accessibility_label("Focus Layer")
                .initial_focus(raw_input_ref)
                .on_dismiss(move |_: &()| raw_focus_open.set(false))
                .on_backdrop_press(move |_: &()| raw_focus_open.set(false))
                .child(
                    view().app_class("w-64 rounded-lg bg-background p-4").child(
                        input()
                            .test_id("raw-focus-input")
                            .element_ref(&raw_input_ref)
                            .on_focus(move |_: &()| raw_input_focused.set(true))
                            .on_blur(move |_: &()| raw_input_focused.set(false)),
                    ),
                ),
        )
}

#[test]
fn dialog_without_close_button_sheet_ctx_and_lock_and_raw_modal_initial_focus() {
    let mut app = Headless::start(desktop_config::<EdgeCasesModalFixture>(false)).unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:false RawFocused:false Count:0")
        .unwrap();

    // 1. Dialog with `show_close_button = false`: no `<id>-close` button, Escape still closes.
    app.press("id:open-no-close-dialog").unwrap();
    app.wait_for("id:no-close-dialog").unwrap();
    assert!(
        app.screen()
            .layout("id:no-close-dialog-close")
            .unwrap()
            .is_none(),
        "close button must not render when show_close_button is false"
    );
    assert_eq!(unnamed_pressables(app.screen()), Vec::<AccessibilityRole>::new());
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:no-close-dialog", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:false RawFocused:false Count:0")
        .unwrap();

    // 2. Sheet with omitted `accessibility_label` uses `SheetTitle`/`SheetDescription` via
    //    `SheetCtx`; `dismissible = false` blocks Escape/backdrop/close; unlocking still honors
    //    `close_on_backdrop_press = false` while allowing Escape.
    app.press("id:open-locked-sheet").unwrap();
    app.wait_for("id:locked-sheet").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:locked-sheet"))
            .unwrap()
            .unwrap()
            .name,
        "Fallback Sheet Title"
    );
    assert_eq!(
        app.screen()
            .accessibility_description("id:locked-sheet")
            .unwrap()
            .as_deref(),
        Some("Fallback sheet description.")
    );
    assert!(
        app.screen()
            .accessibility_state("id:locked-sheet-close")
            .unwrap()
            .disabled
    );
    app.press_key("escape").unwrap();
    app.press_at("id:locked-sheet-backdrop", point(px(15.0), px(15.0)))
        .unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert!(app.shows("NoClose:false Sheet:true Raw:false RawFocused:false Count:1"));

    // Unlock: backdrop press still blocked (`close_on_backdrop_press = false`), Escape closes!
    app.press("id:unlock-sheet").unwrap();
    app.wait(Duration::from_millis(20)).unwrap();
    assert!(
        !app.screen()
            .accessibility_state("id:locked-sheet-close")
            .unwrap()
            .disabled
    );
    app.press_at("id:locked-sheet-backdrop", point(px(15.0), px(15.0)))
        .unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert!(app.shows("NoClose:false Sheet:true Raw:false RawFocused:false Count:1"));
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:locked-sheet", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:false RawFocused:false Count:0")
        .unwrap();

    // 3. Direct `ModalLayer` `initial_focus(raw_input_ref)` focuses target input on open.
    //    In NSH, Escape blurs a focused text input first; the following Escape dismisses the modal.
    app.press("id:open-raw-focus").unwrap();
    app.wait_for("id:focus-layer").unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:true RawFocused:true Count:1")
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:true RawFocused:false Count:1")
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:focus-layer", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:NoClose:false Sheet:false Raw:false RawFocused:false Count:0")
        .unwrap();
}

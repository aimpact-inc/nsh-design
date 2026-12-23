//! Headless Rust D3 Selection & Navigation verification suite (`nsh-testing` with
//! `default-features = false`, ZERO QuickJS).
//!
//! Exercises `Select`, `Tabs`, `TabsList`, `TabsTrigger`, and `TabsContent` — including grouped
//! `Select` with duplicate display titles across groups, group-qualified trigger labels
//! (`"Group › Title"`), combobox `testID` & `<id>-chevron`, controlled & uncontrolled selection,
//! disabled options, cleared value, typeahead, Escape dismissal, focus return, clean
//! `overlay_count()` on unmount, phone `44 pt` iOS / `48 dp` Android option row sizing, `Tabs`
//! across all 3 variants (`default` segmented pill track, `line`, `chips`), pointer & keyboard
//! roving navigation, panel agreement, single-event-per-change delivery, live theme/locale switches
//! preserving selection, and pure-Rust `tabs_style()` / `tab_style()` / `select_style()`
//! `.apply(...)` host-element handoff (`gen-ui` `#11#issuecomment-7694982107` §3).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::geometry::Axis;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{MountItem, NodeId};
use nsh_design::{
    DesignStyle, SELECT_GROUP_CLASS, SELECT_LIST_CLASS, SelectEvent,
    SelectItem, SelectOption, SelectSize, SelectValue, TABS_CONTENT_CLASS, TABS_ROOT_CLASS, TabsListVariant, TabsValue,
    UiStrings, apply_design_theme, button, field_error, format_select_title, icon, overlay_count,
    overlay_open, reset_theme, reset_ui_strings, select, select_item_classes, select_popup_classes,
    select_style, select_trigger_classes, select_trigger_text_classes, select_trigger_title,
    set_ui_strings, tab_style, tabs, tabs_content, tabs_indicator_classes, tabs_list,
    tabs_list_classes, tabs_style, tabs_trigger, tabs_trigger_classes, tabs_trigger_foreground,
    tabs_trigger_text_classes,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(dark: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(960.0), px(720.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        nsh_core::platform::ColorScheme::Dark
    } else {
        nsh_core::platform::ColorScheme::Light
    };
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
    config
}

#[derive(Default)]
struct TreeSnapshot {
    id_by_node: HashMap<NodeId, String>,
    styles: HashMap<NodeId, nsh_core::ViewStyle>,
    frames: HashMap<NodeId, Bounds<Points>>,
    props: HashMap<NodeId, nsh_core::ViewProps>,
}

impl TreeSnapshot {
    fn node_for(&self, test_id: &str) -> Option<NodeId> {
        self.id_by_node
            .iter()
            .find_map(|(&node, id)| (id == test_id).then_some(node))
    }

    fn style_for(&self, test_id: &str) -> Option<nsh_core::ViewStyle> {
        self.node_for(test_id)
            .and_then(|n| self.styles.get(&n).cloned())
    }

    fn apply_batch(&mut self, batch: &nsh_core::MountBatch) {
        for item in &batch.items {
            match item {
                MountItem::ViewProps { id, props } => {
                    if let Some(tid) = &props.test_id {
                        self.id_by_node.insert(*id, tid.to_string());
                    }
                    self.props.insert(*id, (**props).clone());
                }
                MountItem::ViewStyle { id, style } => {
                    self.styles.insert(*id, (**style).clone());
                }
                MountItem::Frame { id, frame } => {
                    self.frames.insert(*id, *frame);
                }
                MountItem::Delete { id } => {
                    self.id_by_node.remove(id);
                    self.styles.remove(id);
                    self.frames.remove(id);
                    self.props.remove(id);
                }
                _ => {}
            }
        }
    }
}

fn attach_snapshot(app: &mut Headless) -> Arc<Mutex<TreeSnapshot>> {
    let snap = Arc::new(Mutex::new(TreeSnapshot::default()));
    let obs = Arc::clone(&snap);
    app.observe(move |_step, batch| {
        obs.lock().unwrap().apply_batch(batch);
    });
    snap
}

fn height_of(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("expected layout for `{selector}`"))
        .bounds
        .size
        .height
        .0
}

fn width_of(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("expected layout for `{selector}`"))
        .bounds
        .size
        .width
        .0
}

fn has_text_containing(app: &Headless, needle: &str) -> bool {
    app.screen().texts().iter().any(|t| t.contains(needle))
}

fn wait_text_containing(app: &mut Headless, needle: &str) {
    let want = needle.to_owned();
    app.wait_until(
        &format!("text containing `{want}`"),
        Duration::from_secs(2),
        move |screen| screen.texts().iter().any(|t| t.contains(want.as_str())),
    )
    .unwrap_or_else(|e| panic!("{e}; screen texts: {:?}", app.screen().texts()));
}

// ---------------------------------------------------------------------------
// 1. Native module registration, zero undocumented items, flat web-splitting & pure recipes
// ---------------------------------------------------------------------------

#[test]
fn native_module_registry_web_split_docs_and_recipes_for_select_and_tabs() {
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].specifier(), Some("nsh-design/native"));
    assert!(
        sets[0].undocumented().is_empty(),
        "nsh-design/native must have zero undocumented items: {:?}",
        sets[0].undocumented()
    );

    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must support per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let part_names: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in ["Select", "Tabs", "TabsList", "TabsTrigger", "TabsContent"] {
        assert!(
            part_names.contains(&expected),
            "missing split part `{expected}` in {part_names:?}"
        );
    }

    let recipes_mod = sets[0]
        .module_specs()
        .into_iter()
        .find(|m| m.name == "Recipes")
        .expect("Recipes module must be registered");
    for expected in [
        "tabsListClasses",
        "tabsIndicatorClasses",
        "tabsTriggerClasses",
        "tabsTriggerForeground",
        "tabsTriggerText",
    ] {
        let func = recipes_mod
            .functions
            .iter()
            .find(|f| f.name == expected)
            .unwrap_or_else(|| panic!("missing Recipes.{expected}"));
        assert!(
            !func.doc.trim().is_empty(),
            "Recipes.{expected} must carry doc comments"
        );
    }

    // Verify generated `.d.ts` declarations for Select, Tabs family, and Recipes match our thin TSX adapters.
    let dts = nsh_core::element::declarations(&reg, &[]);
    assert!(dts.contains("export interface SelectProps"), "missing SelectProps in .d.ts");
    assert!(dts.contains("triggerTestId?: string"), "missing triggerTestId in SelectProps .d.ts");
    assert!(dts.contains("triggerClass?: string"), "missing triggerClass in SelectProps .d.ts");
    assert!(dts.contains("onValueChange?: (event: { value: string | null }) => void"), "missing Select onValueChange in .d.ts");
    assert!(dts.contains("export interface TabsProps"), "missing TabsProps in .d.ts");
    assert!(dts.contains("export interface TabsListProps"), "missing TabsListProps in .d.ts");
    assert!(dts.contains("export interface TabsTriggerProps"), "missing TabsTriggerProps in .d.ts");
    assert!(dts.contains("export interface TabsContentProps"), "missing TabsContentProps in .d.ts");
    assert!(dts.contains("tabsTriggerForeground(selected: boolean): string"), "missing Recipes.tabsTriggerForeground in .d.ts");
    assert!(dts.contains("tabsTriggerText(selected: boolean): string"), "missing Recipes.tabsTriggerText in .d.ts");

    // Select title formatting & duplicate-title disambiguation
    let items: Vec<SelectOption> = vec![
        SelectItem::new("plain", "Plain option"),
        SelectItem::new("openai:default", "Default model").group("OpenAI"),
        SelectItem::new("anthropic:default", "Default model").group("Anthropic"),
        SelectItem::new("empty-group", "Ungrouped").group(""),
    ];
    assert_eq!(format_select_title(&items[0]).as_ref(), "Plain option");
    assert_eq!(
        format_select_title(&items[1]).as_ref(),
        "OpenAI › Default model"
    );
    assert_eq!(
        format_select_title(&items[2]).as_ref(),
        "Anthropic › Default model"
    );
    assert_eq!(format_select_title(&items[3]).as_ref(), "Ungrouped");

    assert_eq!(
        select_trigger_title(&items, Some("openai:default")).as_deref(),
        Some("OpenAI › Default model")
    );
    assert_eq!(
        select_trigger_title(&items, Some("anthropic:default")).as_deref(),
        Some("Anthropic › Default model")
    );
    assert_eq!(select_trigger_title(&items, None), None);
    assert_eq!(select_trigger_title(&items, Some("missing")), None);

    // Select recipes & SelectStyle
    assert!(select_trigger_classes(SelectSize::Default, false).contains("h-9"));
    assert!(select_trigger_classes(SelectSize::Sm, false).contains("h-8"));
    assert!(select_trigger_classes(SelectSize::Default, true).contains("border-destructive"));
    assert!(select_trigger_classes(SelectSize::Default, false).contains("border-input"));
    assert!(select_trigger_text_classes(true).contains("text-foreground"));
    assert!(select_trigger_text_classes(false).contains("text-muted-foreground"));
    assert!(select_popup_classes().contains("bg-popover"));
    assert!(select_popup_classes().contains("p-1"));
    assert_eq!(SELECT_LIST_CLASS, "gap-0.5");
    assert!(SELECT_GROUP_CLASS.contains("text-muted-foreground"));
    assert!(select_item_classes("").contains("min-h-8"));
    assert!(select_item_classes("min-h-11").contains("min-h-11"));
    assert!(select_item_classes("min-h-12").contains("min-h-12"));

    let ss = select_style().size(SelectSize::Sm).invalid(true);
    assert_eq!(
        ss.trigger_class(),
        select_trigger_classes(SelectSize::Sm, true)
    );
    assert_eq!(ss.popup_class(), select_popup_classes());
    assert_eq!(ss.list_class(), SELECT_LIST_CLASS);
    assert_eq!(ss.group_class(), SELECT_GROUP_CLASS);

    // Tabs recipes & TabsStyle / TabStyle across all 3 variants
    assert_eq!(TABS_ROOT_CLASS, "gap-2");
    assert_eq!(TABS_CONTENT_CLASS, "flex-1");
    assert!(tabs_list_classes(TabsListVariant::Default).contains("bg-muted"));
    assert!(tabs_list_classes(TabsListVariant::Line).contains("border-b border-border"));
    assert!(tabs_list_classes(TabsListVariant::Chips).contains("min-w-0"));
    assert!(tabs_indicator_classes(TabsListVariant::Default).contains("inset-y-[3px]"));
    assert!(tabs_indicator_classes(TabsListVariant::Line).contains("bottom-0 h-0.5"));
    assert!(tabs_indicator_classes(TabsListVariant::Chips).contains("inset-y-0"));

    assert!(tabs_trigger_classes(TabsListVariant::Default).contains("flex-auto"));
    assert!(tabs_trigger_classes(TabsListVariant::Line).contains("h-full px-2"));
    assert!(tabs_trigger_classes(TabsListVariant::Chips).contains("h-8"));
    assert_eq!(tabs_trigger_foreground(true), "text-foreground");
    assert_eq!(tabs_trigger_foreground(false), "text-muted-foreground");
    assert!(tabs_trigger_text_classes(true).contains("text-foreground"));
    assert!(tabs_trigger_text_classes(false).contains("text-muted-foreground"));

    for variant in TabsListVariant::ALL {
        let ts = tabs_style().variant(variant);
        assert_eq!(ts.list_class(), tabs_list_classes(variant));
        assert_eq!(ts.class(), tabs_list_classes(variant));
        assert_eq!(ts.indicator_class(), tabs_indicator_classes(variant));

        let item_on = tab_style().variant(variant).selected(true);
        let item_off = tab_style().variant(variant).selected(false);
        assert_eq!(item_on.box_class(), tabs_trigger_classes(variant));
        assert_eq!(item_on.class(), tabs_trigger_classes(variant));
        assert_eq!(item_on.foreground_class(), "text-foreground");
        assert_eq!(item_off.foreground_class(), "text-muted-foreground");
        assert_eq!(item_on.text_class(), tabs_trigger_text_classes(true));
        assert_eq!(item_off.text_class(), tabs_trigger_text_classes(false));
    }
}

// ---------------------------------------------------------------------------
// 2. Grouped Select: duplicate display titles, Group › Title, combobox testID, disabled option
// ---------------------------------------------------------------------------

#[component]
fn GroupedSelectFixture() -> impl IntoElement {
    let selected = signal(Some(SharedString::from("openai:default")));
    let changes = signal(Vec::<String>::new());
    let open_events = signal(Vec::<String>::new());

    let items = vec![
        SelectItem::new("openai:default", "Default model").group("OpenAI"),
        SelectItem::new("openai:fast", "Fast model").group("OpenAI"),
        SelectItem::new("anthropic:default", "Default model").group("Anthropic"),
        SelectItem::new("anthropic:legacy", "Legacy model")
            .group("Anthropic")
            .disabled(true),
    ];

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            select()
                .trigger_test_id("model-select")
                .trigger_class("w-64")
                .accessibility_label("Model")
                .items(items)
                .value(move || SelectValue::Controlled(selected.get()))
                .on_value_change(move |next: &Option<SharedString>| {
                    selected.set(next.clone());
                    changes.update(|log| {
                        log.push(next.as_deref().unwrap_or("null").to_owned());
                    });
                })
                .on_open_change(move |ev: &SelectEvent| {
                    if let SelectEvent::OpenChange(open, reason) = ev {
                        open_events.update(|log| log.push(format!("{open}:{reason:?}")));
                    }
                }),
        )
        .child(
            button()
                .test_id("clear-model")
                .on_press(move || selected.set(None))
                .child("Clear"),
        )
        .child(
            button()
                .test_id("locale-zh")
                .on_press(move || {
                    set_ui_strings(UiStrings::new("关闭", "加载中", "请选择模型", |t| {
                        format!("关闭 {t}")
                    }));
                })
                .child("ZH"),
        )
        .child(
            button()
                .test_id("locale-en")
                .on_press(reset_ui_strings)
                .child("EN"),
        )
        .child(text(move || {
            format!(
                "Overlay:{}:{}|Value:{}|Changes:{}|Count:{}",
                overlay_open(),
                overlay_count(),
                selected.get().as_deref().unwrap_or("none"),
                changes.get().join(","),
                changes.get().len()
            )
        }))
}

#[test]
fn grouped_select_disambiguates_duplicate_titles_preserves_combobox_test_id_and_handles_cleared_and_disabled()
{
    let mut app = Headless::start(desktop_config::<GroupedSelectFixture>(false)).unwrap();
    app.wait_for("text:OpenAI › Default model").unwrap();

    // Trigger carries testID directly on the combobox (Windows UIA AutomationId invariant)
    let ax = app
        .screen()
        .accessibility(Some("id:model-select"))
        .unwrap()
        .expect("id:model-select must be in accessibility tree");
    assert_eq!(ax.role, Some(AccessibilityRole::Combobox));
    assert_eq!(ax.name, "Model");
    assert_eq!(ax.expanded, Some(false));
    assert!(!ax.disabled);
    assert!(app.screen().matches("id:model-select-chevron").unwrap());
    assert!(has_text_containing(
        &app,
        "Overlay:false:0|Value:openai:default|Changes:|Count:0"
    ));

    // Open popup -> single-owner overlay tracking increments once, 2 group headers appear
    app.press("id:model-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    assert!(has_text_containing(&app, "Overlay:true:1"));
    assert_eq!(
        app.screen()
            .accessibility(Some("id:model-select"))
            .unwrap()
            .unwrap()
            .expanded,
        Some(true)
    );
    assert_eq!(app.screen().count("role:header").unwrap(), 2);
    assert!(app.screen().matches("text:OpenAI").unwrap());
    assert!(app.screen().matches("text:Anthropic").unwrap());
    assert!(!app.screen().enabled("role:option[Legacy model]").unwrap());

    // Pressing disabled option does not change selection or close popup
    let _ = app.press("role:option[Legacy model]");
    assert!(app.screen().matches("role:listbox").unwrap());
    assert!(has_text_containing(&app, "Count:0"));

    // Navigate from openai:default -> openai:fast -> anthropic:default (same display title!)
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2)).unwrap();

    // Group-qualified label distinguishes Anthropic › Default model from OpenAI › Default model
    app.wait_for("text:Anthropic › Default model").unwrap();
    assert!(has_text_containing(
        &app,
        "Overlay:false:0|Value:anthropic:default|Changes:anthropic:default|Count:1"
    ));

    // Selecting the already-chosen option emits ZERO duplicate events
    app.press("id:model-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2)).unwrap();
    assert!(has_text_containing(&app, "Count:1"));

    // Clearing controlled value restores localized placeholder reactively
    app.press("id:clear-model").unwrap();
    app.wait_for("text:Select an option").unwrap();
    assert!(has_text_containing(&app, "Value:none"));

    app.press("id:locale-zh").unwrap();
    app.wait_for("text:请选择模型").unwrap();

    app.press("id:locale-en").unwrap();
    app.wait_for("text:Select an option").unwrap();
}

// ---------------------------------------------------------------------------
// 3. Controlled vs Uncontrolled Select, disabled, invalid + describedBy, size=sm
// ---------------------------------------------------------------------------

#[component]
fn SelectModesFixture() -> impl IntoElement {
    let ctrl_value = signal(None::<SharedString>);
    let ctrl_requests = signal(Vec::<String>::new());
    let free_changes = signal(Vec::<String>::new());
    let err_ref = element_ref();

    let colors = vec![
        SelectItem::new("r", "Red"),
        SelectItem::new("g", "Green"),
        SelectItem::new("b", "Blue"),
    ];

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            // Uncontrolled Select with default_value = "r"
            select()
                .trigger_test_id("free-select")
                .trigger_class("w-48")
                .accessibility_label("Color")
                .items(colors.clone())
                .default_value("r")
                .on_value_change(move |v: &Option<SharedString>| {
                    free_changes.update(|l| l.push(v.as_deref().unwrap_or("null").to_owned()));
                }),
        )
        .child(
            // Controlled Select that refuses to commit until button pressed (verifies controlled
            // mode never mutates internal picked state)
            select()
                .trigger_test_id("ctrl-select")
                .trigger_class("w-48")
                .size(SelectSize::Sm)
                .invalid(true)
                .accessibility_label("Strict color")
                .accessibility_described_by(err_ref)
                .placeholder("Pick one")
                .items(colors.clone())
                .value(move || SelectValue::Controlled(ctrl_value.get()))
                .on_value_change(move |v: &Option<SharedString>| {
                    ctrl_requests.update(|l| l.push(v.as_deref().unwrap_or("null").to_owned()));
                }),
        )
        .child(
            field_error()
                .test_id("select-err")
                .element_ref(&err_ref)
                .child("Color is required"),
        )
        .child(
            button()
                .test_id("commit-blue")
                .on_press(move || ctrl_value.set(Some(SharedString::from("b"))))
                .child("Commit Blue"),
        )
        .child(
            select()
                .trigger_test_id("disabled-select")
                .trigger_class("w-48")
                .accessibility_label("Locked")
                .disabled(true)
                .default_value("r")
                .items(colors),
        )
        .child(text(move || {
            format!(
                "Free:{}|CtrlReq:{}|Overlay:{}",
                free_changes.get().join(","),
                ctrl_requests.get().join(","),
                overlay_count()
            )
        }))
}

#[test]
fn select_controlled_uncontrolled_invalid_described_by_sm_size_and_disabled() {
    let mut app = Headless::start(desktop_config::<SelectModesFixture>(false)).unwrap();
    app.wait_for("id:free-select").unwrap();

    // Size comparison: Default (h-9 = 36 pt) vs Sm (h-8 = 32 pt)
    assert_eq!(height_of(&app, "id:free-select"), 36.0);
    assert_eq!(height_of(&app, "id:ctrl-select"), 32.0);

    // Invalid state & accessibility_described_by link on combobox
    assert!(
        app.screen()
            .accessibility_state("id:ctrl-select")
            .unwrap()
            .invalid
    );
    assert!(
        app.screen()
            .accessibility_described_by("id:ctrl-select")
            .unwrap()
            .is_some(),
        "invalid Select must link accessibility_described_by to error node"
    );

    // Uncontrolled Select starts on default_value "Red" and updates immediately when Green is picked
    assert!(app.screen().matches("id:free-select >> text:Red").unwrap());
    app.press("id:free-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.press("role:option[Green]").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2)).unwrap();
    app.wait_for("id:free-select >> text:Green").unwrap();
    assert!(has_text_containing(&app, "Free:g|CtrlReq:|Overlay:0"));

    // Controlled Select with value=Controlled(None) shows placeholder and refuses silent internal mutation
    assert!(app.screen().matches("id:ctrl-select >> text:Pick one").unwrap());
    app.press("id:ctrl-select").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.press("role:option[Blue]").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2)).unwrap();
    wait_text_containing(&mut app, "Free:g|CtrlReq:b|Overlay:0");
    // Still showing placeholder because owner has not committed yet
    assert!(app.screen().matches("id:ctrl-select >> text:Pick one").unwrap());

    // Owner commits "b" -> trigger updates to "Blue"
    app.press("id:commit-blue").unwrap();
    app.wait_for("id:ctrl-select >> text:Blue").unwrap();

    // Disabled Select reports disabled=true and does not open
    assert!(
        app.screen()
            .accessibility(Some("id:disabled-select"))
            .unwrap()
            .unwrap()
            .disabled
    );
    let _ = app.press("id:disabled-select");
    assert!(!app.screen().matches("role:listbox").unwrap());
    assert!(has_text_containing(&app, "Overlay:0"));
}

// ---------------------------------------------------------------------------
// 4. Select typeahead, Escape dismissal, focus preservation, theme switch & unmount overlay cleanup
// ---------------------------------------------------------------------------

#[component]
fn SelectKeyboardAndUnmountFixture() -> impl IntoElement {
    apply_design_theme(DesignStyle::Soft, &[]).unwrap();
    let mounted = signal(true);
    let value = signal(Some(SharedString::from("apple")));
    let changes = signal(Vec::<String>::new());
    let last_reason = signal(SharedString::from("none"));
    let items = vec![
        SelectItem::new("apple", "Apple"),
        SelectItem::new("banana", "Banana").disabled(true),
        SelectItem::new("blueberry", "Blueberry"),
        SelectItem::new("cherry", "Cherry"),
    ];

    on_key("f8", move |_| {
        mounted.set(false);
    });
    on_key("f9", move |_| {
        apply_design_theme(DesignStyle::Blueprint, &[]).unwrap();
    });
    on_key("f10", move |_| {
        reset_theme();
    });

    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(when(move || mounted.get(), move || {
            select()
                .trigger_test_id("kbd-select")
                .trigger_class("w-56")
                .accessibility_label("Fruit")
                .items(items.clone())
                .value(move || SelectValue::Controlled(value.get()))
                .on_value_change(move |v: &Option<SharedString>| {
                    value.set(v.clone());
                    changes.update(|l| l.push(v.as_deref().unwrap_or("null").to_owned()));
                })
                .on_open_change(move |ev: &SelectEvent| {
                    if let SelectEvent::OpenChange(open, reason) = ev {
                        last_reason.set(SharedString::from(format!("{open}:{reason:?}")));
                    }
                })
        }))
        .child(text(move || {
            format!(
                "Val:{}|Overlay:{}:{}|Reason:{}|Log:{}",
                value.get().as_deref().unwrap_or("none"),
                overlay_open(),
                overlay_count(),
                last_reason.get(),
                changes.get().join(",")
            )
        }))
}

#[test]
fn select_typeahead_escape_focus_return_theme_switch_and_unmount_overlay_cleanup() {
    let mut app =
        Headless::start(desktop_config::<SelectKeyboardAndUnmountFixture>(false)).unwrap();
    app.wait_for("id:kbd-select").unwrap();

    // Focus trigger via Tab, then use typeahead on closed trigger:
    // 'b' skips disabled "Banana" and picks "Blueberry" in one event!
    app.press_key("tab").unwrap();
    app.press_key("b").unwrap();
    app.wait_for("id:kbd-select >> text:Blueberry").unwrap();
    assert!(has_text_containing(
        &app,
        "Val:blueberry|Overlay:false:0|Reason:none|Log:blueberry"
    ));

    // Open with Down key, then dismiss with Escape -> overlay_count returns to 0 & reason is Cancel
    app.press_key("down").unwrap();
    app.wait_for("role:listbox").unwrap();
    assert!(has_text_containing(&app, "Overlay:true:1"));

    app.press_key("escape").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2)).unwrap();
    wait_text_containing(&mut app, "Overlay:false:0|Reason:false:Cancel");

    // Focus returned to trigger after Escape! Switch theme & color scheme, then press 'c' directly
    // without refocusing after the 1000ms typeahead reset window.
    app.press_key("f9").unwrap();
    app.set_environment("dark-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    app.set_environment("light-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Light;
    })
    .unwrap();
    app.press_key("f10").unwrap();
    assert!(app.screen().matches("id:kbd-select >> text:Blueberry").unwrap());

    app.wait(Duration::from_millis(1200)).unwrap();
    app.press_key("c").unwrap();
    app.wait_for("id:kbd-select >> text:Cherry").unwrap();
    assert!(has_text_containing(&app, "Log:blueberry,cherry"));

    // Open popup via Down, then unmount the Select parent while open -> overlay_count returns to 0!
    app.press_key("down").unwrap();
    app.wait_for("role:listbox").unwrap();
    assert!(has_text_containing(&app, "Overlay:true:1"));

    app.press_key("f8").unwrap();
    app.wait_for_gone("id:kbd-select", Duration::from_secs(2)).unwrap();
    wait_text_containing(&mut app, "Overlay:false:0");
    assert!(!app.screen().matches("role:listbox").unwrap());
}

// ---------------------------------------------------------------------------
// 5. Phone Select option row sizes (44 pt iOS / 48 dp Android / compact desktop)
// ---------------------------------------------------------------------------

#[component]
fn SelectRowHeightFixture() -> impl IntoElement {
    view()
        .app_class("flex-1 bg-background p-4")
        .child(
            select()
                .trigger_test_id("phone-select")
                .trigger_class("w-full")
                .accessibility_label("Plan")
                .default_value("pro")
                .items(vec![
                    SelectItem::new("free", "Free"),
                    SelectItem::new("pro", "Pro"),
                ]),
        )
}

#[test]
fn select_option_row_heights_honor_desktop_ios_44pt_and_android_48dp_targets() {
    // Desktop: compact < 44 pt (min-h-8 = 32 pt)
    {
        let mut app = Headless::start(desktop_config::<SelectRowHeightFixture>(false)).unwrap();
        app.wait_for("id:phone-select").unwrap();
        app.press("id:phone-select").unwrap();
        app.wait_for("role:option[Free]").unwrap();
        let row_h = height_of(&app, "role:option[Free]");
        assert!(
            (32.0..44.0).contains(&row_h),
            "desktop select option row should be compact (32..<44 pt), got {row_h}"
        );
    }

    // iOS phone: >= 44 pt (min-h-11)
    {
        let mut app = Headless::start(phone_config::<SelectRowHeightFixture>(Os::Ios)).unwrap();
        app.wait_for("id:phone-select").unwrap();
        app.press("id:phone-select").unwrap();
        app.wait_for("role:option[Free]").unwrap();
        let row_h = height_of(&app, "role:option[Free]");
        assert!(
            row_h >= 44.0,
            "iOS phone select option row must be >= 44 pt, got {row_h}"
        );
    }

    // Android phone: >= 48 dp (min-h-12)
    {
        let mut app = Headless::start(phone_config::<SelectRowHeightFixture>(Os::Android)).unwrap();
        app.wait_for("id:phone-select").unwrap();
        app.press("id:phone-select").unwrap();
        app.wait_for("role:option[Free]").unwrap();
        let row_h = height_of(&app, "role:option[Free]");
        assert!(
            row_h >= 48.0,
            "Android phone select option row must be >= 48 dp, got {row_h}"
        );
    }
}

#[component]
fn NarrowSelectFixture() -> impl IntoElement {
    view().app_class("flex-1 bg-background p-4").child(
        select()
            .trigger_test_id("narrow-select")
            .trigger_class("w-20")
            .accessibility_label("Permission")
            .default_value("allow")
            .items(vec![
                SelectItem::new("allow", "Allow"),
                SelectItem::new("ask", "Ask me each time it wants to run"),
            ]),
    )
}

/// `nsh/base` fits the desktop popup to its widest option, so a narrow trigger never clips one.
#[test]
fn select_popup_of_a_narrow_trigger_fits_its_widest_option() {
    let mut app = Headless::start(desktop_config::<NarrowSelectFixture>(false)).unwrap();
    app.wait_for("id:narrow-select").unwrap();
    app.press("id:narrow-select").unwrap();
    app.wait_for("role:option[Ask me each time it wants to run]")
        .unwrap();
    let trigger = width_of(&app, "id:narrow-select");
    let option = width_of(&app, "role:option[Ask me each time it wants to run]");
    assert!(
        option > trigger * 2.0,
        "option {option} should outgrow the {trigger} trigger"
    );
    assert_eq!(
        height_of(&app, "role:option[Ask me each time it wants to run]"),
        height_of(&app, "role:option[Allow]"),
        "the long option should stay on one line"
    );
}

// ---------------------------------------------------------------------------
// 6. Tabs: all 3 variants, pointer & keyboard nav, panel agreement, single delivery, theme/locale
// ---------------------------------------------------------------------------

#[component]
fn TabsFullFixture() -> impl IntoElement {
    apply_design_theme(DesignStyle::Soft, &[]).unwrap();
    let active = signal(SharedString::from("overview"));
    let changes = signal(Vec::<String>::new());
    let line_tab = signal(SharedString::from("code"));
    let chips_tab = signal(SharedString::from("all"));
    let ctrl_none_val = signal(None::<SharedString>);
    let ctrl_none_reqs = signal(Vec::<String>::new());
    let locale = signal("en");
    let first_ref = element_ref();

    on_key("f5", move |_| {
        apply_design_theme(DesignStyle::Blueprint, &[]).unwrap();
    });
    on_key("f6", move |_| {
        reset_theme();
    });
    on_key("f7", move |_| {
        let next = if locale.get_untracked() == "en" {
            "zh"
        } else {
            "en"
        };
        locale.set(next);
        if next == "zh" {
            set_ui_strings(UiStrings::new("关闭", "加载中", "请选择", |t| {
                format!("关闭 {t}")
            }));
        } else {
            reset_ui_strings();
        }
    });
    on_key("f4", move |_| {
        first_ref.focus();
    });

    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(
            // 1. Default segmented pill track variant (controlled)
            tabs()
                .test_id("tabs-default")
                .value(move || TabsValue::Controlled(Some(active.get())))
                .on_value_change(move |next: &SharedString| {
                    active.set(next.clone());
                    changes.update(|log| log.push(next.to_string()));
                })
                .child(
                    tabs_list()
                        .test_id("list-default")
                        .variant(TabsListVariant::Default)
                        .accessibility_label("Sections")
                        .child(
                            tabs_trigger()
                                .test_id("tab-overview")
                                .element_ref(&first_ref)
                                .value("overview")
                                .child(icon().test_id("tab-overview-icon").name("layers"))
                                .child(text(move || {
                                    if locale.get() == "zh" {
                                        "概览"
                                    } else {
                                        "Overview"
                                    }
                                })),
                        )
                        .child(
                            tabs_trigger()
                                .test_id("tab-locked")
                                .value("locked")
                                .disabled(true)
                                .child("Locked"),
                        )
                        .child(
                            tabs_trigger()
                                .test_id("tab-billing")
                                .value("billing")
                                .child("Billing"),
                        )
                        .child(
                            tabs_trigger()
                                .test_id("tab-security")
                                .value("security")
                                .child("Security"),
                        ),
                )
                .child(
                    tabs_content()
                        .test_id("panel-overview")
                        .app_class("flex-row gap-4")
                        .value("overview")
                        .child(text("Overview body"))
                        .child(text("Overview extra")),
                )
                .child(
                    tabs_content()
                        .test_id("panel-billing")
                        .value("billing")
                        .child(text("Billing body")),
                )
                .child(
                    tabs_content()
                        .test_id("panel-security")
                        .value("security")
                        .child(text("Security body")),
                ),
        )
        .child(
            // 2. Line variant (uncontrolled)
            tabs()
                .test_id("tabs-line")
                .default_value("code")
                .on_value_change(move |next: &SharedString| line_tab.set(next.clone()))
                .child(
                    tabs_list()
                        .test_id("list-line")
                        .variant(TabsListVariant::Line)
                        .accessibility_label("Line tabs")
                        .child(tabs_trigger().test_id("line-code").value("code").child("Code"))
                        .child(tabs_trigger().test_id("line-diff").value("diff").child("Diff")),
                )
                .child(
                    tabs_content()
                        .test_id("line-panel-code")
                        .value("code")
                        .child(text("Line code view")),
                )
                .child(
                    tabs_content()
                        .test_id("line-panel-diff")
                        .value("diff")
                        .child(text("Line diff view")),
                ),
        )
        .child(
            // 3. Chips variant (controlled)
            tabs()
                .test_id("tabs-chips")
                .value(move || TabsValue::Controlled(Some(chips_tab.get())))
                .on_value_change(move |next: &SharedString| chips_tab.set(next.clone()))
                .child(
                    tabs_list()
                        .test_id("list-chips")
                        .variant(TabsListVariant::Chips)
                        .accessibility_label("Filter chips")
                        .child(tabs_trigger().test_id("chip-all").value("all").child("All"))
                        .child(tabs_trigger().test_id("chip-open").value("open").child("Open")),
                ),
        )
        .child(
            // 4. Controlled Tabs starting at Controlled(None) (does not mutate until committed)
            tabs()
                .test_id("tabs-ctrl-none")
                .value(move || TabsValue::Controlled(ctrl_none_val.get()))
                .on_value_change(move |next: &SharedString| {
                    ctrl_none_reqs.update(|l| l.push(next.to_string()));
                })
                .child(
                    tabs_list()
                        .accessibility_label("Controlled empty")
                        .child(tabs_trigger().test_id("ctrl-none-a").value("a").child("Alpha")),
                ),
        )
        .child(text(move || {
            format!(
                "Active:{}|Count:{}|Log:{}|Line:{}|Chips:{}|CtrlNoneReq:{}|Loc:{}",
                active.get(),
                changes.get().len(),
                changes.get().join(","),
                line_tab.get(),
                chips_tab.get(),
                ctrl_none_reqs.get().join(","),
                locale.get()
            )
        }))
}

#[test]
fn tabs_variants_pointer_keyboard_panel_agreement_single_event_and_theme_locale_persistence() {
    let mut app = Headless::start(desktop_config::<TabsFullFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("text:Overview body").unwrap();

    // Variant geometry & roles
    let list_ax = app
        .screen()
        .accessibility(Some("id:list-default"))
        .unwrap()
        .unwrap();
    assert_eq!(list_ax.role, Some(AccessibilityRole::Tablist));
    assert_eq!(list_ax.name, "Sections");
    assert_eq!(
        app.screen()
            .accessibility_orientation("id:list-default")
            .unwrap(),
        Some(Axis::Horizontal)
    );
    assert_eq!(height_of(&app, "id:list-default"), 36.0);
    assert_eq!(height_of(&app, "id:list-line"), 36.0);
    assert_eq!(height_of(&app, "id:chip-all"), 32.0);

    // Initial selected tab and panel agree; child icon inherits active foreground color
    assert!(app.screen().selected("id:tab-overview").unwrap());
    assert!(!app.screen().selected("id:tab-billing").unwrap());
    assert!(!app.screen().enabled("id:tab-locked").unwrap());
    assert!(app.screen().matches("text:Overview body").unwrap());
    assert!(!app.screen().matches("text:Billing body").unwrap());
    assert!(!app.screen().matches("text:Security body").unwrap());
    assert!(app.screen().layout("id:tab-overview-icon").unwrap().is_some());
    let label_selected_color = app
        .screen()
        .span_style("id:tab-overview >> text:Overview")
        .unwrap()
        .color;

    // Pointer press switches tab and panel, emitting exactly one change event
    app.press("id:tab-billing").unwrap();
    app.wait_for("text:Billing body").unwrap();
    assert!(app.screen().selected("id:tab-billing").unwrap());
    assert!(!app.screen().selected("id:tab-overview").unwrap());
    assert!(!app.screen().matches("text:Overview body").unwrap());
    assert!(has_text_containing(&app, "Active:billing|Count:1|Log:billing"));

    // Tab label ink switched from text-foreground to text-muted-foreground reactively
    let label_unselected_color = app
        .screen()
        .span_style("id:tab-overview >> text:Overview")
        .unwrap()
        .color;
    assert_ne!(
        label_selected_color, label_unselected_color,
        "TabsTrigger label ink must switch reactively between selected and unselected states"
    );

    // Re-pressing already-selected tab does NOT fire a duplicate event
    app.press("id:tab-billing").unwrap();
    assert!(has_text_containing(&app, "Count:1"));

    // Pressing disabled tab does nothing
    let _ = app.press("id:tab-locked");
    assert!(app.screen().selected("id:tab-billing").unwrap());
    assert!(has_text_containing(&app, "Count:1"));

    // Keyboard navigation: focus tablist at active tab ("billing"), Right -> "security",
    // Right wraps -> "overview", Right skips disabled "locked" -> "billing", End -> "security", Home -> "overview"
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Security body").unwrap();
    assert!(app.screen().selected("id:tab-security").unwrap());
    assert!(has_text_containing(
        &app,
        "Active:security|Count:2|Log:billing,security"
    ));

    app.press_key("right").unwrap();
    app.wait_for("text:Overview body").unwrap();
    // Verify TabsContent round-trip (true -> false -> true) kept both children!
    assert!(app.screen().matches("text:Overview extra").unwrap());
    assert!(app.screen().selected("id:tab-overview").unwrap());
    assert!(has_text_containing(&app, "Count:3"));

    // Right from overview skips disabled "locked" and lands directly on "billing"
    app.press_key("right").unwrap();
    app.wait_for("text:Billing body").unwrap();
    assert!(app.screen().selected("id:tab-billing").unwrap());
    assert!(has_text_containing(&app, "Count:4"));

    app.press_key("end").unwrap();
    app.wait_for("text:Security body").unwrap();
    assert!(has_text_containing(&app, "Count:5"));

    app.press_key("home").unwrap();
    app.wait_for("text:Overview body").unwrap();
    assert!(has_text_containing(&app, "Count:6"));

    // ElementRef forwarding on TabsTrigger: calling first_ref.focus() + Right moves to billing
    app.press_key("f4").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Billing body").unwrap();
    assert!(has_text_containing(&app, "Count:7"));
    app.press_key("home").unwrap();
    app.wait_for("text:Overview body").unwrap();
    assert!(has_text_containing(&app, "Count:8"));

    // Uncontrolled Line variant & controlled Chips variant work independently
    assert!(app.screen().matches("text:Line code view").unwrap());
    app.press("id:line-diff").unwrap();
    app.wait_for("text:Line diff view").unwrap();
    assert!(!app.screen().matches("text:Line code view").unwrap());
    assert!(app.screen().selected("id:line-diff").unwrap());

    app.press("id:chip-open").unwrap();
    wait_text_containing(&mut app, "Chips:open");
    assert!(app.screen().selected("id:chip-open").unwrap());

    // Controlled Tabs with Controlled(None) requests change without mutating internal state
    assert!(!app.screen().selected("id:ctrl-none-a").unwrap());
    app.press("id:ctrl-none-a").unwrap();
    wait_text_containing(&mut app, "CtrlNoneReq:a");
    assert!(!app.screen().selected("id:ctrl-none-a").unwrap());

    // Live theme (Blueprint + dark + light + reset) & locale switch preserves selection & panel
    let before_bg = snap
        .lock()
        .unwrap()
        .style_for("list-default")
        .map(|s| s.background_color);
    app.press_key("f5").unwrap();
    app.set_environment("dark-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    let dark_bg = snap
        .lock()
        .unwrap()
        .style_for("list-default")
        .map(|s| s.background_color);
    assert_ne!(
        before_bg, dark_bg,
        "switching theme + color scheme must re-resolve TabsList track surface"
    );
    app.press_key("f7").unwrap();
    app.wait_for("text:概览").unwrap();
    // Selection and panels stayed intact across theme + dark + locale transitions!
    assert!(app.screen().selected("id:tab-overview").unwrap());
    assert!(app.screen().matches("text:Overview body").unwrap());
    assert!(app.screen().selected("id:line-diff").unwrap());
    assert!(app.screen().selected("id:chip-open").unwrap());
    assert!(has_text_containing(&app, "Count:8"));

    app.set_environment("light-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Light;
    })
    .unwrap();
    app.press_key("f6").unwrap();
    app.press_key("f7").unwrap();
    app.wait_for("text:Overview").unwrap();
    assert!(app.screen().selected("id:tab-overview").unwrap());
}

// ---------------------------------------------------------------------------
// 7. Pure-Rust host-element `.apply(...)` handoff (`tabs_style`, `tab_style`, `select_style`)
// ---------------------------------------------------------------------------

#[component]
fn HostStyleHandoffFixture() -> impl IntoElement {
    apply_design_theme(DesignStyle::Soft, &[]).unwrap();
    let active = signal(SharedString::from("1m"));
    let picked = signal(Some(SharedString::from("usd")));
    let host_list_ref = element_ref();

    let currencies = vec![
        SelectItem::new("usd", "USD"),
        SelectItem::new("eur", "EUR"),
    ];

    on_key("f9", move |_| {
        apply_design_theme(DesignStyle::Studio, &[]).unwrap();
    });
    on_key("f10", move |_| {
        reset_theme();
    });

    view()
        .app_class("flex-1 gap-4 bg-background p-6")
        .child(
            // Reference nsh-design TabsList for surface parity check
            tabs()
                .value(move || TabsValue::Controlled(Some(active.get())))
                .on_value_change(move |v: &SharedString| active.set(v.clone()))
                .child(
                    tabs_list()
                        .test_id("kit-tabs")
                        .variant(TabsListVariant::Default)
                        .accessibility_label("Kit timeframe")
                        .child(tabs_trigger().value("1m").child("1M"))
                        .child(tabs_trigger().value("1y").child("1Y")),
                ),
        )
        .child(
            // Host-owned `nsh_base::tabs()` + `nsh_base::tab()` styled directly via
            // `tabs_style().apply(...)` and `tab_style().apply(...)` — zero wrapper!
            tabs_style()
                .variant(TabsListVariant::Default)
                .apply(
                    nsh_base::tabs()
                        .test_id("host-tabs")
                        .element_ref(&host_list_ref)
                        .orientation(Axis::Horizontal)
                        .accessibility_label("Host timeframe"),
                )
                .child(
                    tab_style()
                        .variant(TabsListVariant::Default)
                        .apply(
                            nsh_base::tab()
                                .test_id("host-tab-1m")
                                .selected(move || active.get() == "1m")
                                .on_press(move |_: &()| active.set(SharedString::from("1m"))),
                        )
                        .child(text("1M").app_class(move || {
                            Some(SharedString::from(
                                tab_style().selected(active.get() == "1m").text_class(),
                            ))
                        })),
                )
                .child(
                    tab_style()
                        .variant(TabsListVariant::Default)
                        .apply(
                            nsh_base::tab()
                                .test_id("host-tab-1y")
                                .selected(move || active.get() == "1y")
                                .on_press(move |_: &()| active.set(SharedString::from("1y"))),
                        )
                        .child(text("1Y").app_class(move || {
                            Some(SharedString::from(
                                tab_style().selected(active.get() == "1y").text_class(),
                            ))
                        })),
                ),
        )
        .child(
            // Host-owned `nsh_base::select()` styled via `select_style().apply(...)` + `.apply_trigger(...)`
            select_style().size(SelectSize::Sm).apply(
                nsh_base::select()
                    .items(currencies)
                    .value(move || SelectValue::Controlled(picked.get()))
                    .accessibility_label("Currency")
                    .trigger(
                        select_style()
                            .size(SelectSize::Sm)
                            .apply_trigger(view().test_id("host-select"))
                            .child(text(move || {
                                picked.get().unwrap_or_else(|| SharedString::from("None"))
                            })),
                    )
                    .on_change(move |v: &Option<SharedString>| picked.set(v.clone())),
            ),
        )
        .child(text(move || {
            format!(
                "HostState:{}|Currency:{}",
                active.get(),
                picked.get().as_deref().unwrap_or("none")
            )
        }))
}

#[test]
fn pure_rust_tabs_style_tab_style_and_select_style_apply_directly_to_host_elements() {
    let mut app = Headless::start(desktop_config::<HostStyleHandoffFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:host-tabs").unwrap();

    // Host-owned elements retain their own roles, test_ids, and identical resolved surface styling
    let host_ax = app
        .screen()
        .accessibility(Some("id:host-tabs"))
        .unwrap()
        .unwrap();
    assert_eq!(host_ax.role, Some(AccessibilityRole::Tablist));
    assert_eq!(host_ax.name, "Host timeframe");

    let kit_bg = snap
        .lock()
        .unwrap()
        .style_for("kit-tabs")
        .map(|s| s.background_color);
    let host_bg = snap
        .lock()
        .unwrap()
        .style_for("host-tabs")
        .map(|s| s.background_color);
    assert!(kit_bg.is_some());
    assert_eq!(
        kit_bg, host_bg,
        "tabs_style().apply(nsh_base::tabs()) must produce the exact same track fill as TabsList"
    );

    // Host-owned tabs interact via pointer and arrow keys identically
    assert!(app.screen().selected("id:host-tab-1m").unwrap());
    app.press("id:host-tab-1y").unwrap();
    wait_text_containing(&mut app, "HostState:1y");
    assert!(app.screen().selected("id:host-tab-1y").unwrap());

    // Live theme switch updates host-owned tabs track surface while keeping selection
    app.press_key("f9").unwrap();
    let studio_kit_bg = snap
        .lock()
        .unwrap()
        .style_for("kit-tabs")
        .map(|s| s.background_color);
    let studio_host_bg = snap
        .lock()
        .unwrap()
        .style_for("host-tabs")
        .map(|s| s.background_color);
    assert_eq!(studio_kit_bg, studio_host_bg);
    assert!(app.screen().selected("id:host-tab-1y").unwrap());
    app.press_key("f10").unwrap();

    // Host-owned select styled with select_style().apply(...) + .apply_trigger(...)
    let sel_ax = app
        .screen()
        .accessibility(Some("id:host-select"))
        .unwrap()
        .unwrap();
    assert_eq!(sel_ax.role, Some(AccessibilityRole::Combobox));
    assert_eq!(height_of(&app, "id:host-select"), 32.0);
    app.press("id:host-select").unwrap();
    app.wait_for("role:option[EUR]").unwrap();
    app.press("role:option[EUR]").unwrap();
    wait_text_containing(&mut app, "Currency:eur");
}

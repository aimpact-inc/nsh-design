//! Headless Rust D2 Choices & Progress verification suite (`nsh-testing` with
//! `default-features = false`, ZERO QuickJS).
//!
//! Exercises `Checkbox`, `RadioGroup`, `RadioGroupItem`, `Switch`, `Progress`,
//! `ProgressSegments`, and `Meter`, including keyboard navigation, focus, single delivery of
//! changes, disabled & invalid states, `accessibility_described_by`, standalone checkbox hit area
//! (`touch_slop(16.0)`), labeled checkbox/radio compact desktop vs phone `44 pt` iOS / `48 dp`
//! Android targets, `control_defaults().radio_indicator` (`solid` vs `ring`), host `progress_color`
//! override, indeterminate progress + reduced motion, `ProgressSegments` filtering & `Meter`
//! clamping, and live brand / light-dark switch + `reset_theme()` preserving selection & focus.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_core::geometry::Axis;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{Checked, Keyframes, MountItem, NodeId};
use nsh_design::{
    CHECKBOX_INDICATOR_SIZE, ColorScheme, ControlDefaults, DesignStyle, DesignTokens,
    ProgressColor, ProgressSegment, ProgressSegmentVariant, ProgressSize, ProgressTone,
    RadioGroupValue, RadioIndicator, SWITCH_LG_HIT_SLOP, SwitchSize, Theme, apply_design_theme,
    apply_theme, badge, button, checkbox, checkbox_box_classes, checkbox_hit_slop_for,
    checkbox_indicator_classes, checkbox_style, clamp_progress, design_theme, icon, meter,
    meter_style, progress, progress_indicator_classes, progress_segments, progress_style,
    progress_track_classes, radio_disc_classes, radio_dot_classes, radio_group,
    radio_group_classes, radio_group_item, radio_group_style, radio_item_classes, radio_item_style,
    reset_control_defaults, reset_theme, resolve_progress_segments, set_control_defaults, switch,
    switch_hit_slop, switch_style, switch_thumb_classes, switch_track_classes, theme_to_tokens,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(dark: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(900.0));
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

fn hex_u32(color: u32) -> String {
    format!("#{color:08x}")
}

#[derive(Default)]
struct TreeSnapshot {
    id_by_node: HashMap<NodeId, String>,
    hit_slops: HashMap<NodeId, EdgeInsets>,
    children: HashMap<NodeId, Vec<NodeId>>,
    styles: HashMap<NodeId, nsh_core::ViewStyle>,
    frames: HashMap<NodeId, Bounds<Points>>,
    anim_bindings: HashMap<NodeId, usize>,
}

impl TreeSnapshot {
    fn node_for(&self, test_id: &str) -> Option<NodeId> {
        self.id_by_node
            .iter()
            .find_map(|(&node, id)| (id == test_id).then_some(node))
    }

    fn hit_slop_for(&self, test_id: &str) -> EdgeInsets {
        self.node_for(test_id)
            .and_then(|n| self.hit_slops.get(&n).copied())
            .unwrap_or_default()
    }

    fn child_nodes(&self, parent: NodeId) -> Vec<NodeId> {
        self.children.get(&parent).cloned().unwrap_or_default()
    }

    fn descendants(&self, root: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = self.child_nodes(root);
        while let Some(node) = stack.pop() {
            out.push(node);
            stack.extend(self.child_nodes(node));
        }
        out
    }

    fn apply_batch(&mut self, batch: &nsh_core::MountBatch) {
        for item in &batch.items {
            match item {
                MountItem::ViewProps { id, props } => {
                    if let Some(tid) = &props.test_id {
                        self.id_by_node.insert(*id, tid.to_string());
                    }
                    self.hit_slops.insert(*id, props.hit_slop);
                }
                MountItem::Insert {
                    parent,
                    child,
                    before,
                } => {
                    for list in self.children.values_mut() {
                        list.retain(|n| n != child);
                    }
                    let list = self.children.entry(*parent).or_default();
                    if let Some(target) = before
                        && let Some(idx) = list.iter().position(|n| n == target)
                    {
                        list.insert(idx, *child);
                    } else {
                        list.push(*child);
                    }
                }
                MountItem::Remove { id } | MountItem::Delete { id } => {
                    for list in self.children.values_mut() {
                        list.retain(|n| n != id);
                    }
                    self.children.remove(id);
                    self.anim_bindings.remove(id);
                }
                MountItem::ViewStyle { id, style } => {
                    self.styles.insert(*id, (**style).clone());
                }
                MountItem::Frame { id, frame } => {
                    self.frames.insert(*id, *frame);
                }
                MountItem::AnimationBindings { id, bindings } => {
                    self.anim_bindings.insert(*id, bindings.len());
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

// ---------------------------------------------------------------------------
// 1. Native module registration, flat web splitting & pure recipes
// ---------------------------------------------------------------------------

#[test]
fn native_module_registry_and_web_split_include_d2_choices_and_progress() {
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].specifier(), Some("nsh-design/native"));

    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must support per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let part_names: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Checkbox",
        "RadioGroup",
        "RadioGroupItem",
        "Switch",
        "Progress",
        "ProgressSegments",
        "Meter",
    ] {
        assert!(
            part_names.contains(&expected),
            "missing split part `{expected}` in {part_names:?}"
        );
    }

    // Pure recipe assertions
    assert_eq!(CHECKBOX_INDICATOR_SIZE, 16.0);
    assert_eq!(checkbox_hit_slop_for(true, Os::MacOs, false), None);
    assert_eq!(checkbox_hit_slop_for(false, Os::Ios, false), Some(14.0));
    assert_eq!(checkbox_hit_slop_for(false, Os::Android, false), Some(16.0));
    assert_eq!(checkbox_hit_slop_for(false, Os::Ios, true), None);
    assert_eq!(checkbox_hit_slop_for(false, Os::Android, true), None);
    assert!(checkbox_box_classes(true, "min-h-11").contains("min-h-11"));
    assert!(!checkbox_box_classes(false, "min-h-11").contains("min-h-11"));
    assert!(checkbox_indicator_classes(true).contains("border-destructive"));
    assert!(checkbox_indicator_classes(false).contains("border-input"));

    assert!(radio_group_classes(Some(Axis::Horizontal)).contains("flex-row flex-wrap"));
    assert!(!radio_group_classes(Some(Axis::Vertical)).contains("flex-row"));
    assert!(radio_item_classes("min-h-12").contains("min-h-12"));
    assert!(radio_disc_classes(true, RadioIndicator::Solid).contains("bg-primary"));
    assert!(!radio_disc_classes(true, RadioIndicator::Ring).contains("bg-primary"));
    assert!(radio_dot_classes(RadioIndicator::Solid).contains("size-1.5"));
    assert!(radio_dot_classes(RadioIndicator::Ring).contains("size-2"));

    assert_eq!(switch_hit_slop(SwitchSize::Default), EdgeInsets::default());
    assert_eq!(
        switch_hit_slop(SwitchSize::Lg),
        EdgeInsets::all(px(SWITCH_LG_HIT_SLOP))
    );
    assert!(switch_track_classes(SwitchSize::Default).contains("w-8"));
    assert!(switch_track_classes(SwitchSize::Lg).contains("w-11"));
    assert!(switch_thumb_classes(SwitchSize::Lg, "bg-white").contains("checked:translate-x-5"));
    assert!(switch_thumb_classes(SwitchSize::Default, "bg-white").contains("checked:translate-x-3.5"));

    assert!(
        progress_track_classes(ProgressSize::Sm, ProgressTone::Default, ProgressColor::Primary)
            .contains("h-1")
    );
    assert!(
        progress_track_classes(
            ProgressSize::Default,
            ProgressTone::Default,
            ProgressColor::Progress
        )
        .contains("bg-progress/20")
    );
    assert!(
        progress_indicator_classes(ProgressTone::Default, ProgressColor::Progress, false, false)
            .contains("bg-progress")
    );
    assert!(
        progress_indicator_classes(ProgressTone::Warning, ProgressColor::Progress, false, false)
            .contains("bg-warning")
    );
    assert!(
        progress_indicator_classes(ProgressTone::Default, ProgressColor::Primary, true, false)
            .contains("animate-pulse")
    );
    assert!(
        !progress_indicator_classes(ProgressTone::Default, ProgressColor::Primary, true, true)
            .contains("animate-pulse")
    );

    assert_eq!(clamp_progress(-5.0), 0.0);
    assert_eq!(clamp_progress(150.0), 100.0);
    assert_eq!(clamp_progress(f32::NAN), 0.0);
    assert_eq!(clamp_progress(f32::INFINITY), 0.0);
    assert_eq!(clamp_progress(f32::NEG_INFINITY), 0.0);
    assert_eq!(clamp_progress(42.5), 42.5);

    let segs = resolve_progress_segments(&[
        ProgressSegment::new(ProgressSegmentVariant::Success, 6.0),
        ProgressSegment::new(ProgressSegmentVariant::Danger, f64::NAN),
        ProgressSegment::new(ProgressSegmentVariant::Warning, 2.0),
        ProgressSegment::new(ProgressSegmentVariant::Danger, 0.0),
        ProgressSegment::new(ProgressSegmentVariant::Danger, -3.0),
        ProgressSegment::new(ProgressSegmentVariant::Danger, f64::INFINITY),
    ]);
    assert_eq!(segs.len(), 2);
    assert_eq!(segs[0].variant, ProgressSegmentVariant::Success);
    assert!((segs[0].fraction - 0.75).abs() < 1e-5);
    assert_eq!(segs[1].variant, ProgressSegmentVariant::Warning);
    assert!((segs[1].fraction - 0.25).abs() < 1e-5);
}

// ---------------------------------------------------------------------------
// 2. Checkbox: single delivery, indeterminate, disabled, invalid, described_by, ref focus
// ---------------------------------------------------------------------------

#[component]
fn CheckboxBehaviorFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let checked = signal(false);
    let changes = signal(0u32);
    let last = signal("none".to_owned());

    let ind_checked = signal(false);
    let ind_mixed = signal(true);
    let ind_changes = signal(0u32);

    let dis_changes = signal(0u32);
    let err_ref = element_ref();
    let focus_cb_ref = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            checkbox()
                .test_id("cb-main")
                .element_ref(&focus_cb_ref)
                .label("Accept terms")
                .checked(move || checked.get())
                .on_change(move |&next: &bool| {
                    checked.set(next);
                    changes.update(|n| *n += 1);
                    last.set(next.to_string());
                }),
        )
        .child(
            checkbox()
                .test_id("cb-ind")
                .label("Select all")
                .checked(move || ind_checked.get())
                .indeterminate(move || ind_mixed.get())
                .on_change(move |&next: &bool| {
                    ind_mixed.set(false);
                    ind_checked.set(next);
                    ind_changes.update(|n| *n += 1);
                }),
        )
        .child(
            checkbox()
                .test_id("cb-disabled")
                .label("Locked option")
                .checked(true)
                .disabled(true)
                .on_change(move |_: &bool| dis_changes.update(|n| *n += 1)),
        )
        .child(
            checkbox()
                .test_id("cb-invalid")
                .accessibility_label("Required consent")
                .invalid(true)
                .accessibility_described_by(err_ref),
        )
        .child(
            text("Consent is required")
                .test_id("cb-err")
                .element_ref(&err_ref),
        )
        .child(
            button()
                .test_id("focus-cb-btn")
                .on_press(move |_: &()| focus_cb_ref.focus())
                .child("Focus checkbox"),
        )
        .child(text(move || {
            format!(
                "CB:checked={},changes={},last={} IND:checked={},mixed={},changes={} DIS:{}",
                checked.get(),
                changes.get(),
                last.get(),
                ind_checked.get(),
                ind_mixed.get(),
                ind_changes.get(),
                dis_changes.get()
            )
        }))
}

#[test]
fn checkbox_toggle_single_delivery_indeterminate_disabled_invalid_and_ref_focus() {
    let mut app = Headless::start(desktop_config::<CheckboxBehaviorFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:cb-main").unwrap();

    // Initial states
    let main_ax = app.screen().accessibility(Some("id:cb-main")).unwrap().unwrap();
    assert_eq!(main_ax.role, Some(AccessibilityRole::Checkbox));
    assert_eq!(main_ax.label.as_deref(), Some("Accept terms"));
    assert_eq!(main_ax.checked, Some(Checked::False));

    // Press toggles once (single delivery)
    app.press("id:cb-main").unwrap();
    app.wait_for("text:CB:checked=true,changes=1,last=true IND:checked=false,mixed=true,changes=0 DIS:0")
        .unwrap();
    assert_eq!(
        app.screen().accessibility(Some("id:cb-main")).unwrap().unwrap().checked,
        Some(Checked::True)
    );

    // Focus via ElementRef and toggle back off with Space
    app.press("id:focus-cb-btn").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("text:CB:checked=false,changes=2,last=false IND:checked=false,mixed=true,changes=0 DIS:0")
        .unwrap();

    // Indeterminate reports Checked::Mixed and requests true once on activation
    let ind_ax = app.screen().accessibility(Some("id:cb-ind")).unwrap().unwrap();
    assert_eq!(ind_ax.checked, Some(Checked::Mixed));
    app.press("id:cb-ind").unwrap();
    app.wait_for("text:CB:checked=false,changes=2,last=false IND:checked=true,mixed=false,changes=1 DIS:0")
        .unwrap();
    assert_eq!(
        app.screen().accessibility(Some("id:cb-ind")).unwrap().unwrap().checked,
        Some(Checked::True)
    );

    // Disabled checkbox suppresses clicks and reports disabled=true
    let dis_ax = app.screen().accessibility(Some("id:cb-disabled")).unwrap().unwrap();
    assert!(dis_ax.disabled);
    assert_eq!(dis_ax.checked, Some(Checked::True));
    let _ = app.press("id:cb-disabled");
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("CB:checked=false,changes=2,last=false IND:checked=true,mixed=false,changes=1 DIS:0"));

    // Invalid standalone checkbox sets invalid=true, described_by target, and border-destructive
    let inv_state = app.screen().accessibility_state("id:cb-invalid").unwrap();
    assert!(inv_state.invalid);
    let err_node = snap.lock().unwrap().node_for("cb-err").unwrap();
    assert_eq!(
        app.screen().accessibility_described_by("id:cb-invalid").unwrap(),
        Some(err_node)
    );
    let inv_ax = app.screen().accessibility(Some("id:cb-invalid")).unwrap().unwrap();
    assert_eq!(inv_ax.label.as_deref(), Some("Required consent"));

    // Verify invalid indicator border uses Soft light destructive color (different from normal input border)
    let resolved = design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>())
        .resolve(ColorScheme::Light);
    let expected_destructive = format!(
        "{}ff",
        resolved.get("destructive").and_then(|v| v.as_str()).unwrap()
    );
    let guard = snap.lock().unwrap();
    let inv_root = guard.node_for("cb-invalid").unwrap();
    let inv_indicator = guard.child_nodes(inv_root)[0];
    let inv_border = guard.styles[&inv_indicator].borders.colors[0].0;
    assert_eq!(hex_u32(inv_border), expected_destructive);
}

// ---------------------------------------------------------------------------
// 3. Standalone checkbox hit area (touch_slop(16.0)) & labeled touch rows across platforms
// ---------------------------------------------------------------------------

#[component]
fn TouchTargetsFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    view()
        .app_class("flex-1 gap-3 bg-background p-6")
        .child(
            checkbox()
                .test_id("cb-standalone")
                .accessibility_label("Standalone"),
        )
        .child(checkbox().test_id("cb-labeled").label("Remember me"))
        .child(
            radio_group()
                .accessibility_label("Plan")
                .value("free")
                .child(radio_group_item().item_test_id("rd-free").value("free").label("Free")),
        )
}

#[test]
fn checkbox_standalone_hit_slop_and_labeled_touch_rows_across_platforms() {
    for (name, config, expected_slop, min_row_height) in [
        (
            "desktop",
            desktop_config::<TouchTargetsFixture>(false),
            EdgeInsets::default(),
            0.0f32,
        ),
        (
            "ios",
            phone_config::<TouchTargetsFixture>(Os::Ios),
            EdgeInsets::all(px(14.0)),
            44.0f32,
        ),
        (
            "android",
            phone_config::<TouchTargetsFixture>(Os::Android),
            EdgeInsets::all(px(16.0)),
            48.0f32,
        ),
    ] {
        let mut app = Headless::start(config).unwrap();
        let snap = attach_snapshot(&mut app);
        app.wait_for("id:rd-free").unwrap();

        let slops = snap.lock().unwrap();
        assert_eq!(
            slops.hit_slop_for("cb-standalone"),
            expected_slop,
            "{name}: standalone checkbox hit_slop mismatch"
        );
        assert_eq!(
            slops.hit_slop_for("cb-labeled"),
            EdgeInsets::default(),
            "{name}: labeled checkbox must not carry standalone hit_slop"
        );
        drop(slops);

        let cb_h = app.screen().layout("id:cb-labeled").unwrap().unwrap().bounds.size.height.0;
        let rd_h = app.screen().layout("id:rd-free").unwrap().unwrap().bounds.size.height.0;
        if min_row_height > 0.0 {
            assert!(
                cb_h >= min_row_height,
                "{name}: labeled checkbox height {cb_h} < {min_row_height}"
            );
            assert!(
                rd_h >= min_row_height,
                "{name}: radio item height {rd_h} < {min_row_height}"
            );
        } else {
            assert!(cb_h < 44.0, "desktop labeled checkbox should stay compact, got {cb_h}");
            assert!(rd_h < 44.0, "desktop radio item should stay compact, got {rd_h}");
        }
    }
}

// ---------------------------------------------------------------------------
// 4. RadioGroup & RadioGroupItem: controlled/uncontrolled, arrows, slots, hidden disc/dot, indicator defaults
// ---------------------------------------------------------------------------

#[component]
fn RadioGroupFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let controlled = signal(Some(SharedString::from("free")));
    let ctrl_changes = signal(0u32);
    let unctrl_changes = signal(0u32);
    let unctrl_last = signal(String::from("starter"));
    let group_desc = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("set-ring")
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                radio_indicator: Some(RadioIndicator::Ring),
                                ..ControlDefaults::default()
                            });
                        })
                        .child("Ring"),
                )
                .child(
                    button()
                        .test_id("reset-ring")
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Solid"),
                ),
        )
        .child(
            text("Choose a billing plan")
                .test_id("plan-help")
                .element_ref(&group_desc),
        )
        .child(
            radio_group()
                .test_id("plan-group")
                .accessibility_label("Plan")
                .accessibility_described_by(group_desc)
                .axis(Axis::Vertical)
                .value(move || controlled.get())
                .on_value_change(move |val: &SharedString| {
                    controlled.set(Some(val.clone()));
                    ctrl_changes.update(|n| *n += 1);
                })
                .child(
                    radio_group_item()
                        .item_test_id("opt-free")
                        .value("free")
                        .label("Free")
                        .description("Personal projects")
                        .leading(icon().test_id("free-icon").name("sparkles"))
                        .child(badge().badge_test_id("free-badge").child("Current")),
                )
                .child(
                    radio_group_item()
                        .item_test_id("opt-pro")
                        .value("pro")
                        .label("Pro")
                        .description("Teams and automation"),
                )
                .child(
                    radio_group_item()
                        .item_test_id("opt-disabled")
                        .value("legacy")
                        .label("Legacy")
                        .disabled(true),
                )
                .child(
                    radio_group_item()
                        .item_test_id("opt-ent")
                        .value("enterprise")
                        .label("Enterprise"),
                ),
        )
        .child(
            radio_group()
                .test_id("uncontrolled-group")
                .accessibility_label("Channel")
                .axis(Axis::Horizontal)
                .default_value("starter")
                .on_value_change(move |val: &SharedString| {
                    unctrl_last.set(val.to_string());
                    unctrl_changes.update(|n| *n += 1);
                })
                .child(
                    radio_group_item()
                        .item_test_id("ch-starter")
                        .value("starter")
                        .label("Starter"),
                )
                .child(
                    radio_group_item()
                        .item_test_id("ch-beta")
                        .value("beta")
                        .label("Beta"),
                ),
        )
        .child(text(move || {
            format!(
                "CTRL:{}({}) UNCTRL:{}({})",
                controlled.get().as_deref().unwrap_or("none"),
                ctrl_changes.get(),
                unctrl_last.get(),
                unctrl_changes.get()
            )
        }))
}

#[test]
fn radio_group_controlled_uncontrolled_keyboard_arrows_slots_hidden_disc_and_indicator_defaults() {
    let mut app = Headless::start(desktop_config::<RadioGroupFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:opt-free").unwrap();

    // Accessibility group, orientation, described_by propagation, leading/description/children
    assert_eq!(app.screen().count("role:radiogroup[Plan]"), Ok(1));
    assert_eq!(
        app.screen().accessibility_orientation("id:plan-group"),
        Ok(Some(Axis::Vertical))
    );
    assert_eq!(
        app.screen().accessibility_orientation("id:uncontrolled-group"),
        Ok(Some(Axis::Horizontal))
    );
    let help_node = snap.lock().unwrap().node_for("plan-help").unwrap();
    assert_eq!(
        app.screen().accessibility_described_by("id:opt-free").unwrap(),
        Some(help_node)
    );
    assert!(app.shows("Personal projects"));
    assert!(app.shows("Current"));
    assert!(app.screen().layout("id:free-icon").unwrap().is_some());

    // <testID>-disc and <testID>-dot exist in layout AND are hidden from screen readers!
    assert!(app.screen().layout("id:opt-free-disc").unwrap().is_some());
    assert!(app.screen().layout("id:opt-free-dot").unwrap().is_some());
    assert_eq!(app.screen().accessibility(Some("id:opt-free-disc")).unwrap(), None);
    assert_eq!(app.screen().accessibility(Some("id:opt-free-dot")).unwrap(), None);
    // Unchecked option has disc but no dot
    assert!(app.screen().layout("id:opt-pro-disc").unwrap().is_some());
    assert_eq!(app.screen().layout("id:opt-pro-dot").unwrap(), None);

    // Default controlDefaults().radioIndicator is "solid": dot is size-1.5 (6 pt) and disc is filled with primary
    let dot_solid = app.screen().layout("id:opt-free-dot").unwrap().unwrap().bounds;
    assert_eq!(dot_solid.size.width.0, 6.0);
    assert_eq!(dot_solid.size.height.0, 6.0);
    let disc_solid_bg = app
        .screen()
        .view_style("id:opt-free-disc")
        .unwrap()
        .unwrap()
        .background_color;
    assert!(disc_solid_bg.is_some(), "solid indicator disc must be filled with primary");

    // Live switch to RadioIndicator::Ring updates dot to size-2 (8 pt) and clears solid primary fill
    app.press("id:set-ring").unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    let dot_ring = app.screen().layout("id:opt-free-dot").unwrap().unwrap().bounds;
    assert_eq!(dot_ring.size.width.0, 8.0);
    assert_eq!(dot_ring.size.height.0, 8.0);
    let disc_ring_bg = app
        .screen()
        .view_style("id:opt-free-disc")
        .unwrap()
        .unwrap()
        .background_color;
    assert_ne!(disc_ring_bg, disc_solid_bg);

    app.press("id:reset-ring").unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    assert_eq!(
        app.screen().layout("id:opt-free-dot").unwrap().unwrap().bounds.size.width.0,
        6.0
    );

    // Pressing already-checked option emits NOTHING (single delivery)
    app.press("id:opt-free").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("CTRL:free(0) UNCTRL:starter(0)"));

    // Keyboard navigation: focus plan-group via Tab past the 2 top buttons, then arrow Down:
    // Free -> Pro -> (skips Legacy disabled!) -> Enterprise -> wraps to Free
    // Start fresh focus cleanly by clicking opt-pro first (single delivery = 1)
    app.press("id:opt-pro").unwrap();
    app.wait_for("text:CTRL:pro(1) UNCTRL:starter(0)").unwrap();
    assert_eq!(
        app.screen().accessibility(Some("id:opt-pro")).unwrap().unwrap().checked,
        Some(Checked::True)
    );
    assert!(app.screen().layout("id:opt-pro-dot").unwrap().is_some());
    assert_eq!(app.screen().layout("id:opt-free-dot").unwrap(), None);

    // Tab to the vertical radio group (skipping top 2 buttons via 3 tabs? Let's test via a dedicated focused fixture below for exact arrow checks!)
    // Also verify uncontrolled RadioGroup updates internally AND emits on_value_change once!
    assert_eq!(
        app.screen().accessibility(Some("id:ch-starter")).unwrap().unwrap().checked,
        Some(Checked::True)
    );
    app.press("id:ch-beta").unwrap();
    app.wait_for("text:CTRL:pro(1) UNCTRL:beta(1)").unwrap();
    assert_eq!(
        app.screen().accessibility(Some("id:ch-beta")).unwrap().unwrap().checked,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility(Some("id:ch-starter")).unwrap().unwrap().checked,
        Some(Checked::False)
    );
    // Re-pressing already selected uncontrolled item emits nothing
    app.press("id:ch-beta").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("CTRL:pro(1) UNCTRL:beta(1)"));
}

#[component]
fn RadioKeyboardFixture() -> impl IntoElement {
    let choice = signal(RadioGroupValue::Controlled(None));
    let changes = signal(0u32);

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            radio_group()
                .test_id("kbd-group")
                .accessibility_label("Tier")
                .axis(Axis::Vertical)
                .value(move || choice.get())
                .on_value_change(move |val: &SharedString| {
                    choice.set(RadioGroupValue::Controlled(Some(val.clone())));
                    changes.update(|n| *n += 1);
                })
                .child(radio_group_item().item_test_id("k-a").value("a").label("Alpha"))
                .child(
                    radio_group_item()
                        .item_test_id("k-b")
                        .value("b")
                        .label("Beta")
                        .disabled(true),
                )
                .child(radio_group_item().item_test_id("k-c").value("c").label("Gamma")),
        )
        .child(text(move || {
            let label = match choice.get() {
                RadioGroupValue::Controlled(Some(v)) => v.to_string(),
                _ => "none".to_owned(),
            };
            format!("KBD:{label}:{}", changes.get())
        }))
}

#[test]
fn radio_group_keyboard_roving_skips_disabled_and_wraps() {
    let mut app = Headless::start(desktop_config::<RadioKeyboardFixture>(false)).unwrap();
    app.wait_for("id:k-a").unwrap();

    // Tab enters at first enabled item (Alpha), Space selects it
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("text:KBD:a:1").unwrap();

    // Down skips disabled Beta -> lands on Gamma
    app.press_key("down").unwrap();
    app.wait_for("text:KBD:c:2").unwrap();

    // Down wraps around -> Alpha
    app.press_key("down").unwrap();
    app.wait_for("text:KBD:a:3").unwrap();

    // Up wraps back -> Gamma
    app.press_key("up").unwrap();
    app.wait_for("text:KBD:c:4").unwrap();
}

// ---------------------------------------------------------------------------
// 5. Switch: default (32×18) & lg (44×24, hit_slop 8, switch-thumb token), disabled, keyboard, reduced motion
// ---------------------------------------------------------------------------

#[component]
fn SwitchFixture() -> impl IntoElement {
    let custom_thumb = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("switch-thumb", "#f59e0b")
            .with_dark("switch-thumb", "#fde68a")],
    );
    let _ = apply_theme(&custom_thumb);

    let on_default = signal(false);
    let default_changes = signal(0u32);
    let on_lg = signal(true);
    let lg_changes = signal(0u32);
    let dis_changes = signal(0u32);
    let sw_ref = element_ref();

    view()
        .app_class("flex-1 gap-4 bg-background p-4")
        .child(
            switch()
                .test_id("sw-default")
                .element_ref(&sw_ref)
                .label("Auto sync")
                .checked(move || on_default.get())
                .on_change(move |&next: &bool| {
                    on_default.set(next);
                    default_changes.update(|n| *n += 1);
                }),
        )
        .child(
            switch()
                .test_id("sw-lg")
                .size(SwitchSize::Lg)
                .accessibility_label("Large toggle")
                .accessibility_hint("Enables roomy mode")
                .checked(move || on_lg.get())
                .on_change(move |&next: &bool| {
                    on_lg.set(next);
                    lg_changes.update(|n| *n += 1);
                }),
        )
        .child(
            switch()
                .test_id("sw-disabled")
                .label("Disabled switch")
                .disabled(true)
                .on_change(move |_: &bool| dis_changes.update(|n| *n += 1)),
        )
        .child(
            button()
                .test_id("focus-sw")
                .on_press(move |_: &()| sw_ref.focus())
                .child("Focus switch"),
        )
        .child(text(move || {
            format!(
                "SW:d={}({}) lg={}({}) dis={}",
                on_default.get(),
                default_changes.get(),
                on_lg.get(),
                lg_changes.get(),
                dis_changes.get()
            )
        }))
}

#[test]
fn switch_default_and_lg_sizes_hit_slop_thumb_token_disabled_keyboard_and_reduced_motion() {
    let mut app = Headless::start(desktop_config::<SwitchFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:sw-default").unwrap();

    // Hit slop & track geometry + custom switch-thumb token color
    {
        let guard = snap.lock().unwrap();
        assert_eq!(guard.hit_slop_for("sw-default"), EdgeInsets::default());
        assert_eq!(guard.hit_slop_for("sw-lg"), EdgeInsets::all(px(8.0)));

        let def_root = guard.node_for("sw-default").unwrap();
        let def_track = guard.child_nodes(def_root)[0];
        let def_frame = guard.frames[&def_track];
        assert_eq!(def_frame.size.width.0, 32.0);
        assert_eq!(def_frame.size.height.0, 18.0);

        let lg_root = guard.node_for("sw-lg").unwrap();
        let lg_track = guard.child_nodes(lg_root)[0];
        let lg_frame = guard.frames[&lg_track];
        assert_eq!(lg_frame.size.width.0, 44.0);
        assert_eq!(lg_frame.size.height.0, 24.0);

        let lg_thumb = guard.child_nodes(lg_track)[0];
        let lg_thumb_bg = guard.styles[&lg_thumb].background_color.0;
        assert_eq!(hex_u32(lg_thumb_bg), "#f59e0bff");
    }

    // Accessibility role & labels
    let sw_ax = app.screen().accessibility(Some("id:sw-default")).unwrap().unwrap();
    assert_eq!(sw_ax.role, Some(AccessibilityRole::Switch));
    assert_eq!(sw_ax.label.as_deref(), Some("Auto sync"));
    assert_eq!(sw_ax.checked, Some(Checked::False));

    // Press toggles once (single delivery)
    app.press("id:sw-default").unwrap();
    app.wait_for("text:SW:d=true(1) lg=true(0) dis=0").unwrap();

    // Focus via ElementRef and toggle off with Space under reduced motion
    app.set_environment("reduce-motion", |env| env.reduce_motion = true)
        .unwrap();
    app.press("id:focus-sw").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("text:SW:d=false(2) lg=true(0) dis=0").unwrap();

    // Large switch toggles cleanly
    app.press("id:sw-lg").unwrap();
    app.wait_for("text:SW:d=false(2) lg=false(1) dis=0").unwrap();

    // Disabled switch ignores presses
    assert!(app.screen().accessibility(Some("id:sw-disabled")).unwrap().unwrap().disabled);
    let _ = app.press("id:sw-disabled");
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(app.shows("SW:d=false(2) lg=false(1) dis=0"));
}

// ---------------------------------------------------------------------------
// 6. Progress, ProgressSegments & Meter
// ---------------------------------------------------------------------------

#[component]
fn ProgressFixture() -> impl IntoElement {
    let custom = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("progress", "#0ea5e9")
            .with_dark("progress", "#38bdf8")],
    );
    let _ = apply_theme(&custom);

    let pct = signal(Some(60.0f32));
    let empty_segs = signal(false);
    let meter_val = signal(123.0f32);

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("use-progress-color")
                        .on_press(|_: &()| {
                            set_control_defaults(ControlDefaults {
                                progress_color: Some(ProgressColor::Progress),
                                ..ControlDefaults::default()
                            });
                        })
                        .child("Progress color"),
                )
                .child(
                    button()
                        .test_id("reset-progress-color")
                        .on_press(|_: &()| reset_control_defaults())
                        .child("Primary color"),
                )
                .child(
                    button()
                        .test_id("clear-segs")
                        .on_press(move |_: &()| empty_segs.set(true))
                        .child("Clear segments"),
                )
                .child(
                    button()
                        .test_id("meter-neg")
                        .on_press(move |_: &()| meter_val.set(-15.0))
                        .child("Meter negative"),
                )
                .child(
                    button()
                        .test_id("meter-nan")
                        .on_press(move |_: &()| meter_val.set(f32::NAN))
                        .child("Meter NaN"),
                )
                .child(
                    button()
                        .test_id("meter-half")
                        .on_press(move |_: &()| meter_val.set(50.0))
                        .child("Meter half"),
                )
                .child(
                    button()
                        .test_id("make-indeterminate")
                        .on_press(move |_: &()| pct.set(None))
                        .child("Indeterminate"),
                ),
        )
        .child(
            view()
                .app_class("w-[200px] gap-3")
                .child(
                    progress()
                        .test_id("prog-main")
                        .label("Upload")
                        .value(move || pct.get())
                        .value_text(move || match pct.get() {
                            Some(v) => format!("{}%", v as u32),
                            None => "Working…".to_owned(),
                        }),
                )
                .child(
                    progress()
                        .test_id("prog-sm-warn")
                        .accessibility_label("Quota")
                        .size(ProgressSize::Sm)
                        .tone(ProgressTone::Warning)
                        .value(85.0)
                        .value_text("85% near limit"),
                )
                .child(
                    progress()
                        .test_id("prog-ind")
                        .accessibility_label("Syncing")
                        .value_text("Syncing"),
                )
                .child(progress_segments().segments_test_id("runs").segments(move || {
                    if empty_segs.get() {
                        vec![
                            ProgressSegment::new(ProgressSegmentVariant::Success, 0.0),
                            ProgressSegment::new(ProgressSegmentVariant::Danger, f64::NAN),
                            ProgressSegment::new(ProgressSegmentVariant::Warning, -3.0),
                            ProgressSegment::new(ProgressSegmentVariant::Danger, f64::NEG_INFINITY),
                        ]
                    } else {
                        vec![
                            ProgressSegment::new(ProgressSegmentVariant::Success, 6.0),
                            ProgressSegment::new(ProgressSegmentVariant::Danger, f64::NAN),
                            ProgressSegment::new(ProgressSegmentVariant::Warning, 2.0),
                            ProgressSegment::new(ProgressSegmentVariant::Danger, f64::INFINITY),
                        ]
                    }
                }))
                .child(
                    meter()
                        .test_id("cap-meter")
                        .label("Capacity")
                        .value(move || meter_val.get()),
                ),
        )
}

#[test]
fn progress_accessibility_host_color_indeterminate_reduced_motion_segments_and_meter() {
    let mut app = Headless::start(desktop_config::<ProgressFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:prog-main").unwrap();

    // Outer Progress preserves role=progressbar, label, and AccessibilityValue.text = valueText,
    // while inner nsh_base::progress() is hidden from screen readers.
    let prog_ax = app.screen().accessibility(Some("id:prog-main")).unwrap().unwrap();
    assert_eq!(prog_ax.role, Some(AccessibilityRole::Progressbar));
    assert_eq!(prog_ax.label.as_deref(), Some("Upload"));
    assert_eq!(prog_ax.value.as_deref(), Some("60%"));
    assert!(
        prog_ax.children.iter().all(|c| c.role != Some(AccessibilityRole::Progressbar)),
        "inner nsh_base::progress() must stay hidden from screen readers"
    );

    let warn_ax = app.screen().accessibility(Some("id:prog-sm-warn")).unwrap().unwrap();
    assert_eq!(warn_ax.role, Some(AccessibilityRole::Progressbar));
    assert_eq!(warn_ax.label.as_deref(), Some("Quota"));
    assert_eq!(warn_ax.value.as_deref(), Some("85% near limit"));

    // Verify default (8 pt) vs sm (4 pt) track height, primary fill, and host progressColor override
    let resolved = design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>())
        .resolve(ColorScheme::Light);
    let expected_primary = format!(
        "{}ff",
        resolved.get("primary").and_then(|v| v.as_str()).unwrap()
    );
    let expected_warning = format!(
        "{}ff",
        resolved.get("warning").and_then(|v| v.as_str()).unwrap()
    );

    let indicator_of_progress = |guard: &TreeSnapshot, root_tid: &str| -> (NodeId, NodeId) {
        // outer View -> hidden View -> BaseProgress View -> track View -> indicator View
        let outer = guard.node_for(root_tid).unwrap();
        let hidden = guard.child_nodes(outer)[0];
        let base_root = guard.child_nodes(hidden)[0];
        let track = guard.child_nodes(base_root)[0];
        let indicator = guard.child_nodes(track)[0];
        (track, indicator)
    };

    {
        let guard = snap.lock().unwrap();
        let (track, ind) = indicator_of_progress(&guard, "prog-main");
        assert_eq!(guard.frames[&track].size.height.0, 8.0);
        assert_eq!(guard.frames[&ind].size.width.0, 120.0); // 60% of 200 pt
        assert_eq!(hex_u32(guard.styles[&ind].background_color.0), expected_primary);

        let (sm_track, sm_ind) = indicator_of_progress(&guard, "prog-sm-warn");
        assert_eq!(guard.frames[&sm_track].size.height.0, 4.0);
        assert_eq!(hex_u32(guard.styles[&sm_ind].background_color.0), expected_warning);

        // Indeterminate progress indicator is 1/3 width and animated when reduce_motion == false
        let (_ind_track, ind_bar) = indicator_of_progress(&guard, "prog-ind");
        assert!((guard.frames[&ind_bar].size.width.0 - (200.0 / 3.0)).abs() < 1.0);
        assert_eq!(
            guard.styles[&ind_bar]
                .animation
                .as_ref()
                .map(|a| a.keyframes),
            Some(Keyframes::Pulse),
            "indeterminate progress should pulse under normal motion"
        );
    }

    // Host override progressColor = "progress" updates mounted Progress indicator fill live!
    app.press("id:use-progress-color").unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    {
        let guard = snap.lock().unwrap();
        let (_, ind) = indicator_of_progress(&guard, "prog-main");
        assert_eq!(hex_u32(guard.styles[&ind].background_color.0), "#0ea5e9ff");
        // Warning tone keeps warning color even when progressColor == "progress"
        let (_, sm_ind) = indicator_of_progress(&guard, "prog-sm-warn");
        assert_eq!(hex_u32(guard.styles[&sm_ind].background_color.0), expected_warning);
    }

    // Resetting control defaults restores primary fill
    app.press("id:reset-progress-color").unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    {
        let guard = snap.lock().unwrap();
        let (_, ind) = indicator_of_progress(&guard, "prog-main");
        assert_eq!(hex_u32(guard.styles[&ind].background_color.0), expected_primary);
    }

    // Enabling reduced motion disables the indeterminate pulse animation
    app.set_environment("enable-reduce-motion", |env| env.reduce_motion = true)
        .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    {
        let guard = snap.lock().unwrap();
        let (_, ind_bar) = indicator_of_progress(&guard, "prog-ind");
        assert_eq!(
            guard.styles[&ind_bar].animation,
            None,
            "indeterminate progress must disable pulse animation under reduce_motion()"
        );
    }

    // ProgressSegments skips NaN/Infinity/<=0 and updates to an empty rail cleanly
    assert_eq!(app.screen().accessibility(Some("id:runs")).unwrap(), None);
    assert_eq!(
        app.screen().layout("id:runs-success").unwrap().unwrap().bounds.size.width.0,
        150.0
    );
    assert_eq!(
        app.screen().layout("id:runs-warning").unwrap().unwrap().bounds.size.width.0,
        50.0
    );
    assert_eq!(app.screen().layout("id:runs-danger").unwrap(), None);

    app.press("id:clear-segs").unwrap();
    app.wait_for_gone("id:runs-success", Duration::from_secs(2)).unwrap();
    assert_eq!(app.screen().layout("id:runs-warning").unwrap(), None);
    assert!(app.screen().layout("id:runs").unwrap().is_some());

    // Meter accessibility & clamping (> 100 -> 100%, < 0 -> 0%, NaN -> 0%, 50 -> 50%)
    let meter_ax = app.screen().accessibility(Some("id:cap-meter")).unwrap().unwrap();
    assert_eq!(meter_ax.role, Some(AccessibilityRole::Progressbar));
    assert_eq!(meter_ax.label.as_deref(), Some("Capacity"));

    let meter_ind_width = |guard: &TreeSnapshot| -> f32 {
        let root = guard.node_for("cap-meter").unwrap();
        let track = guard.child_nodes(root)[0];
        let ind = guard.child_nodes(track)[0];
        guard.frames[&ind].size.width.0
    };

    assert_eq!(meter_ind_width(&snap.lock().unwrap()), 200.0); // 123 clamped to 100%

    app.press("id:meter-neg").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(meter_ind_width(&snap.lock().unwrap()), 0.0); // -15 clamped to 0%

    app.press("id:meter-half").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(meter_ind_width(&snap.lock().unwrap()), 100.0); // 50% of 200

    app.press("id:meter-nan").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert_eq!(meter_ind_width(&snap.lock().unwrap()), 0.0); // NaN clamped to 0%

    // Determinate -> indeterminate transitions keep valueText updated
    app.press("id:make-indeterminate").unwrap();
    app.wait_for("text:Working…").unwrap();
    assert_eq!(
        app.screen().accessibility(Some("id:prog-main")).unwrap().unwrap().value.as_deref(),
        Some("Working…")
    );
}

// ---------------------------------------------------------------------------
// 7. Live brand / light-dark switch + reset_theme() preserves selection AND keyboard focus
// ---------------------------------------------------------------------------

#[component]
fn LiveThemePreservationFixture() -> impl IntoElement {
    let manifest = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("primary", "#6b21a8")
            .with_dark("primary", "#d8b4fe")],
    );
    set_tokens(theme_to_tokens(&manifest).unwrap());

    let agreed = signal(true);
    let plan = signal(Some(SharedString::from("beta")));
    let synced = signal(true);
    let focus_radio = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("to-blueprint")
                        .on_press(|_: &()| {
                            let _ = apply_design_theme(
                                DesignStyle::Blueprint,
                                std::iter::empty::<DesignTokens>(),
                            );
                        })
                        .child("Blueprint"),
                )
                .child(
                    button()
                        .test_id("to-manifest")
                        .on_press(|_: &()| reset_theme())
                        .child("Reset"),
                )
                .child(
                    button()
                        .test_id("focus-beta")
                        .on_press(move |_: &()| focus_radio.focus())
                        .child("Focus beta"),
                ),
        )
        .child(
            checkbox()
                .test_id("live-cb")
                .label("Agreed")
                .checked(move || agreed.get())
                .on_change(move |&v: &bool| agreed.set(v)),
        )
        .child(
            radio_group()
                .test_id("live-rg")
                .accessibility_label("Channel")
                .axis(Axis::Vertical)
                .value(move || plan.get())
                .on_value_change(move |v: &SharedString| plan.set(Some(v.clone())))
                .child(
                    radio_group_item()
                        .item_test_id("live-stable")
                        .value("stable")
                        .label("Stable"),
                )
                .child(
                    radio_group_item()
                        .item_test_id("live-beta")
                        .element_ref(&focus_radio)
                        .value("beta")
                        .label("Beta"),
                )
                .child(
                    radio_group_item()
                        .item_test_id("live-canary")
                        .value("canary")
                        .label("Canary"),
                ),
        )
        .child(
            switch()
                .test_id("live-sw")
                .label("Auto sync")
                .checked(move || synced.get())
                .on_change(move |&v: &bool| synced.set(v)),
        )
        .child(
            progress()
                .test_id("live-prog")
                .label("Build")
                .value(70.0)
                .value_text("70%"),
        )
        .child(text(move || {
            format!(
                "STATE:cb={},rg={},sw={}",
                agreed.get(),
                plan.get().as_deref().unwrap_or("none"),
                synced.get()
            )
        }))
}

#[test]
fn live_brand_light_dark_switch_and_reset_theme_preserve_selection_and_focus() {
    let mut app = Headless::start(desktop_config::<LiveThemePreservationFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.wait_for("id:live-beta").unwrap();

    // Initial manifest light primary (#6b21a8ff) on checked radio disc
    let disc_bg = |app: &Headless| {
        hex_u32(
            app.screen()
                .view_style("id:live-beta-disc")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap(),
        )
    };
    assert_eq!(disc_bg(&app), "#6b21a8ff");

    // Focus the selected radio item ("live-beta")
    app.press("id:focus-beta").unwrap();

    // Switch brand live to Blueprint
    app.press("id:to-blueprint").unwrap();
    app.wait(Duration::from_millis(180)).unwrap();
    let blueprint_light = format!(
        "{}ff",
        design_theme(DesignStyle::Blueprint, std::iter::empty::<DesignTokens>())
            .resolve(ColorScheme::Light)
            .get("primary")
            .and_then(|v| v.as_str())
            .unwrap()
    );
    assert_eq!(disc_bg(&app), blueprint_light);

    // Switch light -> dark live via environment (without clicking away focus!)
    app.press("id:focus-beta").unwrap();
    app.set_environment("to-dark", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    app.wait(Duration::from_millis(180)).unwrap();
    let blueprint_dark = format!(
        "{}ff",
        design_theme(DesignStyle::Blueprint, std::iter::empty::<DesignTokens>())
            .resolve(ColorScheme::Dark)
            .get("primary")
            .and_then(|v| v.as_str())
            .unwrap()
    );
    assert_eq!(disc_bg(&app), blueprint_dark);

    // Confirm all selections survived brand + dark switch
    assert!(app.shows("STATE:cb=true,rg=beta,sw=true"));
    assert_eq!(
        app.screen().accessibility(Some("id:live-cb")).unwrap().unwrap().checked,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen().accessibility(Some("id:live-sw")).unwrap().unwrap().checked,
        Some(Checked::True)
    );

    // Confirm keyboard focus ALSO survived the dark switch: pressing Down directly moves Beta -> Canary!
    app.press_key("down").unwrap();
    app.wait_for("text:STATE:cb=true,rg=canary,sw=true").unwrap();

    // Reset theme back to host manifest while in dark mode (#d8b4feff), then back to light (#6b21a8ff)
    app.press("id:to-manifest").unwrap();
    app.wait(Duration::from_millis(180)).unwrap();
    assert_eq!(
        hex_u32(
            app.screen()
                .view_style("id:live-canary-disc")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap()
        ),
        "#d8b4feff"
    );

    // Focus canary via arrow wrap, then toggle back to light mode and confirm focus stays intact
    app.set_environment("to-light", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Light;
    })
    .unwrap();
    app.wait(Duration::from_millis(180)).unwrap();
    assert_eq!(
        hex_u32(
            app.screen()
                .view_style("id:live-canary-disc")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap()
        ),
        "#6b21a8ff"
    );
    // All selections remain intact after full brand -> dark -> reset_theme -> light cycle!
    assert!(app.shows("STATE:cb=true,rg=canary,sw=true"));

    // Confirm Theme::new custom host theme works cleanly with descendants helper too
    let _ = Theme::new(DesignTokens::new());
    assert!(!snap.lock().unwrap().descendants(1).is_empty());
}

// ---------------------------------------------------------------------------
// 8. Pure-Rust host-owned typed .apply(...) style handoff (gen-ui#64 pattern)
// ---------------------------------------------------------------------------

#[component]
fn PureRustHostChoicesAndProgressFixture() -> impl IntoElement {
    let custom = design_theme(
        DesignStyle::Soft,
        [DesignTokens::new()
            .with_light("progress", "#0ea5e9")
            .with_dark("progress", "#38bdf8")],
    );
    let _ = apply_theme(&custom);

    let agreed = signal(false);
    let toggled = signal(true);
    let tier = signal(SharedString::from("free"));

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            checkbox_style()
                .labeled(true)
                .invalid(true)
                .apply(
                    nsh_base::checkbox()
                        .test_id("host-raw-cb")
                        .checked(agreed)
                        .invalid(true)
                        .accessibility_label("Accept terms")
                        .on_change(move |next: &bool| agreed.set(*next))
                        .child(text("Accept terms")),
                ),
        )
        .child(
            switch_style().size(SwitchSize::Lg).apply(
                nsh_base::switch()
                    .test_id("host-raw-sw")
                    .checked(toggled)
                    .accessibility_label("Enable telemetry")
                    .on_change(move |next: &bool| toggled.set(*next)),
            ),
        )
        .child(
            radio_group_style().axis(Some(Axis::Horizontal)).apply(
                nsh_base::radio_group()
                    .test_id("host-raw-rg")
                    .accessibility_label("Host tier")
                    .axis(Axis::Horizontal)
                    .child(
                        radio_item_style().checked(true).apply(
                            nsh_base::radio()
                                .test_id("host-raw-r-free")
                                .checked(move || tier.get() == "free")
                                .accessibility_label("Free")
                                .on_change(move |_: &bool| tier.set(SharedString::from("free")))
                                .child(text("Free")),
                        ),
                    )
                    .child(
                        radio_item_style().checked(false).apply(
                            nsh_base::radio()
                                .test_id("host-raw-r-pro")
                                .checked(move || tier.get() == "pro")
                                .accessibility_label("Pro")
                                .on_change(move |_: &bool| tier.set(SharedString::from("pro")))
                                .child(text("Pro")),
                        ),
                    ),
            ),
        )
        .child(
            view().app_class("w-[200px] gap-2").child(
                progress_style()
                    .size(ProgressSize::Sm)
                    .tone(ProgressTone::Default)
                    .apply(
                        nsh_base::progress()
                            .test_id("host-raw-prog")
                            .value(50.0)
                            .accessibility_label("Host upload"),
                    ),
            ).child(
                meter_style().apply(
                    nsh_base::progress()
                        .test_id("host-raw-meter")
                        .value(clamp_progress(140.0))
                        .accessibility_label("Host capacity"),
                ),
            ),
        )
        .child(
            button()
                .test_id("host-use-progress-color")
                .on_press(|_: &()| {
                    set_control_defaults(ControlDefaults {
                        progress_color: Some(ProgressColor::Progress),
                        ..ControlDefaults::default()
                    });
                })
                .child("Progress token"),
        )
        .child(text(move || {
            format!("HOST:cb={},sw={},rg={}", agreed.get(), toggled.get(), tier.get())
        }))
}

#[test]
fn typed_choice_and_progress_style_builders_handoff_to_host_nsh_base_controls() {
    // Pure class & hit-slop helper assertions match single-authority recipes.
    let cb_s = checkbox_style().labeled(true).invalid(true);
    assert!(cb_s.indicator_class().contains("border-destructive"));
    assert_eq!(cb_s.hit_slop(), EdgeInsets::default());

    let sw_s = switch_style().size(SwitchSize::Lg);
    assert!(sw_s.track_class().contains("w-11"));
    assert!(sw_s.thumb_class().contains("checked:translate-x-5"));
    assert_eq!(sw_s.hit_slop(), EdgeInsets::all(px(SWITCH_LG_HIT_SLOP)));

    let rg_s = radio_group_style().axis(Some(Axis::Horizontal));
    assert!(rg_s.class().contains("flex-row flex-wrap"));
    let ri_s = radio_item_style().checked(true);
    assert!(ri_s.disc_class().contains("bg-primary"));
    assert!(ri_s.dot_class().contains("size-1.5"));

    let pr_s = progress_style()
        .size(ProgressSize::Sm)
        .tone(ProgressTone::Warning)
        .indeterminate(true);
    assert!(pr_s.track_class().contains("h-1"));
    assert!(pr_s.indicator_class().contains("bg-warning"));
    assert!(pr_s.indicator_class().contains("animate-pulse"));

    let mt_s = meter_style();
    assert_eq!(mt_s.track_class(), "h-1.5 rounded-full bg-muted");
    assert_eq!(mt_s.indicator_class(), "h-full rounded-full bg-primary");

    // Live Headless host-owned nsh_base controls styled via .apply(...) react to interaction
    // and live control_defaults() changes with zero wrapper component.
    let mut app =
        Headless::start(desktop_config::<PureRustHostChoicesAndProgressFixture>(false)).unwrap();
    let snap = attach_snapshot(&mut app);
    app.first_render().unwrap();

    assert!(app.shows("HOST:cb=false,sw=true,rg=free"));
    assert_eq!(
        snap.lock().unwrap().hit_slop_for("host-raw-sw"),
        EdgeInsets::all(px(SWITCH_LG_HIT_SLOP))
    );

    // Progress (h-1 = 4pt, 50% of 200pt = 100pt) & Meter (140 clamped to 100% = 200pt)
    {
        let guard = snap.lock().unwrap();
        let prog_root = guard.node_for("host-raw-prog").unwrap();
        let prog_track = guard.child_nodes(prog_root)[0];
        let prog_ind = guard.child_nodes(prog_track)[0];
        assert_eq!(guard.frames[&prog_track].size.height.0, 4.0);
        assert_eq!(guard.frames[&prog_ind].size.width.0, 100.0);

        let meter_root = guard.node_for("host-raw-meter").unwrap();
        let meter_track = guard.child_nodes(meter_root)[0];
        let meter_ind = guard.child_nodes(meter_track)[0];
        assert_eq!(guard.frames[&meter_track].size.height.0, 6.0);
        assert_eq!(guard.frames[&meter_ind].size.width.0, 200.0);
    }

    // Live control_defaults().progress_color updates host-owned nsh_base::progress() styled via progress_style().apply(...)
    app.press("id:host-use-progress-color").unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    {
        let guard = snap.lock().unwrap();
        let prog_root = guard.node_for("host-raw-prog").unwrap();
        let prog_track = guard.child_nodes(prog_root)[0];
        let prog_ind = guard.child_nodes(prog_track)[0];
        assert_eq!(hex_u32(guard.styles[&prog_ind].background_color.0), "#0ea5e9ff");
    }

    app.press("id:host-raw-cb").unwrap();
    app.press("id:host-raw-sw").unwrap();
    app.press("id:host-raw-r-pro").unwrap();
    app.wait_for("text:HOST:cb=true,sw=false,rg=pro").unwrap();
}

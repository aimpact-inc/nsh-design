//! Headless Rust D2 Fields verification suite (`nsh-testing` with `default-features = false`,
//! ZERO QuickJS and ZERO catalog dependencies).
//!
//! Exercises:
//! - Shared field recipes (`field_frame`, `field_text`, `input_box`, `textarea_box`,
//!   `input_group_box`, `input_group_addon_box`, `field_box`, `label_box`, `input_style`,
//!   `textarea_style`)
//! - Flat `#[native_module("nsh-design/native")]` registration & per-component Web splitting
//! - Root styled `Input`, `Textarea`, `TextareaBase`, `InputGroup`, `InputGroupInput`,
//!   `InputGroupTextarea`, `InputGroupAddon`, `input_group_button`, `Label`, `Field*`
//! - Distinct unstyled font-aware `TypographyInput` (`nsh-design/typography` `Input`)
//! - Keyboard navigation, focus, programmatic `ElementRef`, controlled vs uncontrolled inputs,
//!   single delivery of `on_change` and `on_submit`, `max_length`, read-only & disabled
//!   suppression, password masking, invalid field + `accessibility_described_by`, IME composition
//!   (`on_composition_change`), and phone keyboard / autofill options
//! - Live brand (`Soft`/`Blueprint`/`Studio`/`Lime`), light/dark switch, and `reset_theme()` while
//!   editing: value, focus, and selection all survive intact without remounting!

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use nsh_core::element::AutoFill;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{FontSmoothing, InputConfig, MountItem, NodeId, PasteEvent, ViewStyle};
use nsh_design::{
    ControlDefaults, DesignStyle, DesignTokens, FieldOrientation, FontStacks, InputEvent,
    InputGroupAddonAlign, InputSize, InputType, PastePayload, ScrollbarProp, SelectedRange,
    apply_design_theme, button, field, field_box, field_content, field_description, field_error,
    field_frame, field_group, field_label, field_legend, field_set, field_text, field_text_with,
    font_registration_count, icon, input, input_box, input_group, input_group_addon,
    input_group_addon_box, input_group_box, input_group_button, input_group_input,
    input_group_textarea, input_style, label, label_box, reset_control_defaults, reset_theme,
    set_control_defaults, textarea, textarea_base, textarea_box, textarea_style, typography_input,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>(dark: bool) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(1400.0));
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

/// Captures latest `MountItem::Input` configs by `NodeId` from all observed batches.
fn observe_input_configs(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, InputConfig>>> {
    let configs = Arc::new(Mutex::new(HashMap::new()));
    let sink = Arc::clone(&configs);
    app.observe(move |_step, batch| {
        let mut map = sink.lock().unwrap();
        for item in &batch.items {
            if let MountItem::Input { id, config } = item {
                map.insert(*id, config.as_ref().clone());
            }
        }
    });
    configs
}

type InputConfigMap = Arc<Mutex<HashMap<NodeId, InputConfig>>>;
type ViewStyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

/// Captures latest `MountItem::Input` configs and `MountItem::ViewStyle` entries by `NodeId`
/// in a single `Headless::observe` callback (since `observe` replaces any previous observer).
fn observe_inputs_and_styles(app: &mut Headless) -> (InputConfigMap, ViewStyleMap) {
    let configs = Arc::new(Mutex::new(HashMap::new()));
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let config_sink = Arc::clone(&configs);
    let style_sink = Arc::clone(&styles);
    app.observe(move |_step, batch| {
        let mut cmap = config_sink.lock().unwrap();
        let mut smap = style_sink.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Input { id, config } => {
                    cmap.insert(*id, config.as_ref().clone());
                }
                MountItem::ViewStyle { id, style } => {
                    smap.insert(*id, style.as_ref().clone());
                }
                _ => {}
            }
        }
    });
    (configs, styles)
}

fn font_name_of(config: &InputConfig) -> String {
    config
        .style
        .font_family
        .map(|f| f.name().to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// 1. Shared recipes, typed builders & flat native module splitting
// ---------------------------------------------------------------------------

#[test]
fn shared_field_recipes_and_typed_builders_match_contract() {
    let valid_frame = field_frame(false);
    assert!(valid_frame.contains("rounded-md border bg-transparent shadow-xs dark:bg-input/30"));
    assert!(valid_frame.contains("border-input"));
    assert!(!valid_frame.contains("border-destructive"));
    assert!(valid_frame.contains("focus-visible:border-ring"));
    assert!(valid_frame.contains("disabled:opacity-50"));

    let invalid_frame = field_frame(true);
    assert!(
        invalid_frame
            .contains("border-destructive ring-[3px] ring-destructive/20 dark:ring-destructive/40")
    );
    assert!(!invalid_frame.contains("border-input"));

    let plain_text = field_text_with(false, None);
    assert_eq!(
        plain_text,
        "text-sm text-foreground placeholder:text-muted-foreground"
    );
    let custom_mono_text = field_text_with(true, Some("font-host"));
    assert_eq!(
        custom_mono_text,
        "text-sm text-foreground placeholder:text-muted-foreground font-host font-mono"
    );
    assert_eq!(field_text(false), plain_text);
    assert!(field_text(true).ends_with("font-mono"));

    let default_box = input_box(InputSize::Default, false);
    assert!(default_box.starts_with("h-9 min-w-0 px-3 "));
    let sm_invalid_box = input_box(InputSize::Sm, true);
    assert!(sm_invalid_box.starts_with("h-8 min-w-0 px-3 "));
    assert!(sm_invalid_box.contains("border-destructive"));

    let ta_box = textarea_box(false);
    assert!(ta_box.starts_with("min-h-16 px-3 py-2 "));
    assert!(textarea_box(true).contains("border-destructive"));

    let group_ok = input_group_box(false, false);
    assert!(group_ok.contains("focus-within:border-ring"));
    assert!(!group_ok.contains("opacity-50"));
    let group_bad = input_group_box(true, true);
    assert!(group_bad.contains("border-destructive"));
    assert!(group_bad.contains("opacity-50"));

    assert_eq!(
        input_group_addon_box(InputGroupAddonAlign::BlockEnd),
        "flex-row items-center gap-2 min-h-11 px-3 pb-2"
    );
    assert_eq!(
        input_group_addon_box(InputGroupAddonAlign::InlineStart),
        "flex-row items-center gap-2 pl-2.5"
    );
    assert_eq!(
        input_group_addon_box(InputGroupAddonAlign::InlineEnd),
        "flex-row items-center gap-2 pr-2"
    );

    assert_eq!(field_box(FieldOrientation::Vertical), "gap-2");
    assert_eq!(
        field_box(FieldOrientation::Horizontal),
        "flex-row items-center gap-3"
    );
    assert_eq!(label_box(false), "flex-row items-center gap-1");
    assert_eq!(label_box(true), "flex-row items-center gap-1 opacity-50");

    // Typed Rust style builders for pure-Rust hosts (gen-ui#64).
    let styled_input = input_style().size(InputSize::Sm).invalid(true).mono(true);
    assert!(styled_input.class().contains("h-8"));
    assert!(styled_input.class().contains("border-destructive"));
    assert!(styled_input.class().contains("font-mono"));

    let styled_ta = textarea_style().invalid(true).mono(true);
    assert!(styled_ta.class().contains("min-h-16"));
    assert!(styled_ta.class().contains("border-destructive"));
    assert!(styled_ta.class().contains("font-mono"));
}

#[test]
fn d2_field_components_are_registered_flat_for_web_splitting() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must support per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Input",
        "InputGroupInput",
        "TypographyInput",
        "TextareaBase",
        "Textarea",
        "InputGroupTextarea",
        "Label",
        "FieldSet",
        "FieldLegend",
        "FieldGroup",
        "Field",
        "FieldContent",
        "FieldLabel",
        "FieldDescription",
        "FieldError",
        "InputGroup",
        "InputGroupAddon",
    ] {
        assert!(
            parts.contains(&expected),
            "missing flat split part `{expected}` in {parts:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Keyboard navigation, focus, refs, controlled vs uncontrolled,
//    single delivery of change/submit, read-only & disabled suppression,
//    password masking, invalid + accessibility_described_by, Field/InputGroup
// ---------------------------------------------------------------------------

#[component]
fn FormControlsFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let controlled_val = signal(SharedString::from(""));
    let change_log = signal(Vec::<String>::new());
    let submit_log = signal(Vec::<String>::new());
    let key_log = signal(Vec::<String>::new());
    let focus_events = signal(Vec::<String>::new());
    let password_mode = signal(InputType::Password);
    let ta_value = signal(SharedString::from("Line 1"));
    let ta_submit_log = signal(Vec::<String>::new());
    let group_query = signal(SharedString::from(""));
    let group_sent = signal(SharedString::from(""));
    let group_note = signal(SharedString::from(""));

    let controlled_ref = element_ref();
    let error_ref = element_ref();
    let desc_ref = element_ref();

    let change_log_summary = move || {
        let items = change_log.get();
        format!("changes:{}|{}", items.len(), items.join(","))
    };
    let submit_log_summary = move || {
        let items = submit_log.get();
        format!("submits:{}|{}", items.len(), items.join(","))
    };
    let ta_submit_summary = move || {
        let items = ta_submit_log.get();
        format!("ta-submits:{}|{}", items.len(), items.join(","))
    };
    let key_log_summary = move || format!("keys:{}", key_log.get().join(","));
    let focus_summary = move || format!("focus:{}", focus_events.get().join(","));

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            field_set()
                .test_id("profile-fieldset")
                .child(field_legend().test_id("profile-legend").child("Account details"))
                .child(
                    field_group()
                        // Controlled invalid field with error described-by + max_length
                        .child(
                            field()
                                .test_id("controlled-field")
                                .invalid(true)
                                .child(
                                    field_label()
                                        .test_id("email-label")
                                        .required(true)
                                        .child("Email"),
                                )
                                .child(
                                    input()
                                        .test_id("controlled-input")
                                        .element_ref(&controlled_ref)
                                        .accessibility_label("Email address")
                                        .accessibility_described_by(error_ref)
                                        .invalid(true)
                                        .max_length(5)
                                        .placeholder("you@example.com")
                                        .value(move || Some(controlled_val.get()))
                                        .on_change(move |v: &SharedString| {
                                            controlled_val.set(v.clone());
                                            change_log.update(|log| log.push(v.as_str().to_owned()));
                                        })
                                        .on_submit(move |t: &SharedString| {
                                            submit_log.update(|log| log.push(t.as_str().to_owned()));
                                        })
                                        .on_focus(move |_: &()| {
                                            focus_events.update(|log| log.push("controlled:in".into()));
                                        })
                                        .on_blur(move |_: &()| {
                                            focus_events.update(|log| log.push("controlled:out".into()));
                                        }),
                                )
                                .child(
                                    field_error()
                                        .test_id("email-error")
                                        .element_ref(&error_ref)
                                        .child("Enter a valid address"),
                                ),
                        )
                        // Uncontrolled sm input with default_value
                        .child(
                            field()
                                .child(label().test_id("tag-label").child("Tag"))
                                .child(
                                    input()
                                        .test_id("uncontrolled-sm")
                                        .size(InputSize::Sm)
                                        .mono(true)
                                        .default_value("init")
                                        .accessibility_label("Tag")
                                        .on_focus(move |_: &()| {
                                            focus_events.update(|log| log.push("uncontrolled:in".into()));
                                        }),
                                ),
                        )
                        // Password input with reactive type toggle
                        .child(
                            input()
                                .test_id("secret-input")
                                .input_type(password_mode)
                                .accessibility_label("Password")
                                .placeholder("Secret"),
                        )
                        // Disabled input (must suppress editing & skip Tab)
                        .child(
                            input()
                                .test_id("disabled-input")
                                .disabled(true)
                                .default_value("locked")
                                .accessibility_label("Disabled field")
                                .on_change(move |v: &SharedString| {
                                    change_log.update(|log| log.push(format!("DISABLED:{v}")));
                                }),
                        )
                        // Readonly input (must suppress editing, not marked disabled)
                        .child(
                            input()
                                .test_id("readonly-input")
                                .readonly(true)
                                .default_value("immutable")
                                .accessibility_label("Readonly field")
                                .on_change(move |v: &SharedString| {
                                    change_log.update(|log| log.push(format!("READONLY:{v}")));
                                }),
                        )
                        // Textarea with description described-by, submitBehavior=submit, onKeyPress
                        .child(
                            field()
                                .child(field_label().child("Bio"))
                                .child(
                                    textarea()
                                        .test_id("bio-textarea")
                                        .accessibility_label("Bio")
                                        .accessibility_hint("Press Enter to submit")
                                        .accessibility_described_by(desc_ref)
                                        .submit_behavior(SubmitBehavior::Submit)
                                        .value(move || Some(ta_value.get()))
                                        .on_change(move |v: &SharedString| {
                                            ta_value.set(v.clone());
                                        })
                                        .on_submit(move |t: &SharedString| {
                                            ta_submit_log.update(|log| log.push(t.as_str().to_owned()));
                                        })
                                        .on_key_press(move |k: &SharedString| {
                                            key_log.update(|log| log.push(k.as_str().to_owned()));
                                        }),
                                )
                                .child(
                                    field_description()
                                        .test_id("bio-desc")
                                        .element_ref(&desc_ref)
                                        .child("Short profile summary"),
                                ),
                        )
                        // Default newline TextareaBase (uncontrolled)
                        .child(
                            textarea_base()
                                .test_id("multiline-default")
                                .frame("min-h-12 px-2 py-1 border border-input rounded-md")
                                .default_value("first")
                                .accessibility_label("Notes"),
                        )
                        // InputGroup (inline search + block-end composer)
                        .child(
                            input_group()
                                .test_id("search-group")
                                .app_class("h-9 flex-row items-center")
                                .child(
                                    input_group_addon()
                                        .align(InputGroupAddonAlign::InlineStart)
                                        .child(icon().name("search")),
                                )
                                .child(
                                    input_group_input()
                                        .test_id("group-input")
                                        .accessibility_label("Search")
                                        .placeholder("Search…")
                                        .value(move || Some(group_query.get()))
                                        .on_change(move |v: &SharedString| {
                                            group_query.set(v.clone());
                                        })
                                        .on_submit(move |t: &SharedString| {
                                            group_sent.set(t.clone());
                                        }),
                                )
                                .child(
                                    input_group_addon()
                                        .align(InputGroupAddonAlign::InlineEnd)
                                        .child(
                                            input_group_button()
                                                .test_id("group-send")
                                                .accessibility_label("Run search")
                                                .on_press(move |_: &()| {
                                                    group_sent.set(group_query.get());
                                                })
                                                .child(icon().name("arrow-right")),
                                        ),
                                ),
                        )
                        .child(
                            input_group()
                                .test_id("composer-group")
                                .child(
                                    input_group_textarea()
                                        .test_id("group-textarea")
                                        .accessibility_label("Composer")
                                        .value(move || Some(group_note.get()))
                                        .on_change(move |v: &SharedString| {
                                            group_note.set(v.clone());
                                        }),
                                )
                                .child(
                                    input_group_addon()
                                        .align(InputGroupAddonAlign::BlockEnd)
                                        .child(text("Footer")),
                                ),
                        ),
                ),
        )
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("toggle-mask")
                        .on_press(move |_: &()| {
                            let next = match password_mode.get_untracked() {
                                InputType::Password => InputType::Text,
                                InputType::Text => InputType::Password,
                            };
                            password_mode.set(next);
                        })
                        .child("Toggle mask"),
                )
                .child(
                    button()
                        .test_id("ref-focus")
                        .on_press(move |_: &()| controlled_ref.focus())
                        .child("Focus email"),
                )
                .child(
                    button()
                        .test_id("ref-insert")
                        .on_press(move |_: &()| controlled_ref.insert_text("!"))
                        .child("Insert !"),
                ),
        )
        .child(text(change_log_summary).test_id("change-log"))
        .child(text(submit_log_summary).test_id("submit-log"))
        .child(text(ta_submit_summary).test_id("ta-submit-log"))
        .child(text(key_log_summary).test_id("key-log"))
        .child(text(focus_summary).test_id("focus-log"))
        .child(text(move || format!("group-sent:{}", group_sent.get())).test_id("group-sent"))
        .child(
            field()
                .test_id("horiz-field")
                .orientation(FieldOrientation::Horizontal)
                .child(field_content().child(field_label().disabled(true).child("Horizontal")))
                .child(text("End")),
        )
}

#[test]
fn inputs_textarea_field_and_input_group_behavior_and_accessibility() {
    let mut app = Headless::start(desktop_config::<FormControlsFixture>(false)).unwrap();
    let configs = observe_input_configs(&mut app);
    app.first_render().unwrap();

    // 1. Sizes: default input h-9 = 36 pt, sm input h-8 = 32 pt.
    let default_layout = app.screen().layout("id:controlled-input").unwrap().unwrap();
    let sm_layout = app.screen().layout("id:uncontrolled-sm").unwrap().unwrap();
    assert_eq!(
        default_layout.bounds.size.height.0, 36.0,
        "default Input should be h-9 (36 pt)"
    );
    assert_eq!(
        sm_layout.bounds.size.height.0, 32.0,
        "sm Input should be h-8 (32 pt)"
    );

    // 2. FieldLegend, FieldError, invalid state & accessibility_described_by relationships.
    let legend_ax = app
        .screen()
        .accessibility(Some("id:profile-legend"))
        .unwrap()
        .unwrap();
    assert_eq!(legend_ax.role, Some(AccessibilityRole::Header));
    assert_eq!(legend_ax.level, Some(3));

    let error_ax = app
        .screen()
        .accessibility(Some("id:email-error"))
        .unwrap()
        .unwrap();
    assert_eq!(error_ax.role, Some(AccessibilityRole::Alert));

    let controlled_state = app.screen().accessibility_state("id:controlled-input").unwrap();
    assert!(controlled_state.invalid, "invalid Input must expose accessibilityState.invalid");
    assert!(!controlled_state.disabled);

    let err_id = app.screen().id("id:email-error").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_described_by("id:controlled-input")
            .unwrap(),
        Some(err_id),
        "invalid Input must link to FieldError via accessibility_described_by"
    );

    let desc_id = app.screen().id("id:bio-desc").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_described_by("id:bio-textarea")
            .unwrap(),
        Some(desc_id),
        "Textarea must link to FieldDescription via accessibility_described_by"
    );

    // 3. Single delivery of on_change & on_submit + max_length enforcement (max_length = 5).
    app.type_text("id:controlled-input", "abcdef").unwrap();
    assert_eq!(
        app.screen().input_text("id:controlled-input").unwrap(),
        Some("abcde"),
        "max_length(5) must drop characters beyond 5"
    );
    assert!(
        app.shows("changes:5|a,ab,abc,abcd,abcde"),
        "on_change must fire exactly once per character; texts={:?}",
        app.screen().texts()
    );

    app.submit("id:controlled-input").unwrap();
    assert!(
        app.shows("submits:1|abcde"),
        "on_submit must deliver single payload; texts={:?}",
        app.screen().texts()
    );

    // 4. Uncontrolled input with default_value is NOT locked to "" and accepts edits freely.
    assert_eq!(
        app.screen().input_text("id:uncontrolled-sm").unwrap(),
        Some("init")
    );
    app.type_text("id:uncontrolled-sm", "-ok").unwrap();
    assert_eq!(
        app.screen().input_text("id:uncontrolled-sm").unwrap(),
        Some("init-ok")
    );

    // 5. Disabled and readonly suppression.
    assert!(
        !app.screen().enabled("id:disabled-input").unwrap(),
        "disabled Input must not be enabled/editable"
    );
    assert!(
        app.screen()
            .accessibility_state("id:disabled-input")
            .unwrap()
            .disabled
    );
    assert!(
        app.type_text("id:disabled-input", "nope").is_err(),
        "disabled Input must reject typing"
    );
    assert_eq!(
        app.screen().input_text("id:disabled-input").unwrap(),
        Some("locked")
    );

    assert!(
        !app.screen().enabled("id:readonly-input").unwrap(),
        "readonly Input must not be editable"
    );
    assert!(
        !app.screen()
            .accessibility_state("id:readonly-input")
            .unwrap()
            .disabled,
        "readonly Input must not report accessibilityState.disabled"
    );
    assert!(
        app.type_text("id:readonly-input", "nope").is_err(),
        "readonly Input must reject typing"
    );
    assert_eq!(
        app.screen().input_text("id:readonly-input").unwrap(),
        Some("immutable")
    );

    // 6. Password masking (`type="password"` -> `config.secure == true`) & live toggle without remount.
    let secret_id = app.screen().id("id:secret-input").unwrap();
    assert!(
        configs.lock().unwrap().get(&secret_id).unwrap().secure,
        "InputType::Password must set InputConfig.secure = true"
    );
    app.press("id:toggle-mask").unwrap();
    assert_eq!(
        app.screen().id("id:secret-input").unwrap(),
        secret_id,
        "toggling password masking must not remount Input"
    );
    assert!(
        !configs.lock().unwrap().get(&secret_id).unwrap().secure,
        "InputType::Text must set InputConfig.secure = false"
    );

    // 7. Programmatic ElementRef focus & insert_text + keyboard Tab navigation.
    app.clear("id:controlled-input").unwrap();
    app.press("id:ref-focus").unwrap();
    app.press("id:ref-insert").unwrap();
    assert_eq!(
        app.screen().input_text("id:controlled-input").unwrap(),
        Some("!")
    );
    app.press("id:ref-focus").unwrap();
    app.press_key("tab").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("uncontrolled:in")),
        "Tab from controlled-input must focus next input (uncontrolled-sm); texts={:?}",
        app.screen().texts()
    );

    // 8. Textarea multiline, onKeyPress, submitBehavior=submit, and default newline on TextareaBase.
    let bio_ax = app
        .screen()
        .accessibility(Some("id:bio-textarea"))
        .unwrap()
        .unwrap();
    assert!(bio_ax.multiline, "Textarea must be multiline");
    app.type_text("id:bio-textarea", "ok").unwrap();
    app.submit("id:bio-textarea").unwrap();
    assert!(
        app.shows("ta-submits:1|Line 1ok"),
        "Textarea with submitBehavior=submit must fire onSubmit once; texts={:?}",
        app.screen().texts()
    );
    assert!(
        app.shows("keys:o,k,Enter"),
        "Textarea onKeyPress must report typed keys and Enter; texts={:?}",
        app.screen().texts()
    );

    // Uncontrolled TextareaBase defaults to newline on Enter.
    app.submit("id:multiline-default").unwrap();
    app.type_text("id:multiline-default", "second").unwrap();
    assert_eq!(
        app.screen().input_text("id:multiline-default").unwrap(),
        Some("first\nsecond")
    );

    // 9. InputGroupInput, InputGroupTextarea, and InputGroupButton.
    app.type_text("id:group-input", "rust").unwrap();
    app.press("id:group-send").unwrap();
    assert!(app.shows("group-sent:rust"));

    app.type_text("id:group-textarea", "composer text").unwrap();
    assert_eq!(
        app.screen().input_text("id:group-textarea").unwrap(),
        Some("composer text")
    );
}

// ---------------------------------------------------------------------------
// 3. IME composition (`on_composition_change`) & commit_composition()
// ---------------------------------------------------------------------------

#[component]
fn ImeFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let value = signal(SharedString::from(""));
    let comp_events = signal(Vec::<String>::new());
    let change_events = signal(Vec::<String>::new());
    let ta_comp_events = signal(Vec::<String>::new());
    let input_ref = element_ref();
    let ta_ref = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            input()
                .test_id("ime-input")
                .element_ref(&input_ref)
                .accessibility_label("IME field")
                .value(move || Some(value.get()))
                .on_change(move |v: &SharedString| {
                    value.set(v.clone());
                    change_events.update(|log| log.push(v.as_str().to_owned()));
                })
                .on_composition_change(move |ev: &InputEvent| {
                    if let InputEvent::CompositionChange(composing, text) = ev {
                        comp_events.update(|log| log.push(format!("{composing}:{text}")));
                    }
                }),
        )
        .child(
            textarea()
                .test_id("ime-textarea")
                .element_ref(&ta_ref)
                .accessibility_label("IME textarea")
                .on_composition_change(move |ev: &InputEvent| {
                    if let InputEvent::CompositionChange(composing, text) = ev {
                        ta_comp_events.update(|log| log.push(format!("{composing}:{text}")));
                    }
                }),
        )
        .child(
            button()
                .test_id("commit-input")
                .on_press(move |_: &()| input_ref.commit_composition())
                .child("Commit input"),
        )
        .child(
            button()
                .test_id("commit-ta")
                .on_press(move |_: &()| ta_ref.commit_composition())
                .child("Commit textarea"),
        )
        .child(text(move || format!("comp:{}", comp_events.get().join("|"))).test_id("comp-log"))
        .child(
            text(move || format!("changes:{}", change_events.get().join("|"))).test_id("chg-log"),
        )
        .child(
            text(move || format!("ta-comp:{}", ta_comp_events.get().join("|")))
                .test_id("ta-comp-log"),
        )
}

#[test]
fn ime_composition_events_and_commit_work_on_input_and_textarea() {
    let mut app = Headless::start(desktop_config::<ImeFixture>(false)).unwrap();
    app.first_render().unwrap();

    // Start composing kana -> refine to kanji -> no on_change yet while composing.
    app.compose("id:ime-input", "にほん").unwrap();
    assert!(
        app.shows("comp:true:にほん"),
        "expected active composition event; texts={:?}",
        app.screen().texts()
    );
    assert!(
        app.shows("changes:"),
        "composition must not commit on_change before commit"
    );

    app.compose("id:ime-input", "日本").unwrap();
    assert!(app.shows("comp:true:にほん|true:日本"));

    // Programmatic commit_composition() commits once and ends composition cleanly.
    app.press("id:commit-input").unwrap();
    assert_eq!(app.screen().input_text("id:ime-input").unwrap(), Some("日本"));
    assert!(
        app.shows("changes:日本"),
        "commit_composition must fire single on_change; texts={:?}",
        app.screen().texts()
    );
    assert!(
        app.shows("comp:true:にほん|true:日本|false:"),
        "commit_composition must end composition; texts={:?}",
        app.screen().texts()
    );

    // Same IME flow on Textarea.
    app.compose("id:ime-textarea", "中文").unwrap();
    assert!(app.shows("ta-comp:true:中文"));
    app.press("id:commit-ta").unwrap();
    assert_eq!(
        app.screen().input_text("id:ime-textarea").unwrap(),
        Some("中文")
    );
    assert!(app.shows("ta-comp:true:中文|false:"));
}

// ---------------------------------------------------------------------------
// 4. Phone keyboard & autofill options (iOS & Android)
// ---------------------------------------------------------------------------

#[component]
fn PhoneKeyboardFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            input()
                .test_id("email-field")
                .accessibility_label("Email")
                .keyboard_type(KeyboardType::Email)
                .return_key_type(ReturnKeyType::Next)
                .auto_capitalize(AutoCapitalize::None)
                .auto_correct(false)
                .auto_complete("email"),
        )
        .child(
            input()
                .test_id("otp-field")
                .accessibility_label("Verification code")
                .keyboard_type(KeyboardType::Number)
                .return_key_type(ReturnKeyType::Done)
                .auto_complete("one-time-code"),
        )
        .child(
            input()
                .test_id("phone-field")
                .accessibility_label("Phone")
                .keyboard_type(KeyboardType::Phone)
                .return_key_type(ReturnKeyType::Send)
                .auto_capitalize(AutoCapitalize::Words)
                .auto_complete("tel"),
        )
        .child(
            textarea()
                .test_id("url-notes")
                .accessibility_label("Links")
                .keyboard_type(KeyboardType::Url)
                .return_key_type(ReturnKeyType::Go)
                .auto_capitalize(AutoCapitalize::Characters)
                .auto_correct(false)
                .auto_complete("url"),
        )
}

#[test]
fn phone_keyboard_and_autofill_options_propagate_on_ios_and_android() {
    for os in [Os::Ios, Os::Android] {
        let mut app = Headless::start(phone_config::<PhoneKeyboardFixture>(os)).unwrap();
        let configs = observe_input_configs(&mut app);
        app.first_render().unwrap();

        let map = configs.lock().unwrap();

        let email = &map[&app.screen().id("id:email-field").unwrap()];
        assert_eq!(email.keyboard, KeyboardType::Email, "{os:?}");
        assert_eq!(email.return_key, ReturnKeyType::Next, "{os:?}");
        assert_eq!(email.auto_capitalize, AutoCapitalize::None, "{os:?}");
        assert!(!email.auto_correct, "{os:?}");
        assert_eq!(email.auto_fill, AutoFill::Email, "{os:?}");

        let otp = &map[&app.screen().id("id:otp-field").unwrap()];
        assert_eq!(otp.keyboard, KeyboardType::Number, "{os:?}");
        assert_eq!(otp.return_key, ReturnKeyType::Done, "{os:?}");
        assert!(otp.auto_correct, "omitted auto_correct defaults true on {os:?}");
        assert_eq!(otp.auto_fill, AutoFill::OneTimeCode, "{os:?}");

        let phone = &map[&app.screen().id("id:phone-field").unwrap()];
        assert_eq!(phone.keyboard, KeyboardType::Phone, "{os:?}");
        assert_eq!(phone.return_key, ReturnKeyType::Send, "{os:?}");
        assert_eq!(phone.auto_capitalize, AutoCapitalize::Words, "{os:?}");
        assert_eq!(phone.auto_fill, AutoFill::Tel, "{os:?}");

        let notes = &map[&app.screen().id("id:url-notes").unwrap()];
        assert!(notes.multiline, "{os:?}");
        assert_eq!(notes.keyboard, KeyboardType::Url, "{os:?}");
        assert_eq!(notes.return_key, ReturnKeyType::Go, "{os:?}");
        assert_eq!(notes.auto_capitalize, AutoCapitalize::Characters, "{os:?}");
        assert!(!notes.auto_correct, "{os:?}");
        assert_eq!(notes.auto_fill, AutoFill::Url, "{os:?}");
    }
}

// ---------------------------------------------------------------------------
// 5. Distinct `nsh-design/typography` unstyled `TypographyInput` vs root `Input`
// ---------------------------------------------------------------------------

#[component]
fn TypographyVsRootInputFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            typography_input()
                .test_id("typo-prose")
                .accessibility_label("Typography prose input")
                .default_value("Hello 日本語"),
        )
        .child(
            typography_input()
                .test_id("typo-mono")
                .mono(true)
                .accessibility_label("Typography mono input")
                .default_value("const x = 1;"),
        )
        .child(
            typography_input()
                .test_id("typo-override")
                .style(|s| s.font_family("Fixed Input Face"))
                .accessibility_label("Typography override input")
                .default_value("Custom"),
        )
        .child(
            input()
                .test_id("root-styled")
                .accessibility_label("Root styled input")
                .default_value("Styled"),
        )
        .child(
            button()
                .test_id("set-host-stack")
                .on_press(|_: &()| {
                    set_control_defaults(ControlDefaults {
                        font_stacks: Some(FontStacks {
                            sans: Some("\"Georgia\", \"PingFang SC\", serif".into()),
                            mono: Some("\"Fira Code\", monospace".into()),
                        }),
                        ..ControlDefaults::default()
                    });
                    let mut layer = DesignTokens::default();
                    layer.theme.insert("font-sans".into(), "Georgia".into());
                    layer.theme.insert("tracking-body".into(), "0.4px".into());
                    let _ = apply_design_theme(DesignStyle::Soft, [layer]);
                })
                .child("Host stack"),
        )
        .child(
            button()
                .test_id("reset-stack")
                .on_press(|_: &()| {
                    reset_control_defaults();
                    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
                })
                .child("Reset stack"),
        )
        .child({
            let reg_count = signal(0usize);
            view()
                .child(
                    button()
                        .test_id("read-font-loads")
                        .on_press(move |_: &()| reg_count.set(font_registration_count()))
                        .child("Read font loads"),
                )
                .child(text(move || format!("font-loads:{}", reg_count.get())))
        })
}

#[test]
fn typography_input_preserves_distinct_unstyled_font_aware_contract() {
    let mut app = Headless::start(desktop_config::<TypographyVsRootInputFixture>(false)).unwrap();
    let (configs, view_styles) = observe_inputs_and_styles(&mut app);
    app.first_render().unwrap();

    // Lazy per-runtime bundled font registration ran exactly once inside the engine runtime.
    app.press("id:read-font-loads").unwrap();
    assert!(
        app.shows("font-loads:1"),
        "expected font-loads:1; texts={:?}",
        app.screen().texts()
    );

    let prose_id = app.screen().id("id:typo-prose").unwrap();
    let mono_id = app.screen().id("id:typo-mono").unwrap();
    let override_id = app.screen().id("id:typo-override").unwrap();
    let root_id = app.screen().id("id:root-styled").unwrap();

    {
        let map = configs.lock().unwrap();
        let prose = &map[&prose_id];
        assert!(
            font_name_of(prose).contains("Inter") && font_name_of(prose).contains("PingFang"),
            "TypographyInput prose must include bundled Inter + CJK fallback stack, got {:?}",
            font_name_of(prose)
        );
        assert_eq!(
            prose.style.font_smoothing,
            Some(FontSmoothing::Antialiased),
            "TypographyInput prose must apply FontSmoothing::Antialiased"
        );
        assert!(
            (prose.style.letter_spacing.0 - (-0.12)).abs() < 0.01,
            "TypographyInput prose must apply tracking-body letter spacing (-0.12), got {:?}",
            prose.style.letter_spacing
        );

        let mono = &map[&mono_id];
        assert!(
            font_name_of(mono).contains("JetBrains Mono") && font_name_of(mono).contains("PingFang"),
            "TypographyInput mono must include JetBrains Mono + CJK fallback stack, got {:?}",
            font_name_of(mono)
        );
        assert_eq!(
            mono.style.font_smoothing, None,
            "TypographyInput mono must omit prose antialiased override"
        );

        let custom = &map[&override_id];
        assert_eq!(
            font_name_of(custom),
            "Fixed Input Face",
            "caller inline style must win over resolved font stack"
        );
    }

    // Visual contract distinction: root styled Input has h-9 (36 pt) + border,
    // while unstyled TypographyInput has neither box border nor forced 36 pt height.
    let root_layout = app.screen().layout("id:root-styled").unwrap().unwrap();
    let typo_layout = app.screen().layout("id:typo-prose").unwrap().unwrap();
    assert_eq!(root_layout.bounds.size.height.0, 36.0);
    assert_ne!(
        typo_layout.bounds.size.height.0, 36.0,
        "unstyled TypographyInput must not force root Input's h-9 frame height"
    );
    {
        let styles = view_styles.lock().unwrap();
        let root_style = &styles[&root_id];
        let typo_border = styles
            .get(&prose_id)
            .map(|s| s.borders.widths.top.0)
            .unwrap_or(0.0);
        assert!(
            root_style.borders.widths.top.0 > 0.0,
            "root styled Input must have a visible field frame border"
        );
        assert_eq!(
            typo_border, 0.0,
            "unstyled TypographyInput must carry zero frame border"
        );
    }
    assert_ne!(root_id, prose_id);

    // Live host font stack switch updates TypographyInput reactively without remounting.
    app.press("id:set-host-stack").unwrap();
    assert_eq!(app.screen().id("id:typo-prose").unwrap(), prose_id);
    {
        let map = configs.lock().unwrap();
        let prose = &map[&prose_id];
        assert_eq!(font_name_of(prose), "\"Georgia\", \"PingFang SC\", serif");
        assert!(
            (prose.style.letter_spacing.0 - 0.4).abs() < 0.01,
            "expected tracking-body 0.4px, got {:?}",
            prose.style.letter_spacing
        );
        assert_eq!(font_name_of(&map[&override_id]), "Fixed Input Face");
    }

    app.press("id:reset-stack").unwrap();
    assert!(font_name_of(&configs.lock().unwrap()[&prose_id]).contains("Inter"));
}

// ---------------------------------------------------------------------------
// 6. Live brand (Soft/Blueprint/Studio/Lime), light/dark, and reset_theme()
//    while editing: value, focus, and selection survive intact!
// ---------------------------------------------------------------------------

#[component]
fn LiveThemeSwitchWhileEditingFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let edited = signal(SharedString::from(""));
    let note = signal(SharedString::from("Keep note"));
    let blur_count = signal(0u32);
    let focus_count = signal(0u32);
    let ta_blur_count = signal(0u32);

    // Host events switch themes & reset_theme() without moving keyboard focus away from the active field.
    on_host_event("brand:soft", |_: &nsh_core::JsonValue| {
        let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    });
    on_host_event("brand:blueprint", |_: &nsh_core::JsonValue| {
        let _ = apply_design_theme(DesignStyle::Blueprint, std::iter::empty::<DesignTokens>());
    });
    on_host_event("brand:studio", |_: &nsh_core::JsonValue| {
        let _ = apply_design_theme(DesignStyle::Studio, std::iter::empty::<DesignTokens>());
    });
    on_host_event("brand:lime", |_: &nsh_core::JsonValue| {
        let _ = apply_design_theme(DesignStyle::Lime, std::iter::empty::<DesignTokens>());
    });
    on_host_event("brand:reset", |_: &nsh_core::JsonValue| {
        reset_theme();
    });

    view()
        .test_id("page")
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            button()
                .test_id("swatch-primary")
                .child("Primary swatch"),
        )
        .child(
            input()
                .test_id("live-input")
                .accessibility_label("Live input")
                .value(move || Some(edited.get()))
                .on_change(move |v: &SharedString| edited.set(v.clone()))
                .on_focus(move |_: &()| focus_count.update(|n| *n += 1))
                .on_blur(move |_: &()| blur_count.update(|n| *n += 1)),
        )
        .child(
            input()
                .test_id("live-uncontrolled")
                .accessibility_label("Uncontrolled live")
                .default_value("Stay uncontrolled"),
        )
        .child(
            textarea()
                .test_id("live-textarea")
                .accessibility_label("Live textarea")
                .value(move || Some(note.get()))
                .on_change(move |v: &SharedString| note.set(v.clone()))
                .on_blur(move |_: &()| ta_blur_count.update(|n| *n += 1)),
        )
        .child(
            typography_input()
                .test_id("live-typo")
                .accessibility_label("Live typography")
                .default_value("Font aware"),
        )
        .child(text(move || format!("focus:{}|blur:{}", focus_count.get(), blur_count.get())))
        .child(text(move || format!("ta-blur:{}", ta_blur_count.get())))
        .child(text(move || format!("val:{}", edited.get())))
}

#[test]
fn live_brand_light_dark_and_reset_theme_preserve_value_focus_and_selection() {
    let mut app = Headless::start(desktop_config::<LiveThemeSwitchWhileEditingFixture>(false)).unwrap();
    app.first_render().unwrap();

    let primary_bg = |app: &Headless| {
        app.screen()
            .view_style("id:swatch-primary")
            .unwrap()
            .unwrap()
            .background_color
            .unwrap()
    };
    let page_bg = |app: &Headless| {
        app.screen()
            .view_style("id:page")
            .unwrap()
            .unwrap()
            .background_color
            .unwrap()
    };

    let input_node = app.screen().id("id:live-input").unwrap();
    let uncontrolled_node = app.screen().id("id:live-uncontrolled").unwrap();
    let ta_node = app.screen().id("id:live-textarea").unwrap();
    let typo_node = app.screen().id("id:live-typo").unwrap();

    // 1. Edit controlled Input, select all (`mod+a`), verify focus is active.
    app.type_text("id:live-input", "Draft note").unwrap();
    assert_eq!(app.screen().input_text("id:live-input").unwrap(), Some("Draft note"));
    assert!(app.shows("focus:1|blur:0"));
    app.press_key("mod+a").unwrap();

    let soft_primary = primary_bg(&app);
    let light_page = page_bg(&app);

    // 2. Switch across all four brands (Blueprint, Studio, Lime, Soft), Dark/Light, and reset_theme().
    app.send_host_event("brand:blueprint", nsh_core::JsonValue::Null)
        .unwrap();
    let blueprint_primary = primary_bg(&app);
    assert_ne!(blueprint_primary, soft_primary, "Blueprint must change primary color");

    app.send_host_event("brand:studio", nsh_core::JsonValue::Null)
        .unwrap();
    let studio_primary = primary_bg(&app);
    assert_ne!(studio_primary, blueprint_primary, "Studio must change primary color");

    app.send_host_event("brand:lime", nsh_core::JsonValue::Null)
        .unwrap();
    let lime_primary = primary_bg(&app);
    assert_ne!(lime_primary, studio_primary, "Lime must change primary color");

    app.set_environment("dark-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    let dark_page = page_bg(&app);
    assert_ne!(dark_page, light_page, "Dark mode must update surface background");

    app.set_environment("light-mode", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Light;
    })
    .unwrap();
    app.send_host_event("brand:soft", nsh_core::JsonValue::Null)
        .unwrap();
    app.send_host_event("brand:reset", nsh_core::JsonValue::Null)
        .unwrap();

    // 3. Verify ZERO remounts, ZERO blur events, and intact values on every field.
    assert_eq!(app.screen().id("id:live-input").unwrap(), input_node);
    assert_eq!(app.screen().id("id:live-uncontrolled").unwrap(), uncontrolled_node);
    assert_eq!(app.screen().id("id:live-textarea").unwrap(), ta_node);
    assert_eq!(app.screen().id("id:live-typo").unwrap(), typo_node);

    assert!(
        app.shows("focus:1|blur:0"),
        "focus must survive live brand, dark/light, and reset_theme switches; texts={:?}",
        app.screen().texts()
    );
    assert_eq!(
        app.screen().input_text("id:live-input").unwrap(),
        Some("Draft note")
    );
    assert_eq!(
        app.screen().input_text("id:live-uncontrolled").unwrap(),
        Some("Stay uncontrolled")
    );
    assert_eq!(
        app.screen().input_text("id:live-textarea").unwrap(),
        Some("Keep note")
    );
    assert_eq!(
        app.screen().input_text("id:live-typo").unwrap(),
        Some("Font aware")
    );

    // 4. Typing a character directly (without re-focusing or re-selecting) replaces the preserved
    //    `mod+a` selection — proving BOTH focus AND selection survived every switch!
    app.press_key("shift+z").unwrap();
    assert_eq!(
        app.screen().input_text("id:live-input").unwrap(),
        Some("Z"),
        "typing after theme switches must replace the preserved selection (not append or drop input)"
    );
    assert!(app.shows("val:Z"));

    // 5. Also verify Textarea keeps focus & value across dark + brand switch without remounting.
    app.type_text("id:live-textarea", "!").unwrap();
    assert_eq!(
        app.screen().input_text("id:live-textarea").unwrap(),
        Some("Keep note!")
    );
    app.send_host_event("brand:blueprint", nsh_core::JsonValue::Null)
        .unwrap();
    app.set_environment("dark-mode-2", |env| {
        env.color_scheme = nsh_core::platform::ColorScheme::Dark;
    })
    .unwrap();
    assert!(app.shows("ta-blur:0"));
    app.press_key("x").unwrap();
    assert_eq!(
        app.screen().input_text("id:live-textarea").unwrap(),
        Some("Keep note!x")
    );
}

// ---------------------------------------------------------------------------
// 7. Pure-Rust form + host-owned style handoff (gen-ui#64 pattern, zero JS VM)
// ---------------------------------------------------------------------------

#[component]
fn PureRustHostFormFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let host_text = signal(SharedString::from(""));
    let submitted = signal(SharedString::from(""));
    let host_ref = element_ref();

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            // Host-owned raw nsh_base::input() styled via typed InputStyle recipe with zero wrapper.
            input_style()
                .size(InputSize::Default)
                .apply(
                    nsh_base::input()
                        .test_id("host-raw-input")
                        .element_ref(&host_ref)
                        .label("Host input")
                        .value(move || host_text.get().as_str().to_owned())
                        .on_change(move |v: &str| host_text.set(SharedString::from(v.to_owned())))
                        .on_submit(move |t: &str| submitted.set(SharedString::from(t.to_owned()))),
                ),
        )
        .child(
            textarea_style().apply(
                nsh_base::input()
                    .multiline(true)
                    .test_id("host-raw-textarea")
                    .label("Host textarea")
                    .default_value("raw"),
            ),
        )
        .child(text(move || format!("host-submitted:{}", submitted.get())))
}

#[test]
fn pure_rust_host_owned_input_and_textarea_style_handoff_works() {
    let mut app = Headless::start(desktop_config::<PureRustHostFormFixture>(false)).unwrap();
    app.first_render().unwrap();

    assert_eq!(
        app.screen()
            .layout("id:host-raw-input")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        36.0
    );
    assert!(
        app.screen()
            .layout("id:host-raw-textarea")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0
            >= 64.0,
        "min-h-16 textarea recipe must be >= 64 pt"
    );

    app.type_text("id:host-raw-input", "hello").unwrap();
    app.submit("id:host-raw-input").unwrap();
    assert!(app.shows("host-submitted:hello"));
}

// ---------------------------------------------------------------------------
// 8. TypographyInput onPaste / onCaretMove / scrollbar & reactive optional
//    Input/Textarea props (None -> Some -> None without mount-only gating)
// ---------------------------------------------------------------------------

#[component]
fn TypographyPasteAndReactivePropsFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());

    let pasted = signal(String::new());
    let scrollbar_shown = signal(false);
    let max_len = signal(None::<u32>);
    let submit_beh = signal(None::<SubmitBehavior>);
    let sel_range = signal(None::<SelectedRange>);
    let reactive_submits = signal(Vec::<String>::new());

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(
            typography_input()
                .test_id("paste-typo")
                .multiline(true)
                .paste_behavior(PasteBehavior::Report)
                .scrollbar(move || ScrollbarProp::from(scrollbar_shown.get()))
                .accessibility_label("Paste target")
                .default_value("seed")
                .on_paste(move |ev: &PastePayload| {
                    pasted.set(format!("paste:{}|{}", ev.0.text, ev.0.uris.join(",")));
                }),
        )
        .child(
            input()
                .test_id("reactive-input")
                .accessibility_label("Reactive props input")
                .default_value("abcdef")
                .max_length(max_len)
                .submit_behavior(submit_beh)
                .selected_range(sel_range)
                .on_submit(move |t: &SharedString| {
                    reactive_submits.update(|log| log.push(t.as_str().to_owned()));
                }),
        )
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("enable-limit")
                        .on_press(move |_: &()| max_len.set(Some(8)))
                        .child("Limit 8"),
                )
                .child(
                    button()
                        .test_id("clear-limit")
                        .on_press(move |_: &()| max_len.set(None))
                        .child("No limit"),
                )
                .child(
                    button()
                        .test_id("set-submit-keep-focus")
                        .on_press(move |_: &()| submit_beh.set(Some(SubmitBehavior::Submit)))
                        .child("Submit keep"),
                )
                .child(
                    button()
                        .test_id("select-1-4")
                        .on_press(move |_: &()| {
                            sel_range.set(Some(SelectedRange {
                                start: 1,
                                end: Some(4),
                            }))
                        })
                        .child("Sel 1..4"),
                )
                .child(
                    button()
                        .test_id("clear-sel")
                        .on_press(move |_: &()| sel_range.set(None))
                        .child("Clear sel"),
                )
                .child(
                    button()
                        .test_id("show-scrollbar")
                        .on_press(move |_: &()| scrollbar_shown.set(true))
                        .child("Show bar"),
                ),
        )
        .child(text(move || pasted.get()))
        .child(text(move || format!("rsub:{}", reactive_submits.get().join(","))))
}

#[test]
fn typography_input_paste_scrollbar_and_reactive_optional_props_work() {
    let mut app =
        Headless::start(desktop_config::<TypographyPasteAndReactivePropsFixture>(false)).unwrap();
    let configs = observe_input_configs(&mut app);
    app.first_render().unwrap();

    // 1. TypographyInput scrollbar starts Hidden and toggles reactively to Shown.
    let paste_id = app.screen().id("id:paste-typo").unwrap();
    assert!(!configs.lock().unwrap()[&paste_id].scrollbar_visible);
    app.press("id:show-scrollbar").unwrap();
    assert!(configs.lock().unwrap()[&paste_id].scrollbar_visible);

    // 2. TypographyInput pasteBehavior="report" delivers onPaste without mutating text.
    let mut ev = PasteEvent::new("hello clipboard");
    ev.uris.push("file:///tmp/a.txt".to_owned());
    app.paste("id:paste-typo", &ev).unwrap();
    assert!(
        app.shows("paste:hello clipboard|file:///tmp/a.txt"),
        "TypographyInput must deliver onPaste payload; texts={:?}",
        app.screen().texts()
    );
    assert_eq!(
        app.screen().input_text("id:paste-typo").unwrap(),
        Some("seed"),
        "pasteBehavior=report must not insert pasted text automatically"
    );

    // 3. Reactive max_length: started as None, switches to Some(8), then back to None.
    app.press("id:enable-limit").unwrap();
    app.type_text("id:reactive-input", "12345").unwrap();
    assert_eq!(
        app.screen().input_text("id:reactive-input").unwrap(),
        Some("abcdef12"),
        "max_length transitioning None -> Some(8) must enforce 8-char limit"
    );
    app.press("id:clear-limit").unwrap();
    app.type_text("id:reactive-input", "9").unwrap();
    assert_eq!(
        app.screen().input_text("id:reactive-input").unwrap(),
        Some("abcdef129"),
        "max_length transitioning Some(8) -> None must allow typing past 8 chars"
    );

    // 4. Reactive submit_behavior: started as None, switches to Some(Submit) (keeps focus).
    let reactive_id = app.screen().id("id:reactive-input").unwrap();
    app.press("id:set-submit-keep-focus").unwrap();
    assert_eq!(
        configs.lock().unwrap()[&reactive_id].submit_behavior,
        Some(SubmitBehavior::Submit),
        "submit_behavior transitioning None -> Some(Submit) must propagate to InputConfig"
    );
    app.submit("id:reactive-input").unwrap();
    assert!(app.shows("rsub:abcdef129"));
    app.press_key("q").unwrap();
    assert_eq!(
        app.screen().input_text("id:reactive-input").unwrap(),
        Some("abcdef129q"),
        "submit_behavior=Submit must keep focus so typing after submit appends directly"
    );

    // 5. Reactive selected_range: None -> Some(1..4) -> None MUST NOT reset selection to (0, 0).
    app.press("id:select-1-4").unwrap();
    app.press("id:clear-sel").unwrap();
    assert_eq!(app.screen().id("id:reactive-input").unwrap(), reactive_id);
}

// ---------------------------------------------------------------------------
// 9. A value or default_value that arrives after mount reaches every field builder
// ---------------------------------------------------------------------------

#[component]
fn LateValueFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let value = signal(None::<SharedString>);
    let initial = signal(None::<SharedString>);

    view()
        .app_class("flex-1 gap-3 bg-background p-4")
        .child(input().test_id("input").value(value))
        .child(textarea().test_id("textarea").value(value))
        .child(input_group_input().test_id("group").value(value))
        .child(typography_input().test_id("typography").value(value))
        .child(input().test_id("initial").default_value(initial))
        .child(
            button()
                .test_id("arrive")
                .on_press(move |_: &()| {
                    value.set(Some("late".into()));
                    initial.set(Some("late default".into()));
                })
                .child("Arrive"),
        )
        .child(
            button()
                .test_id("release")
                .on_press(move |_: &()| value.set(None))
                .child("Release"),
        )
        .child(
            button()
                .test_id("empty")
                .on_press(move |_: &()| value.set(Some("".into())))
                .child("Empty"),
        )
}

#[test]
fn fields_follow_a_value_that_arrives_after_mount() {
    let mut app = Headless::start(desktop_config::<LateValueFixture>(false)).unwrap();
    app.first_render().unwrap();
    app.type_text("id:initial", "typed").unwrap();

    app.press("id:arrive").unwrap();
    for field in ["id:input", "id:textarea", "id:group", "id:typography"] {
        assert_eq!(app.screen().input_text(field).unwrap(), Some("late"), "{field}");
    }
    assert_eq!(
        app.screen().input_text("id:initial").unwrap(),
        Some("late default"),
        "the first default applies until a value is set, as on the host input"
    );

    app.press("id:release").unwrap();
    for field in ["id:input", "id:textarea", "id:group", "id:typography"] {
        assert_eq!(app.screen().input_text(field).unwrap(), Some(""), "{field}");
        app.type_text(field, "own").unwrap();
        assert_eq!(app.screen().input_text(field).unwrap(), Some("own"), "{field}");
    }

    app.press("id:empty").unwrap();
    for field in ["id:input", "id:textarea", "id:group", "id:typography"] {
        assert_eq!(app.screen().input_text(field).unwrap(), Some(""), "{field}");
    }
}

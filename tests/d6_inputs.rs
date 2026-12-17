//! Headless Rust D6 input controls (`nsh-testing` with `default-features = false`, ZERO QuickJS).
//!
//! `Slider` (one value and a range, drag, keys, disabled, vertical recipes) and `NumberInput`
//! (typing, keys, both button layouts, `min` / `max`, prefix and suffix, recipes), styled by NSH
//! Design over `nsh-base`'s behavior.

use std::time::Duration;

use nsh_core::geometry::Axis;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    DesignStyle, DesignTokens, InputSize, SLIDER_RANGE_CLASS, SliderValue, apply_design_theme,
    number_input, number_input_box, number_input_button_classes, number_input_text_classes, slider,
    slider_indicator_classes, slider_style, slider_thumb_classes, slider_track_classes,
};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless, windowed_root};

fn config<C: Component>(os: Os) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(600.0), px(800.0));
    config.environment.os = os;
    config.environment.idiom = Idiom::Desktop;
    config
}

fn show(value: SliderValue) -> String {
    match value {
        SliderValue::Single(v) => format!("{v}"),
        SliderValue::Range(a, b) => format!("{a}-{b}"),
    }
}

fn layout(app: &Headless, selector: &str) -> (f32, f32, f32, f32) {
    let l = app
        .screen()
        .layout(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("missing layout for {selector}"));
    (
        l.bounds.origin.x.0,
        l.bounds.origin.y.0,
        l.bounds.size.width.0,
        l.bounds.size.height.0,
    )
}

// ---------------------------------------------------------------------------
// 1. Registry and recipes
// ---------------------------------------------------------------------------

#[test]
fn native_module_web_split_includes_slider_and_number_input() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    assert_eq!(split.0, "nsh-design/native");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in ["Slider", "NumberInput"] {
        assert!(
            parts.contains(&expected),
            "missing `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn slider_and_number_input_recipes_match_their_contracts() {
    assert!(slider_track_classes(Axis::Horizontal).contains("h-5 w-full"));
    assert!(slider_track_classes(Axis::Vertical).contains("w-5 h-full"));
    assert!(slider_indicator_classes(Axis::Horizontal).contains("h-1.5"));
    assert!(slider_indicator_classes(Axis::Vertical).contains("w-1.5"));
    assert_eq!(SLIDER_RANGE_CLASS, "rounded-full bg-primary");
    let thumb = slider_thumb_classes();
    for part in [
        "size-4",
        "border-primary",
        "focus-visible:ring-4",
        "data-dragging:ring-4",
    ] {
        assert!(thumb.contains(part), "{part} missing from {thumb}");
    }
    let vertical = slider_style().vertical(true);
    assert_eq!(vertical.track_class(), slider_track_classes(Axis::Vertical));
    assert_eq!(
        vertical.indicator_class(),
        slider_indicator_classes(Axis::Vertical)
    );
    assert_eq!(vertical.thumb_class(), thumb);

    let field = number_input_box(InputSize::Default, false, false);
    assert!(field.contains("h-9") && field.contains("border-input"));
    assert!(field.contains("focus-within:ring-[3px]"));
    let small_invalid = number_input_box(InputSize::Sm, true, true);
    assert!(small_invalid.contains("h-8"));
    assert!(small_invalid.contains("border-destructive"));
    assert!(small_invalid.contains("opacity-50"));
    assert!(number_input_text_classes(false).contains("text-center"));
    assert!(!number_input_text_classes(true).contains("text-center"));
    assert!(number_input_text_classes(false).contains("tabular-nums"));
    assert!(number_input_button_classes(InputSize::Default, false).contains("w-9"));
    assert!(number_input_button_classes(InputSize::Sm, false).contains("w-8"));
    assert!(number_input_button_classes(InputSize::Default, true).contains("w-7"));
}

// ---------------------------------------------------------------------------
// 2. Slider
// ---------------------------------------------------------------------------

#[component]
fn SliderFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let volume = signal(SliderValue::Single(40.0));
    let changes = signal(Vec::<String>::new());
    let ends = signal(Vec::<String>::new());
    let price = signal(SliderValue::Range(20.0, 60.0));
    let muted = signal(SliderValue::Single(30.0));
    view()
        .app_class("gap-6 p-0")
        .child(
            view().w(px(200.0)).child(
                slider()
                    .test_id("volume")
                    .value(move || Some(volume.get()))
                    .step(5.0)
                    .accessibility_label("Volume")
                    .on_change(move |v: &SliderValue| {
                        volume.set(*v);
                        changes.update(|c| c.push(show(*v)));
                    })
                    .on_change_end(move |v: &SliderValue| ends.update(|c| c.push(show(*v)))),
            ),
        )
        .child(
            view().w(px(200.0)).child(
                slider()
                    .test_id("price")
                    .value(move || Some(price.get()))
                    .step(5.0)
                    .accessibility_label("High")
                    .start_accessibility_label("Low")
                    .on_change(move |v: &SliderValue| price.set(*v)),
            ),
        )
        .child(
            view().w(px(200.0)).child(
                slider()
                    .test_id("muted")
                    .value(move || Some(muted.get()))
                    .disabled(true)
                    .accessibility_label("Muted")
                    .on_change(move |v: &SliderValue| muted.set(*v)),
            ),
        )
        .child(text(move || format!("Volume {}", show(volume.get()))))
        .child(text(move || {
            format!("Changes {}", changes.get().join(", "))
        }))
        .child(text(move || format!("Ends {}", ends.get().join(", "))))
        .child(text(move || format!("Price {}", show(price.get()))))
        .child(text(move || format!("Muted {}", show(muted.get()))))
}

#[test]
fn slider_drags_on_the_step_reports_one_end_and_keeps_a_ranges_thumbs_apart() {
    let mut app = Headless::start(config::<SliderFixture>(Os::Linux)).expect("start slider");
    app.wait_for("text:Ends").unwrap();

    // The 20 pt track fills its 200 pt column; three single thumbs and a range's two.
    let (_, _, w, h) = layout(&app, "id:volume");
    assert_eq!(w, 200.0);
    assert!(
        h >= 20.0,
        "track is at least the 20 pt touch height, got {h}"
    );
    assert_eq!(app.screen().count("role:adjustable").unwrap(), 4);

    // 40 pt of 200: a fifth of 0..100, by steps of 5.
    app.drag(
        "label:Volume",
        point(px(40.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Volume 60").unwrap();
    app.wait_for("text:Changes 45, 50, 55, 60").unwrap();
    app.wait_for("text:Ends 60").unwrap();

    // Tab reaches the thumb; keys move it by one step.
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Volume 65").unwrap();
    app.press_key("left").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("text:Volume 55").unwrap();

    // A range: the start stops at the end.
    app.drag(
        "label:Low",
        point(px(150.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Price 60-60").unwrap();

    // Disabled: the drag changes nothing.
    app.drag(
        "label:Muted",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.idle(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Muted 30"));
}

// ---------------------------------------------------------------------------
// 3. NumberInput
// ---------------------------------------------------------------------------

#[component]
fn NumberInputFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let qty = signal(Some(5.0_f64));
    let price = signal(Some(10.0_f64));
    let log = signal(Vec::<String>::new());
    view()
        .app_class("gap-6 p-0")
        .child(
            view().w(px(200.0)).child(
                number_input()
                    .test_id("qty")
                    .value(move || qty.get())
                    .min(Some(0.0))
                    .max(Some(8.0))
                    .accessibility_label("Quantity")
                    .on_change(move |v: &Option<f64>| qty.set(*v))
                    .on_submit(move |v: &Option<f64>| {
                        log.update(|l| l.push(format!("submit {v:?}")))
                    })
                    .on_focus(move |_: &()| log.update(|l| l.push("focus".into())))
                    .on_blur(move |_: &()| log.update(|l| l.push("blur".into()))),
            ),
        )
        .child(
            view().w(px(200.0)).child(
                number_input()
                    .test_id("price")
                    .value(move || price.get())
                    .step(0.5)
                    .size(InputSize::Sm)
                    .controls_right(true)
                    .prefix("$")
                    .suffix("USD")
                    .accessibility_label("Price")
                    .on_change(move |v: &Option<f64>| price.set(*v)),
            ),
        )
        .child(text(move || format!("Qty {:?}", qty.get())))
        .child(text(move || format!("Price {:?}", price.get())))
        .child(text(move || format!("Log {}", log.get().join(", "))))
}

#[test]
fn number_input_types_steps_with_keys_and_both_button_layouts_and_holds_to_min_max() {
    let mut app =
        Headless::start(config::<NumberInputFixture>(Os::MacOs)).expect("start number input");
    app.wait_for("text:Log").unwrap();
    assert_eq!(app.screen().count("role:spinbutton").unwrap(), 2);

    // Input heights follow `size`: 36 pt default, 32 pt sm.
    assert_eq!(layout(&app, "id:qty").3, 36.0);
    assert_eq!(layout(&app, "id:price").3, 32.0);

    // Prefix and suffix render as text beside the number.
    assert!(app.shows("$"));
    assert!(app.shows("USD"));
    assert_eq!(
        app.screen().input_text("label:Quantity").unwrap(),
        Some("5")
    );

    // Side buttons: minus before the number, plus after it.
    let (fx, _, fw, _) = layout(&app, "id:qty");
    let (minus_x, ..) = layout(&app, "id:qty >> id:decrement");
    let (plus_x, ..) = layout(&app, "id:qty >> id:increment");
    assert!(minus_x < fx + fw / 2.0 && plus_x > fx + fw / 2.0);
    app.press("id:qty >> id:increment").unwrap();
    app.wait_for("text:Qty Some(6.0)").unwrap();
    app.press("id:qty >> id:decrement").unwrap();
    app.press("id:qty >> id:decrement").unwrap();
    app.wait_for("text:Qty Some(4.0)").unwrap();

    // Keys step while the field edits; the maximum holds.
    app.type_text("label:Quantity", "").unwrap();
    app.press_key("pageup").unwrap();
    app.wait_for("text:Qty Some(8.0)").unwrap();
    // Enter submits and leaves the field.
    app.press_key("enter").unwrap();
    app.wait_for("text:Log focus, submit Some(8.0), blur")
        .unwrap();

    // Stacked controls on the right: the increment above the decrement, by 0.5.
    let (px_, _, pw, _) = layout(&app, "id:price");
    let (up_x, up_y, ..) = layout(&app, "id:price >> id:increment");
    let (down_x, down_y, ..) = layout(&app, "id:price >> id:decrement");
    assert!(up_x > px_ + pw / 2.0 && down_x > px_ + pw / 2.0);
    assert!(
        up_y < down_y,
        "increment {up_y} sits above decrement {down_y}"
    );
    app.press("id:price >> id:increment").unwrap();
    app.wait_for("text:Price Some(10.5)").unwrap();
    app.press("id:price >> id:decrement").unwrap();
    app.press("id:price >> id:decrement").unwrap();
    app.wait_for("text:Price Some(9.5)").unwrap();
}

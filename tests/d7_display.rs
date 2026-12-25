//! Headless Rust D7 display controls (`nsh-testing` with `default-features = false`, ZERO
//! QuickJS): `Rating` (presses, keys, controlled and not, read-only, disabled),
//! `ProgressCircle` (value, sizes, indeterminate), `Stepper` (states, presses, the current
//! step), `Tag` (variants, icon, close), `DescriptionList` (pairs, columns, rules), `Link`
//! (role, open, press) and `CopyButton` (the clipboard, the check, its labels).

use std::time::Duration;

use nsh_core::AccessibilityCurrent;
use nsh_core::geometry::Axis;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    DescriptionListItem, DescriptionListLayout, DesignStyle, DesignTokens, LinkOpenWith,
    LinkVariant, ProgressCircleSize, StepState, StepperItem, TagVariant, apply_design_theme, badge,
    copy_button, copy_button_icon, description_list, description_list_item_classes, link,
    link_classes, progress_circle, progress_circle_spin_classes, rating, rating_press_value,
    rating_value_text, stepper, stepper_marker_classes, stepper_step_label, tag, tag_classes,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(600.0), px(900.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config
}

macro_rules! node {
    ($app:expr, $selector:expr) => {
        $app.screen()
            .accessibility(Some($selector))
            .unwrap()
            .unwrap_or_else(|| panic!("nothing at {}", $selector))
    };
}

fn side(app: &Headless, selector: &str) -> (f32, f32) {
    let l = app.screen().layout(selector).unwrap().unwrap();
    (l.bounds.size.width.0, l.bounds.size.height.0)
}

#[test]
fn native_module_web_split_includes_the_display_controls() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Rating",
        "ProgressCircle",
        "Stepper",
        "Tag",
        "DescriptionList",
        "Link",
        "CopyButton",
    ] {
        assert!(
            parts.contains(&expected),
            "missing `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn display_recipes_match_their_contracts() {
    // Rating: a press on the last filled star clears it; any other sets that star.
    assert_eq!(rating_press_value(3, 5), 5);
    assert_eq!(rating_press_value(3, 1), 1);
    assert_eq!(rating_press_value(3, 3), 2);
    assert_eq!(rating_value_text(2, 5), "2 of 5");
    // ProgressCircle: the spin goes under reduced motion.
    assert!(progress_circle_spin_classes(false).contains("animate-spin"));
    assert!(!progress_circle_spin_classes(true).contains("animate-spin"));
    assert_eq!(ProgressCircleSize::Lg.side(), 64.0);
    // Stepper: states and their markers.
    assert_eq!(StepState::of(0, 1), StepState::Completed);
    assert_eq!(StepState::of(1, 1), StepState::Current);
    assert_eq!(StepState::of(2, 1), StepState::Upcoming);
    assert!(stepper_marker_classes(StepState::Completed).contains("bg-primary"));
    assert!(stepper_marker_classes(StepState::Current).contains("border-primary"));
    assert!(stepper_marker_classes(StepState::Upcoming).contains("bg-secondary"));
    assert_eq!(
        stepper_step_label("Ship", 1, 4, StepState::Current),
        "Ship, step 2 of 4, current"
    );
    // Tag: bordered, 6 pt corners, unlike Badge's borderless pill.
    for variant in TagVariant::ALL {
        let class = tag_classes(variant);
        assert!(
            class.contains("rounded-md") && class.contains("border"),
            "{class}"
        );
        assert!(!class.contains("rounded-full"), "{class}");
    }
    assert!(tag_classes(TagVariant::Success).contains("bg-success/10"));
    // DescriptionList: rules between the pairs only.
    let one = description_list_item_classes(DescriptionListLayout::Vertical, 1, true, 1, 2);
    let has = |token: &str| one.split_whitespace().any(|t| t == token);
    assert!(!has("border-b") && !has("border-r"), "{one}");
    let first = description_list_item_classes(DescriptionListLayout::Horizontal, 2, true, 0, 3);
    assert!(first.split_whitespace().any(|t| t == "border-r"), "{first}");
    // Link: the link color, underlined under the pointer; muted turns to the foreground.
    let brand = nsh_design::ControlDefaults::default().status_text().accent;
    assert!(link_classes(LinkVariant::Default, false).contains(brand));
    assert!(link_classes(LinkVariant::Default, false).contains("hover:underline"));
    assert!(link_classes(LinkVariant::Muted, true).contains("hover:text-foreground"));
    // CopyButton: the glyphs.
    assert_eq!(copy_button_icon(false), "copy");
    assert_eq!(copy_button_icon(true), "check");
}

// ---------------------------------------------------------------------------
// Rating
// ---------------------------------------------------------------------------

#[component]
fn RatingFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let score = signal(3_u32);
    let last = signal(None::<u32>);
    view()
        .app_class("gap-6 p-4")
        .child(
            rating()
                .test_id("rate")
                .star_test_id("rate-star")
                .accessibility_label("Quality")
                .value(move || Some(score.get()))
                .on_change(move |v: &u32| score.set(*v)),
        )
        .child(
            rating()
                .test_id("free")
                .star_test_id("free-star")
                .accessibility_label("Service")
                .max(10)
                .default_value(4)
                .on_change(move |v: &u32| last.set(Some(*v))),
        )
        .child(
            rating()
                .test_id("shown")
                .star_test_id("shown-star")
                .accessibility_label("Score")
                .value(Some(2))
                .readonly(true),
        )
        .child(
            rating()
                .test_id("off")
                .star_test_id("off-star")
                .accessibility_label("Off")
                .default_value(1)
                .disabled(true),
        )
        .child(text(move || format!("Score {}", score.get())))
        .child(text(move || {
            format!("Last {}", last.get().map_or("-".into(), |v| v.to_string()))
        }))
}

#[test]
fn rating_takes_presses_and_keys_and_keeps_its_own_value_when_uncontrolled() {
    let mut app = Headless::start(config::<RatingFixture>()).expect("start rating");
    app.wait_for("text:Score 3").unwrap();
    let rate = node!(app, "id:rate");
    assert_eq!(rate.role, Some(AccessibilityRole::Adjustable));
    assert_eq!(rate.label.as_deref(), Some("Quality"));
    assert_eq!(rate.value.as_deref(), Some("3 of 5"));
    assert_eq!(app.screen().count("id:rate-star-5").unwrap(), 1);
    assert_eq!(app.screen().count("id:rate-star-6").unwrap(), 0);
    assert_eq!(side(&app, "id:rate-star-1"), (24.0, 24.0));

    // A press sets that star; again on the last filled one clears it.
    app.press("id:rate-star-5").unwrap();
    app.wait_for("text:Score 5").unwrap();
    app.press("id:rate-star-5").unwrap();
    app.wait_for("text:Score 4").unwrap();
    app.press("id:rate-star-1").unwrap();
    app.wait_for("text:Score 1").unwrap();
    assert_eq!(node!(app, "id:rate").value.as_deref(), Some("1 of 5"));

    // Keys while focused: Right raises, Left lowers, End and Home go to the ends.
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Score 2").unwrap();
    app.press_key("end").unwrap();
    app.wait_for("text:Score 5").unwrap();
    app.press_key("right").unwrap();
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Score 5"), "End stays at max");
    app.press_key("left").unwrap();
    app.wait_for("text:Score 4").unwrap();
    app.press_key("home").unwrap();
    app.wait_for("text:Score 0").unwrap();

    // Uncontrolled: it keeps its own value and reports it.
    assert_eq!(node!(app, "id:free").value.as_deref(), Some("4 of 10"));
    app.press("id:free-star-8").unwrap();
    app.wait_for("text:Last 8").unwrap();
    assert_eq!(node!(app, "id:free").value.as_deref(), Some("8 of 10"));
}

#[test]
fn rating_read_only_and_disabled_take_no_changes() {
    let mut app = Headless::start(config::<RatingFixture>()).expect("start rating");
    app.wait_for("text:Score 3").unwrap();
    assert_eq!(node!(app, "id:shown").value.as_deref(), Some("2 of 5"));
    assert!(app.press("id:shown-star-4").is_err());
    let off = node!(app, "id:off");
    assert!(off.disabled);
    assert!(app.press("id:off-star-3").is_err());
    app.idle(Duration::from_millis(30)).unwrap();
    assert_eq!(node!(app, "id:shown").value.as_deref(), Some("2 of 5"));
    assert_eq!(node!(app, "id:off").value.as_deref(), Some("1 of 5"));
}

// ---------------------------------------------------------------------------
// ProgressCircle
// ---------------------------------------------------------------------------

#[component]
fn ProgressCircleFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let value = signal(40.0_f32);
    view()
        .app_class("gap-6 p-4")
        .child(
            progress_circle()
                .test_id("ring")
                .accessibility_label("Upload")
                .value(move || value.get())
                .label(move || Some(SharedString::from(format!("{}%", value.get()))))
                .size(ProgressCircleSize::Lg),
        )
        .child(
            progress_circle()
                .test_id("small")
                .size(ProgressCircleSize::Sm)
                .value(150.0),
        )
        .child(
            progress_circle()
                .test_id("busy")
                .accessibility_label("Connecting")
                .indeterminate(true),
        )
        .child(
            view()
                .test_id("more")
                .on_press(move |_: &()| value.set(75.0))
                .child(text("More")),
        )
}

#[test]
fn progress_circle_reports_its_value_sizes_and_busy_state() {
    let mut app = Headless::start(config::<ProgressCircleFixture>()).expect("start ring");
    app.wait_for("text:40%").unwrap();
    let ring = node!(app, "id:ring");
    assert_eq!(ring.role, Some(AccessibilityRole::Progressbar));
    assert_eq!(ring.label.as_deref(), Some("Upload"));
    assert!(!ring.busy);
    assert_eq!(side(&app, "id:ring"), (64.0, 64.0));
    assert_eq!(side(&app, "id:small"), (24.0, 24.0));
    assert_eq!(side(&app, "id:busy"), (40.0, 40.0));
    assert!(node!(app, "id:busy").busy);

    app.press("id:more").unwrap();
    app.wait_for("text:75%").unwrap();
}

// ---------------------------------------------------------------------------
// Stepper
// ---------------------------------------------------------------------------

#[component]
fn StepperFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let at = signal(1_u32);
    let items = vec![
        StepperItem::new("Account").description("Your details"),
        StepperItem::new("Shipping"),
        StepperItem::new("Payment"),
        StepperItem::new("Review"),
    ];
    view()
        .app_class("gap-8 p-4")
        .child(
            stepper()
                .test_id("flow")
                .step_test_id("flow-step")
                .items(items.clone())
                .current(move || at.get())
                .clickable(true)
                .on_select(move |i: &u32| at.set(*i)),
        )
        .child(
            stepper()
                .test_id("still")
                .accessibility_label("Order")
                .items(items)
                .current(2)
                .orientation(Axis::Vertical),
        )
        .child(text(move || format!("At {}", at.get())))
}

#[test]
fn stepper_marks_each_step_and_reports_presses() {
    let mut app = Headless::start(config::<StepperFixture>()).expect("start stepper");
    app.wait_for("text:At 1").unwrap();
    assert!(app.shows("Your details"));
    assert_eq!(node!(app, "id:flow").label.as_deref(), Some("Steps"));
    let done = node!(app, "id:flow-step-0");
    assert_eq!(done.role, Some(AccessibilityRole::Button));
    assert_eq!(
        done.label.as_deref(),
        Some("Account, step 1 of 4, completed")
    );
    let current = node!(app, "id:flow-step-1");
    assert_eq!(current.current, Some(AccessibilityCurrent::Step));
    assert_eq!(
        node!(app, "id:flow-step-3").label.as_deref(),
        Some("Review, step 4 of 4, upcoming")
    );
    assert_eq!(app.screen().count("role:button").unwrap(), 4);

    app.press("id:flow-step-3").unwrap();
    app.wait_for("text:At 3").unwrap();
    assert_eq!(
        node!(app, "id:flow-step-3").current,
        Some(AccessibilityCurrent::Step)
    );
    assert_eq!(
        node!(app, "id:flow-step-1").label.as_deref(),
        Some("Shipping, step 2 of 4, completed")
    );

    // A stepper that only shows: no buttons, the current step still marked.
    let order = node!(app, "id:still");
    assert_eq!(order.label.as_deref(), Some("Order"));
    let payment = node!(app, "label:Payment, step 3 of 4, current");
    assert_eq!(payment.current, Some(AccessibilityCurrent::Step));
    assert_ne!(payment.role, Some(AccessibilityRole::Button));
}

// ---------------------------------------------------------------------------
// Tag
// ---------------------------------------------------------------------------

#[component]
fn TagFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let shown = signal(true);
    view()
        .app_class("gap-4 p-4")
        .child(when(
            move || shown.get(),
            move || {
                tag()
                    .test_id("filter")
                    .variant(TagVariant::Success)
                    .icon("check")
                    .closable(true)
                    .close_label("Remove Rust")
                    .close_test_id("filter-close")
                    .on_close(move || shown.set(false))
                    .child("Rust")
            },
        ))
        .child(
            tag()
                .test_id("plain")
                .variant(TagVariant::Outline)
                .child("Draft"),
        )
        .child(
            tag()
                .test_id("locked")
                .closable(true)
                .close_label("Remove locked")
                .disabled(true)
                .child("Locked"),
        )
        .child(badge().badge_test_id("pill").child("Badge"))
        .child(
            view()
                .test_id("tag-row")
                .app_class("h-8 flex-row items-center justify-between")
                .child(text("Filter"))
                .child(tag().test_id("tag-centered").child("Beta")),
        )
        .child(text(move || format!("Shown {}", shown.get())))
}

#[test]
fn tag_shows_its_words_and_closes_and_stays_apart_from_badge() {
    let mut app = Headless::start(config::<TagFixture>()).expect("start tag");
    app.wait_for("text:Shown true").unwrap();
    assert!(app.shows("Rust"));
    assert!(app.shows("Draft"));
    // 24 pt high with 6 pt corners and a border; Badge is a 20 pt pill.
    // Both stay compact in flex-col, and Tag centers vertically in `h-8 flex-row items-center`.
    let style = app.screen().view_style("id:plain").unwrap().unwrap();
    let (plain_w, plain_h) = side(&app, "id:plain");
    assert_eq!(plain_h, 24.0);
    assert!(plain_w < 200.0);
    assert_eq!(style.corner_radii[0].0, 6.0);
    assert_eq!(style.border_widths[0].0, 1.0);
    assert_eq!(side(&app, "id:pill").1, 20.0);
    let row_bounds = app.screen().layout("id:tag-row").unwrap().unwrap().bounds;
    assert_eq!(row_bounds.size.height.0, 32.0);
    let centered_bounds = app
        .screen()
        .layout("id:tag-centered")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(centered_bounds.origin.y.0 - row_bounds.origin.y.0, 4.0);
    assert_eq!(app.screen().count("role:button").unwrap(), 2);
    assert!(app.press("role:button[Remove locked]").is_err());

    app.press("role:button[Remove Rust]").unwrap();
    app.wait_for("text:Shown false").unwrap();
    app.wait_for_gone("text:Rust", Duration::from_secs(5))
        .unwrap();
}

// ---------------------------------------------------------------------------
// DescriptionList
// ---------------------------------------------------------------------------

#[component]
fn DescriptionListFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let items = vec![
        DescriptionListItem::new("Plan", "Pro"),
        DescriptionListItem::new("Seats", "12"),
        DescriptionListItem::new("Renews", "Jan 1"),
    ];
    view()
        .app_class("w-full gap-6 p-4")
        .child(description_list().test_id("one").items(items.clone()))
        .child(
            description_list()
                .test_id("grid")
                .items(items)
                .columns(3)
                .layout(DescriptionListLayout::Vertical)
                .bordered(true),
        )
}

#[test]
fn description_list_reads_each_pair_and_lays_out_columns() {
    let mut app = Headless::start(config::<DescriptionListFixture>()).expect("start list");
    app.wait_for("text:Pro").unwrap();
    assert!(app.shows("Plan"));
    assert_eq!(app.screen().count("label:Plan: Pro").unwrap(), 2);
    assert_eq!(app.screen().count("label:Seats: 12").unwrap(), 2);
    let one = app.screen().layout("id:one").unwrap().unwrap();
    let grid = app.screen().layout("id:grid").unwrap().unwrap();
    // One column stacks the three pairs; three columns put them in one row.
    assert!(one.bounds.size.height.0 > grid.bounds.size.height.0 * 0.9);
    let bordered = app.screen().view_style("id:grid").unwrap().unwrap();
    assert_eq!(bordered.border_widths[0].0, 1.0);
}

// ---------------------------------------------------------------------------
// Link
// ---------------------------------------------------------------------------

#[component]
fn LinkFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let opened = signal(SharedString::from("-"));
    let presses = signal(0_u32);
    view()
        .app_class("gap-4 p-4")
        .child(
            link()
                .test_id("docs")
                .href("/docs")
                .open_with(LinkOpenWith::App)
                .on_open(move |href: &SharedString| opened.set(href.clone()))
                .on_press(move || presses.update(|n| *n += 1))
                .child("Read the docs"),
        )
        .child(
            link()
                .test_id("away")
                .href("https://example.com")
                .open_with(LinkOpenWith::App)
                .variant(LinkVariant::Muted)
                .external(true)
                .accessibility_label("Example site")
                .child("example.com"),
        )
        .child(
            link()
                .test_id("off")
                .href("/off")
                .disabled(true)
                .child("Gone"),
        )
        .child(text(move || {
            format!("Opened {} {}", opened.get(), presses.get())
        }))
}

#[test]
fn link_has_the_link_role_and_reports_open_and_press() {
    let mut app = Headless::start(config::<LinkFixture>()).expect("start link");
    app.wait_for("text:Opened - 0").unwrap();
    assert_eq!(app.screen().count("role:link").unwrap(), 3);
    assert_eq!(node!(app, "id:away").label.as_deref(), Some("Example site"));
    assert!(node!(app, "id:off").disabled);
    assert!(app.press("id:off").is_err());

    app.press("role:link[Read the docs]").unwrap();
    app.wait_for("text:Opened /docs 1").unwrap();
    // Return opens it from the keyboard too.
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Opened /docs 2").unwrap();
}

// ---------------------------------------------------------------------------
// CopyButton
// ---------------------------------------------------------------------------

#[component]
fn CopyButtonFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let copied = signal(SharedString::from("-"));
    view()
        .app_class("gap-4 p-4")
        .child(
            copy_button()
                .test_id("copy")
                .value("sk-demo-123")
                .on_copy(move |v: &SharedString| copied.set(v.clone())),
        )
        .child(
            copy_button()
                .test_id("named")
                .value("x")
                .label("Copy key")
                .copied_label("Key copied")
                .compact(true),
        )
        .child(copy_button().test_id("off").value("y").disabled(true))
        .child(text(move || format!("Copied {}", copied.get())))
}

#[test]
fn copy_button_puts_the_value_on_the_clipboard_and_shows_copied_for_a_moment() {
    let mut app = Headless::start(config::<CopyButtonFixture>()).expect("start copy");
    app.wait_for("text:Copied -").unwrap();
    assert_eq!(node!(app, "id:copy").label.as_deref(), Some("Copy"));
    assert_eq!(side(&app, "id:copy"), (44.0, 44.0));
    assert_eq!(side(&app, "id:named"), (36.0, 36.0));
    assert!(app.press("id:off").is_err());

    app.press("id:copy").unwrap();
    app.wait_for("text:Copied sk-demo-123").unwrap();
    assert_eq!(app.screen().clipboard(), Some("sk-demo-123"));
    app.wait_for("role:button[Copied]").unwrap();
    // The check goes back to the copy glyph after two seconds.
    app.wait_for_gone("role:button[Copied]", Duration::from_secs(5))
        .unwrap();
    assert_eq!(node!(app, "id:copy").label.as_deref(), Some("Copy"));

    app.press("id:named").unwrap();
    app.wait_for("role:button[Key copied]").unwrap();
    assert_eq!(app.screen().clipboard(), Some("x"));
}

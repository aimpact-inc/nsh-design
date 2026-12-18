//! Headless Rust D7 pickers (`nsh-testing` with `default-features = false`, ZERO QuickJS):
//! `Calendar`, `DatePicker`, `TimeField`, `Combobox`, `Command` / `CommandDialog`, `Tree` and
//! `ColorPicker`, styled by NSH Design over `nsh-base`'s behavior.

use std::time::Duration;

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    CALENDAR_CLASS, CALENDAR_MONTH_NAMES, COMMAND_SEARCH_BAR_CLASS, CalendarMonth, CalendarValue,
    ColorFormat, CommandItem, Date, DatePickerValue, DateTime, DesignStyle, DesignTokens,
    HourCycle, InputSize, PickedDate, SelectItem, TIME_FIELD_SEGMENT_CLASS, TimeOfDay,
    TimePrecision, TreeItem, apply_design_theme, calendar, calendar_day_classes,
    calendar_item_classes, calendar_nav_classes, color_picker, color_picker_swatch_classes,
    combobox, combobox_box, command, command_dialog, command_item_classes, date_picker,
    date_picker_box, format_picked_date, time_field, time_field_box, tree, tree_chevron_classes,
    tree_item_classes,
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

fn show_date(date: Date) -> String {
    match date {
        Date::Single(d) => d.map(|d| d.to_string()).unwrap_or_else(|| "none".into()),
        Date::Range(a, b) => format!(
            "{}..{}",
            a.map(|d| d.to_string()).unwrap_or_default(),
            b.map(|d| d.to_string()).unwrap_or_default()
        ),
    }
}

fn month(iso: &str) -> CalendarMonth {
    CalendarMonth(iso.parse().expect("an ISO date"))
}

// ---------------------------------------------------------------------------
// 1. Registry and recipes
// ---------------------------------------------------------------------------

#[test]
fn native_module_web_split_includes_the_pickers() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in [
        "Calendar",
        "DatePicker",
        "TimeField",
        "Combobox",
        "Command",
        "CommandDialog",
        "Tree",
        "ColorPicker",
    ] {
        assert!(
            parts.contains(&expected),
            "missing `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn picker_recipes_match_their_contracts() {
    assert!(CALENDAR_CLASS.contains("rounded-lg border"));
    assert_eq!(CALENDAR_MONTH_NAMES[11], "December");
    let day = calendar_day_classes();
    for part in [
        "size-8",
        "group-selected:bg-primary",
        "group-data-today:ring-1",
        "group-data-outside:text-muted-foreground",
        "group-disabled:opacity-50",
    ] {
        assert!(day.contains(part), "{part} missing from {day}");
    }
    assert!(calendar_item_classes().contains("data-range-middle:bg-accent"));
    assert!(calendar_nav_classes().contains("size-7"));

    let field = date_picker_box(InputSize::Default, false, false);
    assert!(field.contains("h-9") && field.contains("border-input"));
    assert!(field.contains("focus-within:ring-[3px]"));
    assert!(date_picker_box(InputSize::Sm, true, true).contains("border-destructive"));
    let dec = DateTime::Single(Some("2026-12-18T09:30:00".parse().unwrap()));
    assert_eq!(
        format_picked_date(&dec, None, None, HourCycle::H23).as_deref(),
        Some("Dec 18, 2026")
    );
    assert_eq!(
        format_picked_date(&dec, None, Some(TimePrecision::Minute), HourCycle::H12).as_deref(),
        Some("Dec 18, 2026 09:30 AM")
    );
    let span = DateTime::Range(
        Some("2026-12-01T00:00:00".parse().unwrap()),
        Some("2026-12-05T00:00:00".parse().unwrap()),
    );
    assert_eq!(
        format_picked_date(&span, Some("%m/%d"), None, HourCycle::H23).as_deref(),
        Some("12/01 - 12/05")
    );

    assert!(time_field_box(InputSize::Sm, false, false).contains("h-8"));
    assert!(TIME_FIELD_SEGMENT_CLASS.contains("focus:bg-accent"));
    assert!(TIME_FIELD_SEGMENT_CLASS.contains("tabular-nums"));
    assert!(combobox_box(InputSize::Default, true, false).contains("border-destructive"));
    assert!(COMMAND_SEARCH_BAR_CLASS.contains("border-b"));
    assert!(command_item_classes().contains("focus:bg-accent"));
    assert!(tree_item_classes().contains("selected:bg-accent"));
    assert!(tree_chevron_classes().contains("group-aria-expanded:rotate-90"));
    assert!(tree_chevron_classes().contains("motion-reduce:transition-none"));
    assert!(color_picker_swatch_classes().contains("selected:ring-2"));
}

// ---------------------------------------------------------------------------
// 2. Calendar
// ---------------------------------------------------------------------------

#[component]
fn CalendarFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let picked = signal(Date::Single(Some("2026-12-18".parse().unwrap())));
    let stay = signal(Date::Range(None, None));
    let starts = signal(Vec::<String>::new());
    view()
        .app_class("gap-4 p-0 items-start")
        .child(
            calendar()
                .test_id("cal")
                .value(move || CalendarValue::Controlled(picked.get()))
                .min(Some(month("2026-12-03")))
                .max(Some(month("2027-01-20")))
                .on_change(move |d: &Date| picked.set(*d)),
        )
        .child(
            calendar()
                .test_id("stay")
                .range(true)
                .default_month(Some(month("2026-11-01")))
                .on_change(move |d: &Date| stay.set(*d))
                .on_change_start(move |d: &Date| starts.update(|s| s.push(show_date(*d)))),
        )
        .child(text(move || format!("Picked {}", show_date(picked.get()))))
        .child(text(move || format!("Stay {}", show_date(stay.get()))))
        .child(text(move || format!("Starts {}", starts.get().join(", "))))
}

#[test]
fn calendar_picks_a_day_turns_months_holds_to_min_max_and_picks_a_range() {
    let mut app = Headless::start(config::<CalendarFixture>()).expect("start calendar");
    app.wait_for("text:Picked 2026-12-18").unwrap();
    assert!(app.shows("December"));
    assert!(app.shows("2026"));
    assert!(app.shows("Su"));
    assert!(app.shows("November"));

    // Previous and Next at the header's ends, the days 32 pt square.
    let (cx, _, cw, _) = layout(&app, "id:cal");
    let (px_, ..) = layout(&app, "id:cal >> role:button[Previous month]");
    let (nx, _, nw, _) = layout(&app, "id:cal >> role:button[Next month]");
    assert!(px_ < cx + 24.0, "Previous at the start: {px_} in {cx}+{cw}");
    assert!(
        nx + nw > cx + cw - 24.0,
        "Next at the end: {nx}+{nw} in {cx}+{cw}"
    );
    let (_, _, dw, dh) = layout(&app, "role:button[2026-12-09]");
    assert!(dw >= 32.0 && dh >= 32.0, "day is {dw}x{dh}");

    app.press("role:button[2026-12-09]").unwrap();
    app.wait_for("text:Picked 2026-12-09").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("role:button[2026-12-09]"))
            .unwrap()
            .unwrap()
            .selected
    );

    // Before `min`: disabled, a press picks nothing.
    let _ = app.press("id:cal >> role:button[2026-12-02]");
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Picked 2026-12-09"));

    // Next turns the month; a day past `max` stays disabled.
    app.press("id:cal >> role:button[Next month]").unwrap();
    app.wait_for("text:January").unwrap();
    app.press("role:button[2027-01-05]").unwrap();
    app.wait_for("text:Picked 2027-01-05").unwrap();
    let _ = app.press("id:cal >> role:button[2027-01-25]");
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Picked 2027-01-05"));

    // A range: the first press starts it, the second ends it.
    app.press("id:stay >> role:button[2026-11-10]").unwrap();
    app.wait_for("text:Starts 2026-11-10..").unwrap();
    app.press("id:stay >> role:button[2026-11-14]").unwrap();
    app.wait_for("text:Stay 2026-11-10..2026-11-14").unwrap();
}

// ---------------------------------------------------------------------------
// 3. DatePicker
// ---------------------------------------------------------------------------

fn show_picked(value: &DateTime) -> String {
    match value {
        DateTime::Single(d) => d
            .map(|d| d.date().to_string())
            .unwrap_or_else(|| "none".into()),
        DateTime::Range(a, b) => format!(
            "{}..{}",
            a.map(|d| d.date().to_string()).unwrap_or_default(),
            b.map(|d| d.date().to_string()).unwrap_or_default()
        ),
    }
}

#[component]
fn DatePickerFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let due = signal(DateTime::Single(None));
    let opens = signal(Vec::<bool>::new());
    let trip = signal(DateTime::Range(None, None));
    view()
        .app_class("gap-4 p-0 items-start")
        .child(
            view().w(px(260.0)).child(
                date_picker()
                    .trigger_test_id(Some(SharedString::from("due")))
                    .value(move || DatePickerValue::Controlled(due.get()))
                    .default_month(Some(month("2026-12-01")))
                    .placeholder(Some(SharedString::from("Due date")))
                    .accessibility_label(Some(SharedString::from("Due")))
                    .clearable(true)
                    .on_change(move |p: &PickedDate| due.set(p.value))
                    .on_open_change(move |open: &bool| opens.update(|o| o.push(*open))),
            ),
        )
        .child(
            view().w(px(260.0)).child(
                date_picker()
                    .trigger_test_id(Some(SharedString::from("trip")))
                    .range(true)
                    .default_month(Some(month("2026-12-01")))
                    .accessibility_label(Some(SharedString::from("Trip")))
                    .on_change(move |p: &PickedDate| trip.set(p.value)),
            ),
        )
        .child(text(move || format!("Due {}", show_picked(&due.get()))))
        .child(text(move || format!("Trip {}", show_picked(&trip.get()))))
        .child(text(move || {
            format!(
                "Opens {}",
                opens
                    .get()
                    .iter()
                    .map(|o| o.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }))
}

#[test]
fn date_picker_opens_a_calendar_shows_the_picked_date_clears_it_and_picks_a_range() {
    let mut app = Headless::start(config::<DatePickerFixture>()).expect("start date picker");
    app.wait_for("text:Due none").unwrap();
    assert!(app.shows("Due date"));
    assert!(app.shows("Pick a date"));
    assert_eq!(layout(&app, "id:due").3 + 2.0, 36.0);
    assert_eq!(app.screen().count("role:combobox").unwrap(), 2);

    app.press("id:due").unwrap();
    app.wait_for("text:December").unwrap();
    app.wait_for("text:Opens true").unwrap();
    app.press("role:button[2026-12-24]").unwrap();
    app.wait_for("text:Due 2026-12-24").unwrap();
    app.wait_for("text:Dec 24, 2026").unwrap();
    app.wait_for("text:Opens true,false").unwrap();
    app.wait_for_gone("text:Su", Duration::from_secs(2))
        .unwrap();

    // The clear button empties it again.
    app.press("role:button[Clear]").unwrap();
    app.wait_for("text:Due none").unwrap();
    assert!(app.shows("Due date"));

    // A range stays open from its start to its end.
    app.press("id:trip").unwrap();
    app.wait_for("text:December").unwrap();
    app.press("role:button[2026-12-10]").unwrap();
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(app.shows("December"));
    app.press("role:button[2026-12-12]").unwrap();
    app.wait_for("text:Trip 2026-12-10..2026-12-12").unwrap();
    app.wait_for("text:Dec 10, 2026 - Dec 12, 2026").unwrap();
}

// ---------------------------------------------------------------------------
// 4. TimeField
// ---------------------------------------------------------------------------

#[component]
fn TimeFieldFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let at = signal(TimeOfDay("09:30:00".parse().unwrap()));
    view()
        .app_class("gap-4 p-0 items-start")
        .child(
            time_field()
                .test_id("meet")
                .value(move || Some(at.get()))
                .accessibility_label(Some(SharedString::from("Meeting time")))
                .on_change(move |t: &TimeOfDay| at.set(*t)),
        )
        .child(
            time_field()
                .test_id("alarm")
                .default_value(TimeOfDay("14:05:09".parse().unwrap()))
                .precision(TimePrecision::Second)
                .hour_cycle(HourCycle::H12)
                .size(InputSize::Sm)
                .show_icon(false)
                .accessibility_label(Some(SharedString::from("Alarm"))),
        )
        .child(text(move || format!("At {}", at.get().0.format("%H:%M"))))
}

#[test]
fn time_field_shows_segments_in_an_input_frame_steps_with_keys_and_types_digits() {
    let mut app = Headless::start(config::<TimeFieldFixture>()).expect("start time field");
    app.wait_for("text:At 09:30").unwrap();
    assert_eq!(layout(&app, "id:meet").3, 36.0);
    assert_eq!(layout(&app, "id:alarm").3, 32.0);
    for part in ["09", "30", "02", "05", "PM"] {
        assert!(app.shows(part), "segment {part} missing");
    }

    // The field takes the keys: Up steps the hour, Right moves to the minutes.
    app.type_text("label:Meeting time", "").unwrap();
    app.press_key("up").unwrap();
    app.wait_for("text:At 10:30").unwrap();
    app.press_key("right").unwrap();
    app.press_key("down").unwrap();
    app.wait_for("text:At 10:29").unwrap();
    app.type_text("label:Meeting time", "45").unwrap();
    app.wait_for("text:At 10:45").unwrap();
}

// ---------------------------------------------------------------------------
// 5. Combobox
// ---------------------------------------------------------------------------

fn tickers() -> Vec<SelectItem> {
    vec![
        SelectItem::new("aapl", "Apple"),
        SelectItem::new("amzn", "Amazon"),
        SelectItem::new("msft", "Microsoft"),
        SelectItem::new("nvda", "Nvidia").disabled(true),
    ]
}

#[component]
fn ComboboxFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let picked = signal(Vec::<SharedString>::new());
    let queries = signal(Vec::<String>::new());
    view()
        .app_class("gap-4 p-0 items-start")
        .child(
            view().w(px(260.0)).child(
                combobox()
                    .test_id("ticker")
                    .input_test_id(Some(SharedString::from("ticker-input")))
                    .items(tickers())
                    .value(move || Some(picked.get()))
                    .clearable(true)
                    .accessibility_label(Some(SharedString::from("Ticker")))
                    .on_change(move |v: &Vec<SharedString>| picked.set(v.clone()))
                    .on_query_change(move |q: &SharedString| {
                        queries.update(|l| l.push(q.to_string()))
                    }),
            ),
        )
        .child(text(move || format!("Picked {}", picked.get().join(","))))
        .child(text(move || format!("Queries {}", queries.get().join(","))))
}

#[test]
fn combobox_filters_as_the_user_types_shows_an_empty_state_and_chooses_with_keys() {
    let mut app = Headless::start(config::<ComboboxFixture>()).expect("start combobox");
    app.wait_for("text:Picked").unwrap();
    assert_eq!(layout(&app, "id:ticker").3, 36.0);

    app.type_text("id:ticker-input", "am").unwrap();
    app.wait_for("role:option[Amazon]").unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    app.wait_for("text:Queries a,am").unwrap();

    app.clear("id:ticker-input").unwrap();
    app.type_text("id:ticker-input", "zzz").unwrap();
    app.wait_for("text:No results.").unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 0);

    app.clear("id:ticker-input").unwrap();
    app.wait_for("role:option[Microsoft]").unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 4);
    app.press("role:option[Microsoft]").unwrap();
    app.wait_for("text:Picked msft").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2))
        .unwrap();

    // The keys: Down opens the list, then highlights, Return chooses.
    app.type_text("id:ticker-input", "").unwrap();
    app.press_key("down").unwrap();
    app.wait_for("role:listbox").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for_gone("role:listbox", Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Picked aapl").unwrap();

    // A disabled item cannot be chosen.
    app.press_key("down").unwrap();
    app.wait_for("role:listbox").unwrap();
    let _ = app.press("role:option[Nvidia]");
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(!app.shows("Picked nvda"));
}

// ---------------------------------------------------------------------------
// 6. Command and CommandDialog
// ---------------------------------------------------------------------------

fn commands() -> Vec<CommandItem> {
    vec![
        CommandItem::new("new", "New file")
            .group("File")
            .shortcut("mod+n"),
        CommandItem::new("open", "Open file")
            .group("File")
            .keywords(["load"]),
        CommandItem::new("theme", "Toggle theme").group("View"),
    ]
}

#[component]
fn CommandFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let chosen = signal(Vec::<String>::new());
    let open = signal(false);
    view()
        .app_class("gap-4 p-0")
        .child(
            command()
                .test_id("palette")
                .items(commands())
                .accessibility_label(Some(SharedString::from("Actions")))
                .on_select(move |id: &SharedString| chosen.update(|c| c.push(id.to_string()))),
        )
        .child(
            view()
                .test_id("open-palette")
                .on_press(move || open.set(true))
                .child(text("Open palette")),
        )
        .child(
            command_dialog()
                .open(move || open.get())
                .dialog_test_id(Some(SharedString::from("palette-dialog")))
                .items(commands())
                .on_select(move |id: &SharedString| {
                    chosen.update(|c| c.push(format!("dialog {id}")))
                })
                .on_open_change(move |o: &bool| open.set(*o)),
        )
        .child(text(move || format!("Chosen {}", chosen.get().join(","))))
}

#[test]
fn command_filters_groups_shows_shortcuts_and_chooses_with_keys_and_in_a_dialog() {
    let mut app = Headless::start(config::<CommandFixture>()).expect("start command");
    app.wait_for("text:Chosen").unwrap();
    assert!(app.shows("File"));
    assert!(app.shows("View"));
    assert_eq!(app.screen().count("role:option").unwrap(), 3);
    // The shortcut shows in a Kbd (Apple's glyphs on macOS).
    assert!(app.shows("⌘N"));

    // A keyword matches; the empty state shows for nothing.
    app.type_text("label:Actions", "load").unwrap();
    app.wait_for_gone("role:option[New file]", Duration::from_secs(2))
        .unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    app.press_key("enter").unwrap();
    app.wait_for("text:Chosen open").unwrap();
    app.clear("label:Actions").unwrap();
    app.type_text("label:Actions", "zzz").unwrap();
    app.wait_for("text:No results found.").unwrap();

    app.clear("label:Actions").unwrap();
    app.wait_for("role:option[Toggle theme]").unwrap();
    app.press("role:option[Toggle theme]").unwrap();
    app.wait_for("text:Chosen open,theme").unwrap();

    // The dialog: its search field has the focus, a choice closes it.
    app.press("id:open-palette").unwrap();
    app.wait_for("id:palette-dialog").unwrap();
    app.type_text("label:Command palette", "new").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Chosen open,theme,dialog new").unwrap();
    app.wait_for_gone("id:palette-dialog", Duration::from_secs(3))
        .unwrap();

    // Escape on an empty query closes it too.
    app.press("id:open-palette").unwrap();
    app.wait_for("id:palette-dialog").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:palette-dialog", Duration::from_secs(3))
        .unwrap();
}

// ---------------------------------------------------------------------------
// 7. Tree
// ---------------------------------------------------------------------------

fn files() -> Vec<TreeItem> {
    vec![
        TreeItem::new("src", "src")
            .child(TreeItem::new("src/lib.rs", "lib.rs"))
            .child(
                TreeItem::new("src/native", "native")
                    .child(TreeItem::new("src/native/tree.rs", "tree.rs")),
            ),
        TreeItem::new("README.md", "README.md"),
    ]
}

#[component]
fn TreeFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let expanded = signal(vec![SharedString::from("src")]);
    let selected = signal(None::<SharedString>);
    let actions = signal(Vec::<String>::new());
    view()
        .app_class("gap-4 p-0")
        .child(
            view().h(px(300.0)).w(px(280.0)).child(
                tree()
                    .test_id("files")
                    .items(files())
                    .icons(true)
                    .expanded(move || Some(expanded.get()))
                    .selected(move || nsh_design::SelectValue::Controlled(selected.get()))
                    .accessibility_label(Some(SharedString::from("Files")))
                    .on_expanded_change(move |e: &Vec<SharedString>| expanded.set(e.clone()))
                    .on_selected_change(move |id: &SharedString| selected.set(Some(id.clone())))
                    .on_action(move |id: &SharedString| actions.update(|a| a.push(id.to_string()))),
            ),
        )
        .child(text(move || {
            format!("Expanded {}", expanded.get().join(","))
        }))
        .child(text(move || {
            format!("Selected {}", selected.get().unwrap_or_default())
        }))
        .child(text(move || format!("Actions {}", actions.get().join(","))))
}

#[test]
fn tree_expands_selects_with_presses_and_keys_indents_rows_and_acts_on_leaves() {
    let mut app = Headless::start(config::<TreeFixture>()).expect("start tree");
    app.wait_for("text:Expanded src").unwrap();
    assert_eq!(app.screen().count("role:treeitem").unwrap(), 4);
    assert!(app.shows("lib.rs"));
    assert!(!app.shows("tree.rs"));

    // Deeper rows' labels sit further right (a guide per level).
    let (top_x, ..) = layout(&app, "text:src");
    let (child_x, ..) = layout(&app, "text:lib.rs");
    assert!(
        child_x >= top_x + 14.0,
        "child {child_x} indented past {top_x}"
    );

    // A press on a folder selects and expands it.
    app.press("role:treeitem[native]").unwrap();
    app.wait_for("text:Selected src/native").unwrap();
    app.wait_for("text:tree.rs").unwrap();
    assert!(app.shows("Expanded src,src/native") || app.shows("Expanded src/native,src"));
    let (grand_x, ..) = layout(&app, "text:tree.rs");
    assert!(grand_x >= child_x + 14.0);

    // Keys: Down selects the next row, Return on a leaf acts on it.
    app.press_key("down").unwrap();
    app.wait_for("text:Selected src/native/tree.rs").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Actions src/native/tree.rs").unwrap();
    // Left goes to the parent, Left again collapses it.
    app.press_key("left").unwrap();
    app.wait_for("text:Selected src/native").unwrap();
    app.press_key("left").unwrap();
    app.wait_for_gone("text:tree.rs", Duration::from_secs(2))
        .unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:treeitem[src]"))
            .unwrap()
            .unwrap()
            .expanded,
        Some(true)
    );
}

// ---------------------------------------------------------------------------
// 8. ColorPicker
// ---------------------------------------------------------------------------

#[component]
fn ColorPickerFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let color = signal("#3b82f6".parse::<Hsla>().unwrap());
    let shown = signal(String::from("#3b82f6"));
    let ends = signal(0_u32);
    view()
        .app_class("gap-4 p-0")
        .child(
            view().w(px(260.0)).child(
                color_picker()
                    .test_id("paint")
                    .value(move || Some(color.get()))
                    .format(ColorFormat::Hex)
                    .alpha(true)
                    .presets(vec![
                        "#ef4444".parse::<Hsla>().unwrap(),
                        "#22c55e".parse::<Hsla>().unwrap(),
                    ])
                    .accessibility_label(Some(SharedString::from("Paint")))
                    .on_change(move |e: &nsh_design::ColorPickerEvent| {
                        if let nsh_design::ColorPickerEvent::Change(v, f) = e {
                            color.set(*v);
                            shown.set(f.to_string());
                        }
                    })
                    .on_change_end(move |_: &nsh_design::ColorPickerEvent| {
                        ends.update(|n| *n += 1)
                    }),
            ),
        )
        .child(text(move || format!("Color {}", shown.get())))
        .child(text(move || format!("Ends {}", ends.get())))
}

#[test]
fn color_picker_has_an_area_hue_and_alpha_sliders_a_hex_field_and_preset_swatches() {
    let mut app = Headless::start(config::<ColorPickerFixture>()).expect("start color picker");
    app.wait_for("text:Color #3b82f6").unwrap();
    // The area and the hue and alpha sliders are adjustable controls.
    assert_eq!(app.screen().count("role:adjustable").unwrap(), 3);
    assert!(app.screen().count("label:Paint hue").unwrap() >= 1);
    assert!(app.screen().count("label:Paint alpha").unwrap() >= 1);
    assert_eq!(
        app.screen().input_text("label:Paint value").unwrap(),
        Some("#3b82f6")
    );

    // A preset swatch picks its color.
    app.press("role:button[#ef4444]").unwrap();
    app.wait_for("text:Color #ef4444").unwrap();
    app.wait_for("text:Ends 1").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("role:button[#ef4444]"))
            .unwrap()
            .unwrap()
            .selected
    );

    // Typing a hex color and leaving the field sets it.
    app.clear("label:Paint value").unwrap();
    app.type_text("label:Paint value", "#22c55e").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Color #22c55e").unwrap();
}

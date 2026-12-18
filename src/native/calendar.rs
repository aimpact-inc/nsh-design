//! Native Rust `Calendar` built on `nsh_base::calendar()`: gpui-kit's and shadcn/ui's look (a
//! month grid of 32 pt days under a header of outlined chevrons and the month and year, today
//! ringed, the selected day filled, a range banded), over NSH's behavior (single and range picks,
//! disabled dates, the month and year views, the arrow keys, screen readers).

use nsh_core::prelude::*;

pub use nsh_base::{CalendarEntry, CalendarItemKind, CalendarMonth, CalendarValue, Date, Matcher};

use crate::native::icon::icon;
use crate::recipes::{MOTION_COLOR, cn};

/// English month names, January first (the header's month and the multi-month titles).
pub const CALENDAR_MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// English two-letter weekday names, Sunday first (the row over the days).
pub const CALENDAR_WEEKDAY_NAMES: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// Classes of a standalone calendar: a bordered card that fits its month(s).
pub const CALENDAR_CLASS: &str =
    "self-start gap-3 rounded-lg border border-border bg-background p-3";

/// Classes of the header: Previous, the month and the year (or each month's title), Next.
pub const CALENDAR_HEADER_CLASS: &str = "gap-1";

/// Classes of the body: the months side by side (or the month and year views' rows).
pub const CALENDAR_BODY_CLASS: &str = "gap-4";

/// Classes of each month of the day view: its weekdays and weeks.
pub const CALENDAR_MONTH_CLASS: &str = "gap-1";

/// Classes of each item. Every item's look is its content's (drawn by
/// [`calendar_item_content`] from the item's states with `group-*:`); the item itself carries
/// only a range's band, so the band runs unbroken under a range's days.
pub fn calendar_item_classes() -> String {
    cn(&[
        "group flex-1",
        "data-range-middle:bg-accent",
        "data-range-start:rounded-l-md data-range-start:bg-accent",
        "data-range-end:rounded-r-md data-range-end:bg-accent",
        "data-range-preview-middle:bg-accent/60",
        "data-range-preview-end:rounded-r-md data-range-preview-end:bg-accent/60",
    ])
}

/// Classes of a day: a 32 pt rounded square, today ringed, the selected day (a range's ends)
/// filled with `primary`, a range's middle on its band, the days of the months around muted.
pub fn calendar_day_classes() -> String {
    cn(&[
        "size-8 self-center items-center justify-center rounded-md text-sm text-foreground tabular-nums",
        "group-hover:bg-accent group-hover:text-accent-foreground",
        "group-data-outside:text-muted-foreground",
        "group-data-today:ring-1 group-data-today:ring-primary/60",
        "group-selected:bg-primary group-selected:text-primary-foreground",
        "group-data-range-middle:bg-transparent group-data-range-middle:text-accent-foreground",
        "group-disabled:opacity-50",
        "group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
        MOTION_COLOR,
    ])
}

/// Classes of a weekday's label over its column.
pub const CALENDAR_WEEKDAY_CLASS: &str =
    "h-8 min-w-8 self-center items-center justify-center text-xs text-muted-foreground";

/// Classes of Previous and Next: 28 pt outlined squares with a chevron.
pub fn calendar_nav_classes() -> String {
    cn(&[
        "size-7 items-center justify-center rounded-md border border-input text-muted-foreground",
        "group-hover:bg-accent group-hover:text-accent-foreground group-disabled:opacity-50",
        "group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
        MOTION_COLOR,
    ])
}

/// Classes of the month and year toggles (and a multi-month calendar's titles).
pub fn calendar_caption_classes() -> String {
    cn(&[
        "h-7 items-center justify-center rounded-md px-1.5 text-sm font-medium text-foreground",
        "group-hover:bg-accent group-selected:bg-accent",
        "group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
        MOTION_COLOR,
    ])
}

/// Classes of a month or a year to pick in the month and year views.
pub fn calendar_picker_item_classes() -> String {
    cn(&[
        "h-8 items-center justify-center rounded-md px-2 text-sm text-foreground",
        "group-hover:bg-accent group-selected:bg-primary group-selected:text-primary-foreground",
        "group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
        MOTION_COLOR,
    ])
}

fn month_name(month: u32) -> &'static str {
    CALENDAR_MONTH_NAMES[(month.clamp(1, 12) - 1) as usize]
}

/// Draws a calendar item from what it is: the chevrons, the month and year, the weekdays' names,
/// the days, months and years to pick. `several_months` shows each month's title as "December
/// 2026" (a calendar of several months has no year toggle).
pub fn calendar_item_content(entry: &CalendarEntry, several_months: bool) -> AnyElement {
    let caption = |label: String, align: &str| {
        view()
            .app_class(cn(&[&calendar_caption_classes(), align]))
            .child(text(label))
            .into_element()
    };
    let nav = |name: &'static str, align: &str| {
        view()
            .app_class(cn(&[&calendar_nav_classes(), align]))
            .child(
                icon()
                    .name(name)
                    .size(16.0)
                    .icon_class(Some(SharedString::from("text-current"))),
            )
            .into_element()
    };
    match entry.kind {
        CalendarItemKind::Previous => nav("chevron-left", "self-start"),
        CalendarItemKind::Next => nav("chevron-right", "self-end"),
        CalendarItemKind::MonthToggle if several_months => caption(
            format!("{} {}", month_name(entry.month), entry.year),
            "self-center",
        ),
        CalendarItemKind::MonthToggle => caption(month_name(entry.month).to_owned(), "self-end"),
        CalendarItemKind::YearToggle => caption(entry.value.to_string(), "self-start"),
        CalendarItemKind::Weekday => view()
            .app_class(CALENDAR_WEEKDAY_CLASS)
            .child(text(
                CALENDAR_WEEKDAY_NAMES[entry.value.rem_euclid(7) as usize],
            ))
            .into_element(),
        CalendarItemKind::Day => view()
            .app_class(calendar_day_classes())
            .child(text(entry.value.to_string()))
            .into_element(),
        CalendarItemKind::Month => view()
            .app_class(calendar_picker_item_classes())
            .child(text(&month_name(entry.value as u32)[..3]))
            .into_element(),
        CalendarItemKind::Year => view()
            .app_class(calendar_picker_item_classes())
            .child(text(entry.value.to_string()))
            .into_element(),
    }
}

/// The disabled dates of a calendar: `matcher`'s, and the days before `min` and after `max`.
pub fn calendar_matcher(
    matcher: Option<Matcher>,
    min: Option<CalendarMonth>,
    max: Option<CalendarMonth>,
) -> Option<Matcher> {
    let (min, max) = (min.map(|m| m.0), max.map(|m| m.0));
    if min.is_none() && max.is_none() {
        return matcher;
    }
    match matcher {
        None => Some(Matcher::interval(min, max)),
        Some(own) => Some(Matcher::custom(move |day| {
            min.is_some_and(|m| *day < m)
                || max.is_some_and(|m| *day > m)
                || own.matched(day).unwrap_or(false)
        })),
    }
}

/// Props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Controlled value: an ISO date, or `[start, end]` with `range`. Omit it to let the calendar
    /// keep its own from `default_value`.
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// The value at first while `value` is omitted (default none).
    #[prop(default)]
    pub default_value: Prop<Date>,
    /// The month shown at first while there is no value (an ISO date in it; default this month).
    pub default_month: Prop<Option<CalendarMonth>>,
    /// Pick a range: the first press starts it, the second ends it.
    #[prop(default)]
    pub range: Prop<bool>,
    /// Months side by side (default 1).
    #[prop(default = 1)]
    pub number_of_months: Prop<u32>,
    /// The day weeks start on, `0` Sunday (default) to `6` Saturday.
    #[prop(default)]
    pub first_day_of_week: Prop<u32>,
    /// The earliest date that can be picked (an ISO date).
    pub min: Prop<Option<CalendarMonth>>,
    /// The latest date that can be picked (an ISO date).
    pub max: Prop<Option<CalendarMonth>>,
    /// More dates that cannot be picked: days of the week, an interval, a range or a function.
    pub disabled_dates: Prop<Option<Matcher>>,
    /// What screen readers say for Previous (default "Previous month").
    pub previous_accessibility_label: Prop<Option<SharedString>>,
    /// What screen readers say for Next (default "Next month").
    pub next_accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// The user picked a complete value: a day, or a range's end.
    #[args(value)]
    Change(Date),
    /// The user started a range (`[start, null]`); the next pick ends it.
    #[args(value)]
    ChangeStart(Date),
}

/// A month of days to pick a date or a range from, after gpui-kit's look: a bordered card, a header
/// of outlined chevrons around the month and year (each opens a view to pick it), a row of weekday
/// names and 32 pt days, today ringed and the selected day filled. Arrow keys, Home / End and
/// Page Up / Down move among the days; Return or Space picks.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let months = props.number_of_months;
    let (min, max, own) = (props.min, props.max, props.disabled_dates);
    let previous = props.previous_accessibility_label;
    let next = props.next_accessibility_label;
    nsh_base::calendar()
        .value(props.value)
        .default_value(props.default_value)
        .default_month(props.default_month)
        .range(props.range)
        .number_of_months(months)
        .first_day_of_week(props.first_day_of_week)
        .disabled_matcher(move || calendar_matcher(own.get(), min.get(), max.get()))
        .previous_accessibility_label(move || {
            Some(previous.get().unwrap_or_else(|| "Previous month".into()))
        })
        .next_accessibility_label(move || Some(next.get().unwrap_or_else(|| "Next month".into())))
        .app_class(CALENDAR_CLASS)
        .header_class(Some(SharedString::from(CALENDAR_HEADER_CLASS)))
        .body_class(Some(SharedString::from(CALENDAR_BODY_CLASS)))
        .month_class(Some(SharedString::from(CALENDAR_MONTH_CLASS)))
        .item_class(Some(SharedString::from(calendar_item_classes())))
        .render_item(move |entry: &CalendarEntry| calendar_item_content(entry, months.get() > 1))
        .on_change(move |value: &Date| cx.emit(CalendarEvent::Change(*value)))
        .on_change_start(move |value: &Date| cx.emit(CalendarEvent::ChangeStart(*value)))
}

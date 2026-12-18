//! Native Rust `DatePicker` built on `nsh_base::date_picker()`: an `Input`-framed trigger showing
//! the formatted date (or range) after a calendar icon, a clear button, and the styled `Calendar`
//! in a popup (`Popover`'s surface), after gpui-kit's look.

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

pub use nsh_base::{
    CalendarMonth, DatePickerValue, DateRangePreset, DateTime, HourCycle, Matcher, PickedDate,
    TimePrecision,
};

use crate::native::calendar::{
    CALENDAR_BODY_CLASS, CALENDAR_HEADER_CLASS, CALENDAR_MONTH_CLASS, CalendarEntry,
    calendar_item_classes, calendar_item_content, calendar_matcher,
};
use crate::native::icon::icon;
use crate::native::overlay::track_overlay;
use crate::native::popup::popup_surface;
use crate::native::time_field::{TIME_FIELD_SEGMENT_CLASS, TIME_FIELD_SEPARATOR_CLASS};
use crate::recipes::{
    FOCUS_RING, InputSize, MOTION_COLOR, MOTION_POPUP_HIDDEN, cn, input_group_box,
};

/// The format the trigger shows a date in by default (`chrono`'s): `Dec 18, 2026`.
pub const DATE_PICKER_DEFAULT_FORMAT: &str = "%b %-d, %Y";

/// Classes of the whole field: `Input`'s frame around the trigger and the clear button.
pub fn date_picker_box(size: InputSize, invalid: bool, disabled: bool) -> String {
    let height = match size {
        InputSize::Default => "h-9",
        InputSize::Sm => "h-8",
    };
    cn(&[
        height,
        "flex-row items-center",
        &input_group_box(invalid, disabled),
    ])
}

/// Classes of the trigger inside the frame: the calendar icon, then the date or the placeholder.
pub const DATE_PICKER_TRIGGER_CLASS: &str =
    "min-w-0 flex-1 self-stretch flex-row items-center gap-2 px-3";

/// Classes of the trigger's text: `foreground` with a value, `muted-foreground` while empty.
pub const fn date_picker_text_classes(has_value: bool) -> &'static str {
    if has_value {
        "min-w-0 flex-1 line-clamp-1 text-sm text-foreground tabular-nums"
    } else {
        "min-w-0 flex-1 line-clamp-1 text-sm text-muted-foreground"
    }
}

/// Classes of the clear button after the trigger.
pub fn date_picker_clear_classes() -> String {
    cn(&[
        "mr-2 size-5 items-center justify-center rounded-sm text-muted-foreground",
        "hover:bg-accent hover:text-foreground",
        MOTION_COLOR,
    ])
}

/// Classes of the popup: `Popover`'s surface around the calendar (and presets, time).
pub fn date_picker_popup_classes() -> String {
    cn(&[&popup_surface(), "p-3"])
}

/// Classes of a preset button in the popup's column beside the calendar.
pub fn date_picker_preset_classes() -> String {
    cn(&[
        "items-start rounded-md px-2 py-1.5 text-sm text-foreground hover:bg-accent",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// The trigger's text for `value`: `format` (`chrono`'s, default
/// [`DATE_PICKER_DEFAULT_FORMAT`] and the time at `precision`), a range's ends joined by ` - `;
/// none for no value or a half range.
pub fn format_picked_date(
    value: &DateTime,
    format: Option<&str>,
    precision: Option<TimePrecision>,
    hour_cycle: HourCycle,
) -> Option<SharedString> {
    let format = match format {
        Some(f) => f.to_owned(),
        None => match precision {
            Some(p) => format!("{DATE_PICKER_DEFAULT_FORMAT} {}", p.format(hour_cycle)),
            None => DATE_PICKER_DEFAULT_FORMAT.to_owned(),
        },
    };
    value.format(&format)
}

/// Props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// Controlled value: an ISO date, `[start, end]` with `range`, a date and time with
    /// `time_precision`. Omit it to let the picker keep its own from `default_value`.
    #[prop(default)]
    pub value: Prop<DatePickerValue>,
    /// The value at first while `value` is omitted (default none).
    #[prop(default)]
    pub default_value: Prop<DateTime>,
    /// Pick a range of dates: the popup stays open from the first press to the second.
    #[prop(default)]
    pub range: Prop<bool>,
    /// Shown while there is no value (default "Pick a date").
    pub placeholder: Prop<Option<SharedString>>,
    /// How the trigger (and screen readers) show the value, `chrono`'s format (default
    /// `Dec 18, 2026`, with the time at `time_precision`).
    pub date_format: Prop<Option<SharedString>>,
    /// A clear button while there is a value (Delete / Backspace on the trigger clear it too).
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Edit the time of day too, down to this: a time field under the calendar.
    pub time_precision: Prop<Option<TimePrecision>>,
    /// How the time field counts the hours (default `"h23"`).
    #[prop(default)]
    pub hour_cycle: Prop<HourCycle>,
    /// Buttons beside the calendar that set the value (today, the last seven days).
    #[prop(default)]
    pub presets: Prop<Vec<DateRangePreset>>,
    /// The month the calendar opens on while there is no value (an ISO date in it).
    pub default_month: Prop<Option<CalendarMonth>>,
    /// Months side by side in the popup (default 1).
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
    /// Field height: `default` (36 pt) or `sm` (32 pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// Destructive border and ring.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// It does not open; dims the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the field.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the field (its help or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Test ID of the trigger (the combobox), with `<id>-clear` on the clear button.
    pub trigger_test_id: Prop<Option<SharedString>>,
}

/// Events emitted by [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// The user changed the value (a day, a range's end, a preset, the time, the clear button).
    #[args(value)]
    Change(PickedDate),
    /// The popup opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A date (or a range, or a date and time) picked from a calendar in a popup, after gpui-kit's
/// look: `Input`'s frame showing a calendar icon and the formatted date, a clear button, and the
/// styled `Calendar` on `Popover`'s surface (a sheet on phones). Picking a complete date closes it.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let shown = signal(false);
    track_overlay(move || shown.get());

    let value_prop = props.value;
    let own = signal(props.default_value.get_untracked());
    let current = computed(move || match value_prop.get() {
        DatePickerValue::Controlled(v) => v,
        DatePickerValue::Uncontrolled => own.get(),
    });
    let (format, precision, cycle) = (props.date_format, props.time_precision, props.hour_cycle);
    let shown_text = computed(move || {
        let format = format.get();
        current.with(|v| format_picked_date(v, format.as_deref(), precision.get(), cycle.get()))
    });
    let placeholder = props.placeholder;
    let months = props.number_of_months;
    let (min, max, disabled_dates) = (props.min, props.max, props.disabled_dates);
    let (size, invalid, disabled) = (props.size, props.invalid, props.disabled);

    let tid = props
        .trigger_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());
    let clear_tid = tid.as_ref().map(|id| format!("{id}-clear"));
    let trigger = view()
        .when_some(tid, |v, id| v.test_id(&id))
        .app_class(DATE_PICKER_TRIGGER_CLASS)
        .child(
            icon()
                .name("calendar-days")
                .size(16.0)
                .icon_class(Some(SharedString::from("text-muted-foreground"))),
        )
        .child(
            text(move || {
                shown_text
                    .get()
                    .or_else(|| placeholder.get())
                    .unwrap_or_else(|| "Pick a date".into())
            })
            .app_class(move || {
                Some(SharedString::from(date_picker_text_classes(
                    shown_text.with(Option::is_some),
                )))
            }),
        );

    nsh_base::date_picker()
        .value(value_prop)
        .default_value(props.default_value)
        .range(props.range)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .date_format(move || {
            Some(format.get().unwrap_or_else(|| {
                match precision.get() {
                    Some(p) => format!("{DATE_PICKER_DEFAULT_FORMAT} {}", p.format(cycle.get())),
                    None => DATE_PICKER_DEFAULT_FORMAT.to_owned(),
                }
                .into()
            }))
        })
        .time_precision(precision)
        .hour_cycle(cycle)
        .default_month(props.default_month)
        .cleanable(props.clearable)
        .presets(props.presets)
        .number_of_months(months)
        .first_day_of_week(props.first_day_of_week)
        .disabled_matcher(move || calendar_matcher(disabled_dates.get(), min.get(), max.get()))
        .offset(px(4.0))
        .app_class(move || {
            SharedString::from(date_picker_box(size.get(), invalid.get(), disabled.get()))
        })
        .trigger(trigger)
        .clear_button(
            icon()
                .when_some(clear_tid, |el, id| el.test_id(&id))
                .name("x")
                .size(14.0)
                .icon_class(Some(SharedString::from("text-current"))),
        )
        .clear_button_class(Some(SharedString::from(date_picker_clear_classes())))
        .clear_button_accessibility_label(Some(SharedString::from("Clear")))
        .popup_class(Some(SharedString::from(date_picker_popup_classes())))
        .popup_starting_class(Some(SharedString::from(MOTION_POPUP_HIDDEN)))
        .popup_ending_class(Some(SharedString::from(MOTION_POPUP_HIDDEN)))
        .content_class(Some(SharedString::from("flex-row gap-3")))
        .presets_class(Some(SharedString::from(
            "gap-1 border-r border-border pr-3",
        )))
        .preset_class(Some(SharedString::from(date_picker_preset_classes())))
        .preset_description_class(Some(SharedString::from("text-xs text-muted-foreground")))
        .calendar_class(Some(SharedString::from("gap-3")))
        .previous_accessibility_label(Some(SharedString::from("Previous month")))
        .next_accessibility_label(Some(SharedString::from("Next month")))
        .header_class(Some(SharedString::from(CALENDAR_HEADER_CLASS)))
        .body_class(Some(SharedString::from(CALENDAR_BODY_CLASS)))
        .month_class(Some(SharedString::from(CALENDAR_MONTH_CLASS)))
        .item_class(Some(SharedString::from(calendar_item_classes())))
        .render_item(move |entry: &CalendarEntry| calendar_item_content(entry, months.get() > 1))
        .time_class(Some(SharedString::from(
            "mt-3 flex-row items-center justify-between gap-3 border-t border-border pt-3",
        )))
        .time_label(text("Time").app_class("text-sm font-medium text-foreground"))
        .time_field_class(Some(SharedString::from(
            "h-8 flex-row items-center rounded-md border border-input px-2",
        )))
        .segment_class(Some(SharedString::from(TIME_FIELD_SEGMENT_CLASS)))
        .separator_class(Some(SharedString::from(TIME_FIELD_SEPARATOR_CLASS)))
        .on_change(move |picked: &PickedDate| {
            if matches!(value_prop.get_untracked(), DatePickerValue::Uncontrolled) {
                own.set(picked.value);
            }
            cx.emit(DatePickerEvent::Change(*picked));
        })
        .on_open_change(move |event: &nsh_base::DatePickerEvent| {
            if let nsh_base::DatePickerEvent::OpenChange(open, _) = event {
                shown.set(*open);
                cx.emit(DatePickerEvent::OpenChange(*open));
            }
        })
}

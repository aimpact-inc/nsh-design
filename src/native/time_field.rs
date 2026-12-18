//! Native Rust `TimeField` built on `nsh_base::time_field()`: segmented `hh:mm(:ss)` (and AM / PM)
//! in `Input`'s frame, after gpui-kit's look, over NSH's editing rules (typing, arrow keys, Tab
//! between segments, `min` / `max`, 12- or 24-hour clocks, screen readers).

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

pub use nsh_base::{HourCycle, TimeOfDay, TimePrecision};

use crate::native::icon::icon;
use crate::recipes::{InputSize, MOTION_COLOR, cn, input_group_box};

/// Classes of each segment (the hour, the minute, the second, AM / PM): tabular digits,
/// highlighted while selected with the keyboard focus.
pub const TIME_FIELD_SEGMENT_CLASS: &str = "rounded-sm px-0.5 text-sm text-foreground tabular-nums focus:bg-accent focus:text-accent-foreground transition-colors duration-100 ease-out motion-reduce:transition-none";

/// Classes of each `:` between the numbers.
pub const TIME_FIELD_SEPARATOR_CLASS: &str = "text-sm text-muted-foreground";

/// Classes of the whole field: `Input`'s frame around a clock icon and the segments.
pub fn time_field_box(size: InputSize, invalid: bool, disabled: bool) -> String {
    let height = match size {
        InputSize::Default => "h-9",
        InputSize::Sm => "h-8",
    };
    cn(&[
        height,
        "flex-row items-center gap-0.5 px-3",
        &input_group_box(invalid, disabled),
        MOTION_COLOR,
    ])
}

/// Props of [`TimeField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimeFieldProps {
    /// Controlled time, `"HH:MM"` or `"HH:MM:SS"` (24-hour whatever the field shows). Omit it to
    /// let the field keep its own from `default_value`.
    pub value: Prop<Option<TimeOfDay>>,
    /// The time at first while `value` is omitted (default `00:00`).
    #[prop(default)]
    pub default_value: Prop<TimeOfDay>,
    /// The earliest time; steps and typed times stop at it.
    pub min: Prop<Option<TimeOfDay>>,
    /// The latest time; steps and typed times stop at it.
    pub max: Prop<Option<TimeOfDay>>,
    /// The smallest unit edited: `minute` (default) or `second`.
    #[prop(default)]
    pub precision: Prop<TimePrecision>,
    /// `h23` (default, 24-hour) or `h12` (with an AM / PM segment).
    #[prop(default)]
    pub hour_cycle: Prop<HourCycle>,
    /// A clock icon before the segments (default on).
    #[prop(default = true)]
    pub show_icon: Prop<bool>,
    /// Field height: `default` (36 pt) or `sm` (32 pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// Destructive border and ring.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// No focus and no editing; dims the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the field.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the field (its help or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Events emitted by [`TimeField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeFieldEvent {
    /// The user changed the time.
    #[args(value)]
    Change(TimeOfDay),
}

/// A time of day typed a segment at a time in `Input`'s frame, after gpui-kit's look: a clock
/// icon, then `hh:mm` (`:ss` with `second` precision, AM / PM on a 12-hour clock). Digits fill
/// the selected segment, Up / Down step it, Left / Right and Tab move between segments.
#[component]
pub fn TimeField(props: TimeFieldProps, cx: Scope<TimeFieldEvent>) -> impl IntoElement {
    let (size, invalid, disabled) = (props.size, props.invalid, props.disabled);
    let show_icon = props.show_icon;
    view()
        .app_class(move || {
            SharedString::from(time_field_box(size.get(), invalid.get(), disabled.get()))
        })
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .child(when(
            move || show_icon.get(),
            || {
                icon()
                    .name("clock")
                    .size(16.0)
                    .icon_class(Some(SharedString::from("mr-1.5 text-muted-foreground")))
            },
        ))
        .child(
            nsh_base::time_field()
                .value(props.value)
                .default_value(props.default_value)
                .min(props.min)
                .max(props.max)
                .precision(props.precision)
                .hour_cycle(props.hour_cycle)
                .disabled(disabled)
                .accessibility_label(props.accessibility_label)
                .accessibility_described_by(props.accessibility_described_by)
                .app_class("flex-row items-center")
                .segment_class(Some(SharedString::from(TIME_FIELD_SEGMENT_CLASS)))
                .separator_class(Some(SharedString::from(TIME_FIELD_SEPARATOR_CLASS)))
                .on_change(move |value: &TimeOfDay| cx.emit(TimeFieldEvent::Change(*value))),
        )
}

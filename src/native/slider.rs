//! Native Rust `Slider` built on `nsh_base::slider()`: shadcn/ui's look over NSH's behavior
//! (pointer drag, keys, two-thumb ranges, steps, screen readers).

use nsh_core::element::ElementTarget;
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

pub use nsh_base::SliderValue;

use crate::recipes::{MOTION_COLOR, cn};

/// Classes of the area that takes presses and drags: taller (or wider) than the rail so a finger
/// can hit it.
pub fn slider_track_classes(axis: Axis) -> String {
    match axis {
        Axis::Horizontal => "h-5 w-full justify-center disabled:opacity-50".to_owned(),
        Axis::Vertical => "w-5 h-full min-h-32 items-center disabled:opacity-50".to_owned(),
    }
}

/// Classes of the 6 pt rail the values map onto.
pub fn slider_indicator_classes(axis: Axis) -> String {
    match axis {
        Axis::Horizontal => "h-1.5 w-full rounded-full bg-muted".to_owned(),
        Axis::Vertical => "w-1.5 h-full rounded-full bg-muted".to_owned(),
    }
}

/// Classes of the filled run (from `min` to the thumb, or between a range's thumbs).
pub const SLIDER_RANGE_CLASS: &str = "rounded-full bg-primary";

/// Classes of each 16 pt thumb: a ring grows under the pointer, while dragged and with the
/// keyboard focus.
pub fn slider_thumb_classes() -> String {
    cn(&[
        "size-4 rounded-full border border-primary bg-background shadow-sm",
        "hover:ring-4 hover:ring-ring/50 data-dragging:ring-4 data-dragging:ring-ring/50",
        "focus-visible:ring-4 focus-visible:ring-ring/50 disabled:pointer-events-none",
        MOTION_COLOR,
    ])
}

/// Composable typed Rust slider recipe for pure-Rust hosts that build their own
/// `nsh_base::slider()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SliderStyle {
    /// Direction of the track.
    pub vertical: bool,
}

/// Starts a typed [`SliderStyle`] recipe builder (horizontal).
pub const fn slider_style() -> SliderStyle {
    SliderStyle { vertical: false }
}

impl SliderStyle {
    /// Lays the track out vertically (`min` at the bottom).
    pub const fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    const fn axis(self) -> Axis {
        if self.vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        }
    }

    /// Resolves [`slider_track_classes`].
    pub fn track_class(self) -> String {
        slider_track_classes(self.axis())
    }

    /// Resolves [`slider_indicator_classes`].
    pub fn indicator_class(self) -> String {
        slider_indicator_classes(self.axis())
    }

    /// Resolves [`SLIDER_RANGE_CLASS`].
    pub fn range_class(self) -> String {
        SLIDER_RANGE_CLASS.to_owned()
    }

    /// Resolves [`slider_thumb_classes`].
    pub fn thumb_class(self) -> String {
        slider_thumb_classes()
    }

    /// Applies the track, rail, range and thumb classes to a host-owned `nsh_base::slider()`.
    pub fn apply(self, element: nsh_base::SliderElement) -> nsh_base::SliderElement {
        element
            .axis(self.axis())
            .track_class(Some(SharedString::from(self.track_class())))
            .indicator_class(Some(SharedString::from(self.indicator_class())))
            .range_class(Some(SharedString::from(self.range_class())))
            .thumb_class(Some(SharedString::from(self.thumb_class())))
    }
}

/// Props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled value: a number, or `[start, end]` for a range with two thumbs. Omit it to let
    /// the slider keep its own from `default_value`.
    pub value: Prop<Option<SliderValue>>,
    /// The value at first while `value` is omitted (default `0`).
    #[prop(default)]
    pub default_value: Prop<SliderValue>,
    /// Smallest value (default `0`).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Largest value (default `100`).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step the values snap to, counted from `min` (default `1`; `0` for any value).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// `horizontal` (default) or `vertical` (`min` at the bottom). Read when the slider is made.
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// No pointer, keyboard or screen-reader changes; dims the track.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers say for the thumb (on a range, the end thumb).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// What screen readers say for a range's start thumb (default `accessibility_label`).
    pub start_accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the slider (a field's help or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Content after the track: a label, the value as text.
    pub children: Prop<Children>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// The value the user asks for, snapped to the step, as often as it changes during a drag.
    #[args(value)]
    Change(SliderValue),
    /// The value a change ended at (pointer lifted, key step done), once.
    #[args(value)]
    ChangeEnd(SliderValue),
}

/// shadcn/ui's Slider on `nsh/base`'s: a 6 pt rail, a primary run and 16 pt thumbs whose ring grows
/// under the pointer, while dragged and with the keyboard focus. One value or a range of two.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let axis = props.orientation.get_untracked();
    nsh_base::slider()
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .axis(axis)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .start_accessibility_label(props.start_accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .app_class(match axis {
            Axis::Horizontal => "w-full gap-2",
            Axis::Vertical => "h-full gap-2",
        })
        .track_class(Some(SharedString::from(slider_track_classes(axis))))
        .indicator_class(Some(SharedString::from(slider_indicator_classes(axis))))
        .range_class(Some(SharedString::from(SLIDER_RANGE_CLASS)))
        .thumb_class(Some(SharedString::from(slider_thumb_classes())))
        .on_change(move |value: &SliderValue| cx.emit(SliderEvent::Change(*value)))
        .on_change_end(move |value: &SliderValue| cx.emit(SliderEvent::ChangeEnd(*value)))
        .child(props.children)
}

//! Native Rust `Progress`, `ProgressSegments`, and `Meter` components built on `nsh_base::progress()`.

use std::sync::Arc;

use nsh_core::AccessibilityValue;
use nsh_core::prelude::*;

use crate::controls::ProgressColor;
use crate::recipes::cn;
use crate::runtime::control_defaults;

/// Rail Tailwind classes of [`ProgressSegments`].
pub const PROGRESS_SEGMENTS_RAIL_CLASS: &str =
    "h-2 w-full flex-row overflow-hidden rounded-full bg-muted";
/// Track Tailwind classes of [`Meter`].
pub const METER_TRACK_CLASS: &str = "h-1.5 rounded-full bg-muted";
/// Indicator Tailwind classes of [`Meter`].
pub const METER_INDICATOR_CLASS: &str = "h-full rounded-full bg-primary";

/// Rail height scale of [`Progress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ProgressSize {
    /// Standard 8 pt (`h-2`) rail.
    #[default]
    Default,
    /// Compact 4 pt (`h-1`) rail for dense lists.
    Sm,
}

impl ProgressSize {
    /// Returns the canonical size name (`"default"` or `"sm"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Visual tone of [`Progress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ProgressTone {
    /// Uses the runtime's `control_defaults().progress_color` (`primary` or `progress`).
    #[default]
    Default,
    /// Warning tint (`bg-warning` on `bg-warning/20`) when nearing a limit.
    Warning,
}

impl ProgressTone {
    /// Returns the canonical tone name (`"default"` or `"warning"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Warning => "warning",
        }
    }
}

/// Semantic status tone of a run inside [`ProgressSegments`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ProgressSegmentVariant {
    /// Completed / healthy share (`bg-success`).
    #[default]
    Success,
    /// Pending / caution share (`bg-warning`).
    Warning,
    /// Failed / critical share (`bg-destructive`).
    Danger,
}

impl ProgressSegmentVariant {
    /// Returns the canonical variant string (`"success"`, `"warning"`, or `"danger"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    /// Returns the background utility class for this segment variant.
    pub const fn fill_class(self) -> &'static str {
        match self {
            Self::Success => "bg-success",
            Self::Warning => "bg-warning",
            Self::Danger => "bg-destructive",
        }
    }
}

/// A single weighted run in [`ProgressSegments`].
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct ProgressSegment {
    /// Numeric weight of this segment; non-finite (`NaN`, `±Infinity`) and non-positive (`<= 0`)
    /// values are skipped.
    pub value: f64,
    /// Semantic status fill (`success`, `warning`, `danger`).
    pub variant: ProgressSegmentVariant,
}

impl ProgressSegment {
    /// Creates a [`ProgressSegment`] with the given `variant` and numeric `value`.
    pub const fn new(variant: ProgressSegmentVariant, value: f64) -> Self {
        Self { value, variant }
    }
}

/// Filtered segment entry with its proportional share of the total (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedProgressSegment {
    /// Semantic status fill (`success`, `warning`, `danger`).
    pub variant: ProgressSegmentVariant,
    /// Original positive finite weight.
    pub value: f64,
    /// Share of the visible total (`value / total`), used as a relative width fraction.
    pub fraction: f32,
}

/// Clamps a progress or meter value to `[0.0, 100.0]`, mapping non-finite (`NaN`, `±Infinity`)
/// inputs to `0.0`.
pub fn clamp_progress(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

/// Filters out non-finite (`NaN`, `±Infinity`) and non-positive (`<= 0`) segments and returns
/// each remaining segment's proportional share (`value / total`). Returns empty when no valid
/// segments remain.
pub fn resolve_progress_segments(segments: &[ProgressSegment]) -> Vec<ResolvedProgressSegment> {
    let visible: Vec<&ProgressSegment> = segments
        .iter()
        .filter(|seg| seg.value.is_finite() && seg.value > 0.0)
        .collect();
    let total: f64 = visible.iter().map(|seg| seg.value).sum();
    if !total.is_finite() || total <= 0.0 {
        return Vec::new();
    }
    visible
        .into_iter()
        .map(|seg| ResolvedProgressSegment {
            variant: seg.variant,
            value: seg.value,
            fraction: (seg.value / total) as f32,
        })
        .collect()
}

/// Computes the track Tailwind classes for [`Progress`].
pub fn progress_track_classes(
    size: ProgressSize,
    tone: ProgressTone,
    progress_color: ProgressColor,
) -> String {
    let height = match size {
        ProgressSize::Sm => "h-1",
        ProgressSize::Default => "h-2",
    };
    let track_bg = match tone {
        ProgressTone::Warning => "bg-warning/20",
        ProgressTone::Default => match progress_color {
            ProgressColor::Progress => "bg-progress/20",
            ProgressColor::Primary => "bg-primary/20 dark:bg-muted",
        },
    };
    cn(&["w-full overflow-hidden rounded-full", height, track_bg])
}

/// Computes the indicator Tailwind classes for [`Progress`].
///
/// Indeterminate bars occupy `w-1/3` and pulse unless `reduced_motion` is true (and carry
/// `motion-reduce:animate-none`).
pub fn progress_indicator_classes(
    tone: ProgressTone,
    progress_color: ProgressColor,
    indeterminate: bool,
    reduced_motion: bool,
) -> String {
    let fill = match tone {
        ProgressTone::Warning => "bg-warning",
        ProgressTone::Default => match progress_color {
            ProgressColor::Progress => "bg-progress",
            ProgressColor::Primary => "bg-primary",
        },
    };
    let ind = if indeterminate {
        if reduced_motion {
            "w-1/3"
        } else {
            "w-1/3 animate-pulse motion-reduce:animate-none"
        }
    } else {
        ""
    };
    cn(&["h-full rounded-full", fill, ind])
}

/// Composable typed Rust progress recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProgressStyle {
    /// Rail height scale (`Default` `h-2` or `Sm` `h-1`).
    pub size: ProgressSize,
    /// Visual tone (`Default` or `Warning`).
    pub tone: ProgressTone,
    /// Indeterminate pulsing mode (honors `reduce_motion()`).
    pub indeterminate: bool,
}

/// Starts a typed [`ProgressStyle`] recipe builder.
pub const fn progress_style() -> ProgressStyle {
    ProgressStyle {
        size: ProgressSize::Default,
        tone: ProgressTone::Default,
        indeterminate: false,
    }
}

impl ProgressStyle {
    /// Sets the rail height scale (`ProgressSize::Default` or `ProgressSize::Sm`).
    pub const fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the visual tone (`ProgressTone::Default` or `ProgressTone::Warning`).
    pub const fn tone(mut self, tone: ProgressTone) -> Self {
        self.tone = tone;
        self
    }

    /// Enables or disables indeterminate pulsing styling.
    pub const fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Resolves the track classes (`progress_track_classes`) using the active `progress_color` default.
    pub fn track_class(self) -> String {
        let color = control_defaults().progress_color.unwrap_or_default();
        progress_track_classes(self.size, self.tone, color)
    }

    /// Resolves the indicator classes (`progress_indicator_classes`) using active defaults and
    /// `reduce_motion()` (defaults to `false` outside an entered NSH runtime).
    pub fn indicator_class(self) -> String {
        let color = control_defaults().progress_color.unwrap_or_default();
        let reduced = try_os().is_some() && reduce_motion();
        progress_indicator_classes(self.tone, color, self.indeterminate, reduced)
    }

    /// Applies reactive track and indicator classes directly to a host-owned
    /// `nsh_base::progress()` with zero wrapper.
    pub fn apply(self, element: nsh_base::ProgressElement) -> nsh_base::ProgressElement {
        element
            .track_class(move || Some(SharedString::from(self.track_class())))
            .indicator_class(move || Some(SharedString::from(self.indicator_class())))
    }
}

/// Composable typed Rust meter recipe (`h-1.5` muted track, `bg-primary` fill) for pure-Rust
/// consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeterStyle;

/// Starts a typed [`MeterStyle`] recipe builder.
pub const fn meter_style() -> MeterStyle {
    MeterStyle
}

impl MeterStyle {
    /// Returns the meter track classes (`METER_TRACK_CLASS`).
    pub const fn track_class(self) -> &'static str {
        METER_TRACK_CLASS
    }

    /// Returns the meter indicator classes (`METER_INDICATOR_CLASS`).
    pub const fn indicator_class(self) -> &'static str {
        METER_INDICATOR_CLASS
    }

    /// Applies meter track and indicator classes directly to a host-owned `nsh_base::progress()`
    /// with zero wrapper.
    pub fn apply(self, element: nsh_base::ProgressElement) -> nsh_base::ProgressElement {
        element
            .track_class(SharedString::from(self.track_class()))
            .indicator_class(SharedString::from(self.indicator_class()))
    }
}

/// Props of [`Progress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressProps {
    /// Progress percentage (`0..=100`); omit (`None`) for an indeterminate pulsing bar (still
    /// under reduced motion).
    pub value: Prop<Option<f32>>,
    /// Optional visible label rendered beneath the bar alongside `value_text` (also the default
    /// screen-reader name).
    pub label: Prop<Option<SharedString>>,
    /// Screen-reader name when no visible `label` is shown.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Human-readable description of the progress (e.g. `"60%"`), announced in
    /// `AccessibilityValue.text` and displayed beside `label`.
    #[prop(default)]
    pub value_text: Prop<SharedString>,
    /// Rail height scale (`default` = 8 pt, `sm` = 4 pt).
    #[prop(default)]
    pub size: Prop<ProgressSize>,
    /// Visual tone (`default` follows `control_defaults().progress_color`, `warning` uses
    /// `bg-warning`).
    #[prop(default)]
    pub tone: Prop<ProgressTone>,
}

/// Linear progress bar wrapping a hidden `nsh_base::progress()` inside an accessible
/// `progressbar` container so `AccessibilityValue.text` preserves `value_text` for screen readers.
#[component]
pub fn Progress(props: ProgressProps) -> impl IntoElement {
    let label = props.label;
    let value = props.value;
    let value_text = props.value_text;
    let has_label = move || label.get().is_some_and(|text| !text.is_empty());
    let indeterminate = move || value.get().is_none();

    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(move || {
            label
                .get()
                .filter(|s| !s.is_empty())
                .or_else(|| props.accessibility_label.get().filter(|s| !s.is_empty()))
        })
        .accessibility_value(move || {
            let vt = value_text.get();
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(100.0),
                now: value.get().map(clamp_progress),
                text: (!vt.is_empty()).then(|| Arc::from(vt.as_ref())),
                ..AccessibilityValue::default()
            })
        })
        .app_class("gap-1.5")
        .child(
            view().accessibility_elements_hidden(true).child(
                nsh_base::progress()
                    .value(move || value.get().map(clamp_progress).unwrap_or(0.0))
                    .indeterminate(indeterminate)
                    .track_class(move || {
                        Some(SharedString::from(progress_track_classes(
                            props.size.get(),
                            props.tone.get(),
                            control_defaults().effective_progress_color(),
                        )))
                    })
                    .indicator_class(move || {
                        Some(SharedString::from(progress_indicator_classes(
                            props.tone.get(),
                            control_defaults().effective_progress_color(),
                            indeterminate(),
                            reduce_motion(),
                        )))
                    }),
            ),
        )
        .child(when(has_label, move || {
            view()
                .app_class("flex-row items-center gap-2")
                .child(
                    text(move || label.get().unwrap_or_default())
                        .app_class("flex-1 text-sm text-foreground"),
                )
                .child(text(value_text).app_class("text-xs tabular-nums text-muted-foreground"))
        }))
}

/// Props of [`ProgressSegments`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressSegmentsProps {
    /// Weighted status segments; non-finite (`NaN`, `±Infinity`) and non-positive (`<= 0`) values
    /// are filtered out automatically.
    #[prop(default)]
    pub segments: Prop<Vec<ProgressSegment>>,
    /// Test ID applied to the outer rail, with `<id>-{success|warning|danger}` on each rendered
    /// segment.
    pub segments_test_id: Prop<Option<SharedString>>,
}

/// Segmented 8 pt status rail hidden from screen readers (accompanying text carries the numbers).
/// Skips non-finite and non-positive weights and collapses cleanly to an empty rail when none
/// remain.
#[component]
pub fn ProgressSegments(props: ProgressSegmentsProps) -> impl IntoElement {
    let tid = props
        .segments_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());
    let tid_prop = props.segments_test_id;

    view()
        .when_some(tid, |v, id| v.test_id(&id))
        .accessibility_elements_hidden(true)
        .app_class(PROGRESS_SEGMENTS_RAIL_CLASS)
        .child(dynamic(move || {
            let resolved = resolve_progress_segments(&props.segments.get());
            let prefix = tid_prop.get_untracked().filter(|id| !id.is_empty());
            resolved
                .into_iter()
                .map(|seg| {
                    let seg_id = prefix
                        .as_ref()
                        .map(|p| format!("{p}-{}", seg.variant.as_str()));
                    view()
                        .when_some(seg_id, |v, id| v.test_id(&id))
                        .app_class(seg.variant.fill_class())
                        .w(relative(seg.fraction))
                })
                .collect::<Vec<_>>()
        }))
}

/// Props of [`Meter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MeterProps {
    /// Numeric usage percentage; values outside `[0, 100]` are clamped and non-finite inputs map
    /// to `0`.
    #[prop(default)]
    pub value: Prop<f32>,
    /// Accessible name describing what the meter measures.
    pub label: Prop<SharedString>,
}

/// Compact `6 pt` (`h-1.5`) labeled usage meter built on `nsh_base::progress()`.
#[component]
pub fn Meter(props: MeterProps) -> impl IntoElement {
    nsh_base::progress()
        .accessibility_label(move || Some(props.label.get()))
        .value(move || clamp_progress(props.value.get()))
        .track_class(METER_TRACK_CLASS)
        .indicator_class(METER_INDICATOR_CLASS)
}

//! Native Rust `ProgressCircle`: a ring that fills clockwise from the top, after gpui-kit's
//! progress circle (the track in `muted`, the arc in `primary`), with an optional label in its
//! middle and an indeterminate arc that turns (still under `reduce_motion()`).

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_core::canvas::LineCap;
use nsh_core::{AccessibilityValue, SvgPaint, prelude::*};

use crate::native::progress::clamp_progress;

/// Size of a [`ProgressCircle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ProgressCircleSize {
    /// A 24 pt ring with a 3 pt stroke, for a row or a button; too small for a label.
    Sm,
    /// A 40 pt ring with a 4 pt stroke.
    #[default]
    Md,
    /// A 64 pt ring with a 6 pt stroke.
    Lg,
}

impl ProgressCircleSize {
    /// Returns the canonical size name (`"sm"`, `"md"` or `"lg"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }

    /// The ring's side, in points.
    pub const fn side(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Md => 40.0,
            Self::Lg => 64.0,
        }
    }

    /// The ring's stroke width, in points.
    pub const fn stroke(self) -> f32 {
        match self {
            Self::Sm => 3.0,
            Self::Md => 4.0,
            Self::Lg => 6.0,
        }
    }

    /// Classes of the label in the middle of the ring.
    pub const fn label_class(self) -> &'static str {
        match self {
            Self::Sm => "text-[8px] font-medium text-foreground tabular-nums",
            Self::Md => "text-[10px] font-medium text-foreground tabular-nums",
            Self::Lg => "text-sm font-medium text-foreground tabular-nums",
        }
    }
}

/// Color class of the ring's track (the canvas strokes in the current color).
pub const PROGRESS_CIRCLE_TRACK_CLASS: &str = "text-muted";
/// Color class of the ring's arc.
pub const PROGRESS_CIRCLE_ARC_CLASS: &str = "text-primary";

/// Classes of the turning layer of an indeterminate ring: it spins unless the user asked for
/// less motion.
pub fn progress_circle_spin_classes(reduce_motion: bool) -> &'static str {
    if reduce_motion {
        "absolute inset-0"
    } else {
        "absolute inset-0 animate-spin"
    }
}

/// The angles (start, end) of the arc for `value` percent: from the top, clockwise.
pub fn progress_circle_arc(value: f32) -> (f32, f32) {
    let start = -FRAC_PI_2;
    (start, start + TAU * clamp_progress(value) / 100.0)
}

/// Props of [`ProgressCircle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressCircleProps {
    /// How far the work is, from 0 to 100 (clamped; `NaN` is 0).
    #[prop(default)]
    pub value: Prop<f32>,
    /// The work's extent is unknown: a quarter arc turns, and screen readers hear a busy progress
    /// bar with no value.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// `sm` (24 pt), `md` (40 pt) or `lg` (64 pt).
    #[prop(default)]
    pub size: Prop<ProgressCircleSize>,
    /// Text in the middle of the ring ("42%"); `md` and `lg` have room for a few characters.
    pub label: Prop<Option<SharedString>>,
    /// What screen readers say: what is in progress.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn ring(
    size: Prop<ProgressCircleSize>,
    class: &'static str,
    arc: impl Fn() -> Option<(f32, f32)> + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(
            canvas(move || {
                let size = size.get();
                let (side, stroke) = (size.side(), size.stroke());
                let painter = Painter::new()
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(stroke))
                    .line_cap(LineCap::Round);
                match arc() {
                    Some((start, end)) if end > start => painter
                        .begin_path()
                        .arc(side / 2.0, side / 2.0, (side - stroke) / 2.0, start, end)
                        .stroke(),
                    _ => painter,
                }
            })
            .absolute()
            .inset_0(),
        )
}

/// A ring that shows how far a task is: a `muted` track and a `primary` arc from the top,
/// clockwise, the value as screen readers hear it (or busy, while indeterminate), and an
/// optional label in its middle.
#[component]
pub fn ProgressCircle(props: ProgressCircleProps) -> impl IntoElement {
    let (value, indeterminate, size, label) =
        (props.value, props.indeterminate, props.size, props.label);
    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(props.accessibility_label)
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(100.0),
                now: (!indeterminate.get()).then(|| clamp_progress(value.get())),
                text: None,
                ..Default::default()
            })
        })
        .accessibility_state(move || AccessibilityState {
            busy: indeterminate.get(),
            ..AccessibilityState::default()
        })
        .relative()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            let side = px(size.get().side());
            s.w(side).h(side)
        })
        .child(ring(size, PROGRESS_CIRCLE_TRACK_CLASS, || Some((0.0, TAU))))
        .child(
            view()
                .pointer_events(PointerEvents::None)
                .app_class(move || {
                    Some(SharedString::from(if indeterminate.get() {
                        progress_circle_spin_classes(reduce_motion())
                    } else {
                        "absolute inset-0"
                    }))
                })
                .child(ring(size, PROGRESS_CIRCLE_ARC_CLASS, move || {
                    if indeterminate.get() {
                        Some((-FRAC_PI_2, 0.0))
                    } else {
                        Some(progress_circle_arc(value.get()))
                    }
                })),
        )
        .child(when(
            move || label.get().is_some_and(|l| !l.is_empty()),
            move || {
                text(move || label.get().unwrap_or_default())
                    .number_of_lines(1)
                    .app_class(move || Some(SharedString::from(size.get().label_class())))
            },
        ))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    #[test]
    fn the_arc_runs_clockwise_from_the_top_and_is_clamped() {
        assert_eq!(progress_circle_arc(0.0), (-FRAC_PI_2, -FRAC_PI_2));
        let (start, end) = progress_circle_arc(50.0);
        assert!((end - start - PI).abs() < 1e-5);
        let (start, end) = progress_circle_arc(250.0);
        assert!((end - start - TAU).abs() < 1e-5);
        assert_eq!(progress_circle_arc(f32::NAN).1, -FRAC_PI_2);
    }
}

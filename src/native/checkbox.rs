//! Native Rust `Checkbox` component built on `nsh_base::checkbox()`.

use nsh_core::element::ElementTarget;
use nsh_core::platform::Os;
use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};
use crate::touch::{current_touch_row, current_touch_slop, touch_slop_for};

/// Drawn width and height (in points) of the checkbox indicator square (`size-4`).
pub const CHECKBOX_INDICATOR_SIZE: f32 = 16.0;

fn edge_insets_from_opt(slop: Option<f32>) -> EdgeInsets {
    match slop.filter(|v| v.is_finite() && *v > 0.0) {
        Some(v) => EdgeInsets::all(px(v)),
        None => EdgeInsets::default(),
    }
}

/// Computes the outer Tailwind classes for [`Checkbox`].
///
/// Labeled checkboxes apply `touch_row` (`min-h-11` on iOS, `min-h-12` on Android, `""` on
/// desktop); standalone checkboxes stay compact and expand their hit area via
/// [`checkbox_hit_slop_for`].
pub fn checkbox_box_classes(has_label: bool, touch_row: &str) -> String {
    cn(&[
        "flex-row items-center gap-2 rounded-sm disabled:opacity-50",
        if has_label { touch_row } else { "" },
        FOCUS_RING,
    ])
}

/// Computes the 16 pt indicator box Tailwind classes for [`Checkbox`].
pub fn checkbox_indicator_classes(invalid: bool) -> String {
    cn(&[
        "size-4 items-center justify-center rounded-[4px] border shadow-xs dark:bg-input/30",
        if invalid {
            "border-destructive"
        } else {
            "border-input"
        },
        "checked:border-primary checked:bg-primary indeterminate:border-primary indeterminate:bg-primary dark:checked:bg-primary dark:indeterminate:bg-primary",
        MOTION_COLOR,
    ])
}

/// Computes the standalone hit slop (in points) for [`Checkbox`] on a platform: `None` when
/// labeled (the row itself carries `touch_row`), else `touch_slop_for(desktop, platform_os, 16.0)`
/// (`14 pt` on iOS, `16 dp` on Android, `None` on desktop).
pub fn checkbox_hit_slop_for(desktop: bool, platform_os: Os, has_label: bool) -> Option<f32> {
    if has_label {
        None
    } else {
        touch_slop_for(desktop, platform_os, CHECKBOX_INDICATOR_SIZE)
    }
}

/// Composable typed Rust checkbox recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckboxStyle {
    /// Whether the checkbox renders a visible label beside the box (adds `touch_row`, omits standalone hit slop).
    pub labeled: bool,
    /// Marks the indicator box invalid (`border-destructive`).
    pub invalid: bool,
}

/// Starts a typed [`CheckboxStyle`] recipe builder.
pub const fn checkbox_style() -> CheckboxStyle {
    CheckboxStyle {
        labeled: false,
        invalid: false,
    }
}

impl CheckboxStyle {
    /// Sets whether the checkbox carries a visible label beside the box.
    pub const fn labeled(mut self, labeled: bool) -> Self {
        self.labeled = labeled;
        self
    }

    /// Marks the checkbox invalid (`border-destructive`).
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Resolves the outer container classes (`checkbox_box_classes`) for the active platform.
    pub fn box_class(self) -> String {
        checkbox_box_classes(self.labeled, current_touch_row())
    }

    /// Resolves the 16 pt indicator box classes (`checkbox_indicator_classes`).
    pub fn indicator_class(self) -> String {
        checkbox_indicator_classes(self.invalid)
    }

    /// Resolves the standalone touch-target hit slop for the active platform (`EdgeInsets::default()` when labeled).
    pub fn hit_slop(self) -> EdgeInsets {
        if self.labeled {
            EdgeInsets::default()
        } else {
            edge_insets_from_opt(current_touch_slop(CHECKBOX_INDICATOR_SIZE))
        }
    }

    /// Applies reactive box classes, indicator classes, and touch hit slop directly to a
    /// host-owned `nsh_base::checkbox()` with zero wrapper.
    pub fn apply(self, element: nsh_base::CheckboxElement) -> nsh_base::CheckboxElement {
        element
            .hit_slop(move || self.hit_slop())
            .app_class(move || Some(SharedString::from(self.box_class())))
            .indicator_class(move || Some(SharedString::from(self.indicator_class())))
    }
}

/// Props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Whether the checkbox is checked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Indeterminate (mixed) state for partial selections; takes precedence over `checked` and
    /// requests `true` when toggled.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Disables presses, keyboard activation, and applies `disabled:` styling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks the checkbox invalid for screen readers and outlines the box in `border-destructive`.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Optional visible label shown beside the indicator box (pressing it toggles the checkbox).
    pub label: Prop<Option<SharedString>>,
    /// Screen-reader name override; defaults to `label` when omitted.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional screen-reader hint describing what activating the checkbox does.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Optional element describing the checkbox (e.g. a field error or help line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Events emitted by [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Emitted once per toggle with the requested next `checked` state (`true` from unchecked or
    /// indeterminate, `false` from checked).
    #[args(checked)]
    Change(bool),
}

/// Checkbox built on `nsh_base::checkbox()`: a 16 pt indicator box with `check`/`minus` Lucide
/// mark, indeterminate and invalid states, standalone touch slop (`14 pt` iOS / `16 dp` Android),
/// and labeled `touch_row` sizing (`>= 44 pt` iOS / `>= 48 dp` Android / compact desktop).
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let checked = props.checked;
    let indeterminate = props.indeterminate;
    let label = props.label;
    let has_label = move || label.get().is_some_and(|text| !text.is_empty());
    let is_on = move || checked.get() || indeterminate.get();

    nsh_base::checkbox()
        .checked(checked)
        .indeterminate(indeterminate)
        .disabled(props.disabled)
        .invalid(props.invalid)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get().filter(|s| !s.is_empty()))
        })
        .accessibility_hint(props.accessibility_hint)
        .accessibility_described_by(props.accessibility_described_by)
        .hit_slop(move || {
            if has_label() {
                EdgeInsets::default()
            } else {
                edge_insets_from_opt(current_touch_slop(CHECKBOX_INDICATOR_SIZE))
            }
        })
        .app_class(move || {
            Some(SharedString::from(checkbox_box_classes(
                has_label(),
                current_touch_row(),
            )))
        })
        .indicator_class(move || {
            Some(SharedString::from(checkbox_indicator_classes(
                props.invalid.get(),
            )))
        })
        .indicator(
            view()
                .app_class("items-center justify-center")
                .child(when(is_on, move || {
                    icon()
                        .name(move || {
                            if indeterminate.get() {
                                SharedString::from("minus")
                            } else {
                                SharedString::from("check")
                            }
                        })
                        .icon_class("size-3.5 text-primary-foreground")
                })),
        )
        .on_change(move |&next: &bool| cx.emit(CheckboxEvent::Change(next)))
        .child(when(has_label, move || {
            text(move || label.get().unwrap_or_default())
                .app_class("text-sm font-medium leading-snug text-foreground")
        }))
}

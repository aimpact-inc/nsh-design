//! Native Rust `Stepper`: the steps of a flow in a row or a column, after gpui-kit's stepper (a
//! 24 pt round marker with the step's number, or a check once done, joined by a rule that turns
//! `primary` behind the current step), each with its title and an optional description.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityCurrent, AccessibilityState};

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// One step of a [`Stepper`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct StepperItem {
    /// What the step is called.
    pub title: String,
    /// A line under the title.
    pub description: Option<String>,
}

impl StepperItem {
    /// A step called `title`, with no description.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    /// Adds a line under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Where a step stands against the current one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum StepState {
    /// Before the current step: done.
    Completed,
    /// The step the user is on.
    Current,
    /// After the current step.
    #[default]
    Upcoming,
}

impl StepState {
    /// The state of step `index` while the stepper is on step `current` (a `current` past the
    /// last step makes every step completed).
    pub const fn of(index: u32, current: u32) -> Self {
        if index < current {
            Self::Completed
        } else if index == current {
            Self::Current
        } else {
            Self::Upcoming
        }
    }

    /// Returns the canonical state name (`"completed"`, `"current"` or `"upcoming"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Current => "current",
            Self::Upcoming => "upcoming",
        }
    }
}

/// Classes of a step's 24 pt round marker in its state.
pub fn stepper_marker_classes(state: StepState) -> String {
    let tone = match state {
        StepState::Completed => "border-primary bg-primary text-primary-foreground",
        StepState::Current => "border-primary bg-background text-primary",
        StepState::Upcoming => "border-border bg-secondary text-muted-foreground",
    };
    cn(&[
        "size-6 shrink-0 items-center justify-center rounded-full border-2 text-xs font-medium tabular-nums",
        tone,
        MOTION_COLOR,
    ])
}

/// Classes of the rule after a step: `primary` once the step is done.
pub fn stepper_separator_classes(axis: Axis, completed: bool) -> String {
    cn(&[
        match axis {
            Axis::Horizontal => "h-0.5 flex-1 rounded-full",
            Axis::Vertical => "w-0.5 flex-1 min-h-4 rounded-full",
        },
        if completed { "bg-primary" } else { "bg-border" },
        MOTION_COLOR,
    ])
}

/// Classes of a step's title in its state.
pub fn stepper_title_classes(state: StepState) -> &'static str {
    match state {
        StepState::Upcoming => "text-sm font-medium text-muted-foreground",
        _ => "text-sm font-medium text-foreground",
    }
}

/// Classes of a step's description.
pub const STEPPER_DESCRIPTION_CLASS: &str = "text-xs text-muted-foreground";

/// Classes of a step's own box (the press target when the steps take presses).
pub fn stepper_step_classes(axis: Axis) -> String {
    cn(&[
        match axis {
            Axis::Horizontal => "gap-2 rounded-md",
            Axis::Vertical => "flex-row gap-3 rounded-md",
        },
        FOCUS_RING,
    ])
}

/// What screen readers hear for a step: "Shipping, step 2 of 4, completed".
pub fn stepper_step_label(title: &str, index: u32, count: u32, state: StepState) -> String {
    format!("{title}, step {} of {count}, {}", index + 1, state.as_str())
}

/// Props of [`Stepper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperProps {
    /// The steps, in order.
    #[prop(default)]
    pub items: Prop<Vec<StepperItem>>,
    /// The step the user is on, from 0 (the ones before it are completed; `items.len()` marks
    /// every step completed).
    #[prop(default)]
    pub current: Prop<u32>,
    /// `horizontal` (default: markers in a row, the titles under them) or `vertical` (markers
    /// in a column, the titles beside them). Read when the stepper is made.
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// The steps are buttons that report their index (`on_select`); otherwise they only show.
    #[prop(default)]
    pub clickable: Prop<bool>,
    /// What screen readers call the steps (default "Steps").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Test ID prefix of the steps, which are `<id>-0` to `<id>-<n-1>` (the TSX wrapper sets
    /// `<testID>-step`).
    pub step_test_id: Prop<Option<SharedString>>,
}

/// Events emitted by [`Stepper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepperEvent {
    /// A step was pressed (while `clickable`): its index.
    #[args(index)]
    Select(u32),
}

/// The steps of a flow: each a round marker (its number, or a check once done) and its title,
/// rules between them, the current step marked for screen readers.
#[component]
pub fn Stepper(props: StepperProps, cx: Scope<StepperEvent>) -> impl IntoElement {
    let axis = props.orientation.get_untracked();
    let (items, current, clickable) = (props.items, props.current, props.clickable);
    let step_id = props.step_test_id;
    let count = computed(move || items.with(|v| v.len() as u32));
    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Steps")),
            )
        })
        .app_class(match axis {
            Axis::Horizontal => "w-full flex-row items-start gap-2",
            Axis::Vertical => "gap-0",
        })
        .child(each(
            move || items.get().into_iter().enumerate().collect::<Vec<_>>(),
            |(i, item): &(usize, StepperItem)| (*i, item.title.clone()),
            move |entry, _| {
                let index = entry.get_untracked().0 as u32;
                let item = move || entry.get().1;
                let state = move || StepState::of(index, current.get());
                let last = move || index + 1 >= count.get();
                let marker = view()
                    .app_class(move || Some(SharedString::from(stepper_marker_classes(state()))))
                    .child(
                        when(
                            move || state() == StepState::Completed,
                            || {
                                icon()
                                    .name("check")
                                    .size(14.0)
                                    .icon_class(Some(SharedString::from("text-current")))
                            },
                        )
                        .otherwise(move || text((index + 1).to_string())),
                    );
                let separator = move || {
                    when(
                        move || !last(),
                        move || {
                            view().app_class(move || {
                                Some(SharedString::from(stepper_separator_classes(
                                    axis,
                                    state() == StepState::Completed,
                                )))
                            })
                        },
                    )
                };
                let words = view()
                    .app_class(match axis {
                        Axis::Horizontal => "gap-0.5 pr-2",
                        Axis::Vertical => "flex-1 gap-0.5 pb-6",
                    })
                    .child(text(move || item().title).app_class(move || {
                        Some(SharedString::from(stepper_title_classes(state())))
                    }))
                    .child(when(
                        move || item().description.is_some_and(|d| !d.is_empty()),
                        move || {
                            text(move || item().description.unwrap_or_default())
                                .app_class(STEPPER_DESCRIPTION_CLASS)
                        },
                    ));
                let step = view()
                    .when_some(step_id.get_untracked(), |v, id| {
                        v.test_id(&format!("{id}-{index}"))
                    })
                    .accessible(true)
                    .role(move || {
                        if clickable.get() {
                            AccessibilityRole::Button
                        } else {
                            AccessibilityRole::None
                        }
                    })
                    .label(move || {
                        SharedString::from(stepper_step_label(
                            &item().title,
                            index,
                            count.get(),
                            state(),
                        ))
                    })
                    .accessibility_state(move || AccessibilityState {
                        current: (state() == StepState::Current)
                            .then_some(AccessibilityCurrent::Step),
                        ..AccessibilityState::default()
                    })
                    .focusable(move || clickable.get())
                    .on_press(move |_: &()| {
                        if clickable.get_untracked() {
                            cx.emit(StepperEvent::Select(index));
                        }
                    })
                    .app_class(stepper_step_classes(axis));
                match axis {
                    // The marker and the rule to the next step in a row, the words under them.
                    Axis::Horizontal => view()
                        .app_class(move || {
                            Some(SharedString::from(if last() {
                                "shrink-0"
                            } else {
                                "flex-1 min-w-0"
                            }))
                        })
                        .child(
                            step.child(
                                view()
                                    .app_class("flex-row items-center gap-2")
                                    .child(marker)
                                    .child(separator()),
                            )
                            .child(words),
                        )
                        .into_element(),
                    // The marker over the rule down to the next step, the words beside them.
                    Axis::Vertical => step
                        .child(
                            view()
                                .app_class("items-center gap-1 self-stretch")
                                .child(marker)
                                .child(separator()),
                        )
                        .child(words)
                        .into_element(),
                }
            },
        ))
}

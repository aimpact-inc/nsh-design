//! Native Rust `Rating`: a row of Lucide stars, after gpui-kit's look (the filled stars in the
//! warning tone, a preview under the pointer), read by screen readers as one adjustable value.

use nsh_core::element::ImageSrc;
use nsh_core::keymap::When;
use nsh_core::{AccessibilityActionDef, AccessibilityValue, prelude::*};

use crate::assets::icon_svg_current_color;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};
use crate::runtime::{cached_icon_src, control_defaults};

/// Star size of a [`Rating`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum RatingSize {
    /// 16 pt stars.
    Sm,
    /// 20 pt stars.
    #[default]
    Md,
    /// 24 pt stars.
    Lg,
}

impl RatingSize {
    /// Returns the canonical size name (`"sm"`, `"md"` or `"lg"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Classes of the row of stars: a focus ring around the whole rating, dimmed while disabled.
pub fn rating_classes(disabled: bool) -> String {
    cn(&[
        "flex-row items-center gap-0.5 self-start rounded-sm",
        FOCUS_RING,
        if disabled { "opacity-50" } else { "" },
    ])
}

/// Classes of one star: its size, and the warning tone while filled (or previewed), else muted.
pub fn rating_star_classes(size: RatingSize, filled: bool) -> String {
    let size = match size {
        RatingSize::Sm => "size-4",
        RatingSize::Md => "size-5",
        RatingSize::Lg => "size-6",
    };
    let tone = if filled {
        control_defaults().status_text().warning
    } else {
        "text-muted-foreground"
    };
    cn(&["shrink-0", size, tone, MOTION_COLOR])
}

/// The value a press on star `star` (from 1) asks for, the rating standing at `value`: that
/// star's, or one less when it is the last star already filled (pressing it again clears it).
pub const fn rating_press_value(value: u32, star: u32) -> u32 {
    if value == star { star - 1 } else { star }
}

/// What screen readers hear as the value: "3 of 5".
pub fn rating_value_text(value: u32, max: u32) -> String {
    format!("{value} of {max}")
}

/// Props of [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// Controlled value, from 0 to `max`. Omit it (`None` / JS `undefined`) to let the rating
    /// keep its own from `default_value`.
    pub value: Prop<Option<u32>>,
    /// The value at first while `value` is omitted (default `0`).
    #[prop(default)]
    pub default_value: Prop<u32>,
    /// How many stars (default `5`).
    #[prop(default = 5)]
    pub max: Prop<u32>,
    /// Star size (`sm` 16 pt, `md` 20 pt, `lg` 24 pt).
    #[prop(default)]
    pub size: Prop<RatingSize>,
    /// No presses, keys or screen-reader changes; dims the stars.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows the value without taking changes, at full strength (a review's score).
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// What screen readers call the rating (default "Rating").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Test ID prefix of the stars, which are `<id>-1` to `<id>-<max>` (the TSX wrapper sets
    /// `<testID>-star`).
    pub star_test_id: Prop<Option<SharedString>>,
}

/// Events emitted by [`Rating`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// The value the user asks for (a press on a star, an arrow key, a screen reader's step).
    #[args(value)]
    Change(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Up,
    Down,
    Min,
    Max,
}

/// WAI-ARIA's slider keys: Right and Up raise, Left and Down lower, Home and End go to the ends.
const KEYS: &[(&str, bool, Step)] = &[
    ("right", true, Step::Up),
    ("up", true, Step::Up),
    ("left", true, Step::Down),
    ("down", true, Step::Down),
    ("home", false, Step::Min),
    ("end", false, Step::Max),
];

/// The filled star: Lucide's `star` with its outline filled in the current color.
fn filled_star_src() -> ImageSrc {
    icon_svg_current_color("star")
        .map(|markup| {
            ImageSrc::svg_markup(&markup.replacen("fill=\"none\"", "fill=\"currentColor\"", 1))
        })
        .unwrap_or_else(|| ImageSrc::from(""))
}

/// A row of `max` stars that sets a value from 0 to `max`: a press on a star (again on the last
/// filled one to clear it), the arrow keys, Home and End while focused, or a screen reader's
/// increment and decrement. The stars under the pointer preview the value they would set.
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let (value, max, size) = (props.value, props.max, props.size);
    let (disabled, readonly) = (props.disabled, props.readonly);
    let own = signal(props.default_value.get_untracked());
    let shown = computed(move || value.get().unwrap_or_else(|| own.get()).min(max.get()));
    let interactive = move || !disabled.get() && !readonly.get();
    let hovered = signal(0_u32);
    let focused = signal(false);
    let set = move |next: u32| {
        let next = next.min(max.get_untracked());
        if next == shown.get_untracked() {
            return;
        }
        if value.get_untracked().is_none() {
            own.set(next);
        }
        cx.emit(RatingEvent::Change(next));
    };
    let step = move |step: Step| {
        let now = shown.get_untracked();
        set(match step {
            Step::Up => now.saturating_add(1),
            Step::Down => now.saturating_sub(1),
            Step::Min => 0,
            Step::Max => max.get_untracked(),
        });
    };
    // The keys are the rating's while it has the keyboard focus.
    effect(move || {
        if !(focused.get() && interactive()) {
            return;
        }
        for &(keystroke, repeat, action) in KEYS {
            on_key_with(
                keystroke,
                KeyOptions {
                    when: When::NotEditing,
                    repeat,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| step(action),
            );
        }
    });
    let (outline, filled) = (cached_icon_src("star"), filled_star_src());
    let star_id = props.star_test_id;
    let action = |name: &str| AccessibilityActionDef {
        name: name.into(),
        label: None,
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .optional_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Rating")),
            )
        })
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(max.get() as f32),
                now: Some(shown.get() as f32),
                text: Some(rating_value_text(shown.get(), max.get()).into()),
                ..Default::default()
            })
        })
        .disabled(move || disabled.get())
        .accessibility_actions(move || {
            if interactive() {
                vec![action("increment"), action("decrement")]
            } else {
                Vec::new()
            }
        })
        .on_accessibility_action(move |name: &str| {
            if !interactive() {
                return;
            }
            match name {
                "increment" => step(Step::Up),
                "decrement" => step(Step::Down),
                _ => {}
            }
        })
        .focusable(interactive)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(0))
        .app_class(move || Some(SharedString::from(rating_classes(disabled.get()))))
        .child(each(
            move || (1..=max.get()).collect::<Vec<_>>(),
            |star: &u32| *star,
            move |entry, _| {
                let star = entry.get_untracked();
                let lit = move || {
                    let hover = hovered.get();
                    if hover > 0 && interactive() {
                        star <= hover
                    } else {
                        star <= shown.get()
                    }
                };
                let (outline, filled) = (outline.clone(), filled.clone());
                view()
                    .when_some(star_id.get_untracked(), |v, id| {
                        v.test_id(&format!("{id}-{star}"))
                    })
                    .app_class("p-0.5")
                    .disabled(move || !interactive())
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(star))
                    .on_press(move |_: &()| set(rating_press_value(shown.get_untracked(), star)))
                    .child(
                        svg(move || {
                            if lit() {
                                filled.clone()
                            } else {
                                outline.clone()
                            }
                        })
                        .pointer_events(PointerEvents::None)
                        .app_class(move || {
                            Some(SharedString::from(rating_star_classes(size.get(), lit())))
                        }),
                    )
            },
        ))
}

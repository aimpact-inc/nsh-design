//! Native Rust `NumberInput` built on `nsh_base::number_input()`: an `Input`-looking field with
//! minus and plus buttons (or a stacked pair on its right), over NSH's number rules (steps,
//! `min` / `max`, the number mask, spin-button keys and screen readers).

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{InputSize, MOTION_COLOR, cn, field_text, input_group_box};

/// Classes of the whole field (one bordered frame around the text and its buttons).
pub fn number_input_box(size: InputSize, invalid: bool, disabled: bool) -> String {
    let height = match size {
        InputSize::Default => "h-9",
        InputSize::Sm => "h-8",
    };
    cn(&[
        height,
        "flex-row items-stretch overflow-hidden",
        &input_group_box(invalid, disabled),
    ])
}

/// Classes of the text between the buttons; numbers are tabular so steps don't shift them.
pub fn number_input_text_classes(controls_right: bool) -> String {
    cn(&[
        "min-w-0 flex-1 self-stretch bg-transparent px-3 tabular-nums",
        if controls_right { "" } else { "text-center" },
        &field_text(false),
    ])
}

/// Classes of a step button on either side of the text (`side` buttons), or of each half of the
/// stacked pair (`stacked`).
pub fn number_input_button_classes(size: InputSize, stacked: bool) -> String {
    let width = match (stacked, size) {
        (true, _) => "w-7 flex-1",
        (false, InputSize::Default) => "w-9 self-stretch",
        (false, InputSize::Sm) => "w-8 self-stretch",
    };
    cn(&[
        width,
        "items-center justify-center text-muted-foreground",
        "hover:bg-accent hover:text-accent-foreground active:bg-accent",
        "disabled:pointer-events-none disabled:opacity-50",
        MOTION_COLOR,
    ])
}

/// Classes of the column that stacks the up and down buttons on the right.
pub const NUMBER_INPUT_CONTROLS_CLASS: &str = "self-stretch border-l border-input";

/// Classes of the `prefix` / `suffix` text (a currency sign, a unit).
pub const NUMBER_INPUT_AFFIX_CLASS: &str = "self-center px-0 text-sm text-muted-foreground";

/// Props of [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberInputProps {
    /// Controlled value, `None` for an empty field. Omit to let the field keep its own.
    pub value: Prop<Option<f64>>,
    /// The value at first while `value` is omitted (default empty).
    pub default_value: Prop<Option<f64>>,
    /// Smallest value; steps stop at it and a typed value is held to it on blur or Enter.
    pub min: Prop<Option<f64>>,
    /// Largest value, as `min` from above.
    pub max: Prop<Option<f64>>,
    /// How far a button, Up or Down goes (default `1`; Page Up / Down go ten steps).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Field height: `default` (36 pt) or `sm` (32 pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// The buttons stack on the right (chevrons) instead of minus before and plus after the text.
    /// Read when the field is made.
    #[prop(default)]
    pub controls_right: Prop<bool>,
    /// Destructive border and ring.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// No typing, steps or focus; dims the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Selectable but not changeable; the buttons are disabled.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Shown while the field is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Muted text before the number (a currency sign).
    pub prefix: Prop<Option<SharedString>>,
    /// Muted text after the number (a unit).
    pub suffix: Prop<Option<SharedString>>,
    /// What screen readers say for the field when no visible label names it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the field (its help or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Events emitted by [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberInputEvent {
    /// The number the field reads as (`None` while empty), on typing, a step or blur.
    #[args(value)]
    Change(Option<f64>),
    /// Return / Enter, with the value held to `min` and `max`.
    #[args(value)]
    Submit(Option<f64>),
    /// The field took the keyboard focus.
    Focus,
    /// The field lost the keyboard focus.
    Blur,
}

fn affix(text_value: Prop<Option<SharedString>>, side: &'static str) -> impl IntoElement {
    let shown = move || text_value.get().is_some_and(|t| !t.is_empty());
    when(shown, move || {
        text(move || text_value.get().unwrap_or_default()).app_class(cn(&[
            NUMBER_INPUT_AFFIX_CLASS,
            if side == "start" { "pl-3" } else { "pr-3" },
        ]))
    })
}

/// A number field in `Input`'s frame: minus and plus buttons beside the text, or a chevron pair on
/// its right with `controls_right`. Tabular digits, `prefix` / `suffix` text, `invalid` ring.
#[component]
pub fn NumberInput(props: NumberInputProps, cx: Scope<NumberInputEvent>) -> impl IntoElement {
    let size = props.size;
    let right = props.controls_right.get_untracked();
    let invalid = props.invalid;
    let disabled = props.disabled;
    let (down_icon, up_icon) = if right {
        ("chevron-down", "chevron-up")
    } else {
        ("minus", "plus")
    };
    // The test ids let tests and agents press a button by its part
    // (`id:<field> >> id:increment`), since the buttons show icons only.
    let glyph = move |name: &'static str, part: &'static str| {
        icon()
            .test_id(part)
            .name(name)
            .size(if right { 12.0 } else { 16.0 })
            .icon_class(Some(SharedString::from("text-current")))
    };

    nsh_base::number_input()
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .disabled(disabled)
        .readonly(props.readonly)
        .placeholder(props.placeholder)
        .accessibility_label(props.accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .controls_right(right)
        .app_class(move || {
            SharedString::from(number_input_box(size.get(), invalid.get(), disabled.get()))
        })
        .input_class(Some(SharedString::from(number_input_text_classes(right))))
        .decrement_button_class(move || {
            Some(SharedString::from(cn(&[
                &number_input_button_classes(size.get(), right),
                if right {
                    "border-t border-input"
                } else {
                    "border-r border-input"
                },
            ])))
        })
        .increment_button_class(move || {
            Some(SharedString::from(cn(&[
                &number_input_button_classes(size.get(), right),
                if right { "" } else { "border-l border-input" },
            ])))
        })
        .controls_class(Some(SharedString::from(NUMBER_INPUT_CONTROLS_CLASS)))
        .decrement_button(glyph(down_icon, "decrement"))
        .increment_button(glyph(up_icon, "increment"))
        .prefix(affix(props.prefix, "start"))
        .suffix(affix(props.suffix, "end"))
        .on_change(move |value: &Option<f64>| cx.emit(NumberInputEvent::Change(*value)))
        .on_submit(move |value: &Option<f64>| cx.emit(NumberInputEvent::Submit(*value)))
        .on_focus(move |_: &()| cx.emit(NumberInputEvent::Focus))
        .on_blur(move |_: &()| cx.emit(NumberInputEvent::Blur))
}

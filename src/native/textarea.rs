//! Native Rust `Textarea`, `TextareaBase`, and `InputGroupTextarea` components built on
//! `nsh_base::input().multiline(true)`.

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::native::input::{InputEvent, SelectedRange, parse_auto_fill, wire_input_events};
use crate::recipes::{INPUT_GROUP_TEXTAREA_FRAME, cn, field_text, textarea_box};

/// Shared props of multi-line [`Textarea`] and [`InputGroupTextarea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextareaProps {
    /// Controlled text value. Omit (`None`) for an uncontrolled textarea.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value for an uncontrolled textarea.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Marks the textarea invalid (destructive border/ring and `accessibilityState.invalid`).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Switches to the monospace family (`font-mono`), for prompts, logs, or commands.
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Disables focus, editing, and dims the field (`disabled` and `readonly` are both enforced).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Prevents edits while still allowing focus, selection, and copy.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Requests keyboard focus when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the textarea takes focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Maximum Unicode scalar (`char`) length accepted by user edits.
    pub max_length: Prop<Option<u32>>,
    /// Software keyboard layout.
    pub keyboard_type: Prop<Option<KeyboardType>>,
    /// Software keyboard return key label.
    pub return_key_type: Prop<Option<ReturnKeyType>>,
    /// Automatic capitalization mode.
    pub auto_capitalize: Prop<Option<AutoCapitalize>>,
    /// System spelling/autocorrect toggle (defaults to `true`).
    pub auto_correct: Prop<Option<bool>>,
    /// Autofill hint (`autoComplete`).
    pub auto_complete: Prop<Option<SharedString>>,
    /// What Return does: `"newline"` (default), `"submit"`, or `"blurAndSubmit"`.
    pub submit_behavior: Prop<Option<SubmitBehavior>>,
    /// Controlled selection range in UTF-16 code units.
    pub selected_range: Prop<Option<SelectedRange>>,
    /// Screen-reader name for the textarea.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Screen-reader hint read after the label.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Element describing this textarea (such as a description or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Props of [`TextareaBase`] (the shared multi-line input with a caller-provided frame recipe).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextareaBaseProps {
    /// Outer frame classes applied beneath `field_text(mono)`. Defaults to `textarea_box(invalid)`.
    pub frame: Prop<Option<SharedString>>,
    /// Controlled text value. Omit (`None`) for an uncontrolled textarea.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value for an uncontrolled textarea.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Marks the textarea invalid (`accessibilityState.invalid` and fallback frame).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Switches to the monospace family (`font-mono`).
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Disables focus, editing, and dims the field (`disabled` and `readonly` are both enforced).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Prevents edits while still allowing focus, selection, and copy.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Requests keyboard focus when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the textarea takes focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Maximum Unicode scalar (`char`) length accepted by user edits.
    pub max_length: Prop<Option<u32>>,
    /// Software keyboard layout.
    pub keyboard_type: Prop<Option<KeyboardType>>,
    /// Software keyboard return key label.
    pub return_key_type: Prop<Option<ReturnKeyType>>,
    /// Automatic capitalization mode.
    pub auto_capitalize: Prop<Option<AutoCapitalize>>,
    /// System spelling/autocorrect toggle (defaults to `true`).
    pub auto_correct: Prop<Option<bool>>,
    /// Autofill hint (`autoComplete`).
    pub auto_complete: Prop<Option<SharedString>>,
    /// What Return does: `"newline"` (default), `"submit"`, or `"blurAndSubmit"`.
    pub submit_behavior: Prop<Option<SubmitBehavior>>,
    /// Controlled selection range in UTF-16 code units.
    pub selected_range: Prop<Option<SelectedRange>>,
    /// Screen-reader name for the textarea.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Screen-reader hint read after the label.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Element describing this textarea.
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

#[allow(clippy::too_many_arguments)]
fn build_textarea(
    value: Prop<Option<SharedString>>,
    default_value: Prop<Option<SharedString>>,
    placeholder: Prop<Option<SharedString>>,
    invalid: Prop<bool>,
    mono: Prop<bool>,
    disabled: Prop<bool>,
    readonly: Prop<bool>,
    auto_focus: Prop<bool>,
    select_text_on_focus: Prop<bool>,
    max_length: Prop<Option<u32>>,
    keyboard_type: Prop<Option<KeyboardType>>,
    return_key_type: Prop<Option<ReturnKeyType>>,
    auto_capitalize: Prop<Option<AutoCapitalize>>,
    auto_correct: Prop<Option<bool>>,
    auto_complete: Prop<Option<SharedString>>,
    submit_behavior: Prop<Option<SubmitBehavior>>,
    selected_range: Prop<Option<SelectedRange>>,
    accessibility_label: Prop<Option<SharedString>>,
    accessibility_hint: Prop<Option<SharedString>>,
    accessibility_described_by: Prop<Option<ElementTarget>>,
    frame_fn: impl Fn() -> String + 'static,
    cx: Scope<InputEvent>,
) -> nsh_base::Input {
    let controlled = value.get_untracked().is_some();
    let has_max_length = max_length.get_untracked().is_some();
    let has_submit_behavior = submit_behavior.get_untracked().is_some();
    let has_selected_range = selected_range.get_untracked().is_some();

    let el = nsh_base::input()
        .multiline(true)
        .when(controlled, |el| {
            el.value(move || {
                value
                    .get()
                    .map(|s| s.as_str().to_owned())
                    .unwrap_or_default()
            })
        })
        .when(!controlled, |el| {
            el.when_some(default_value.get_untracked(), |el, v| {
                el.default_value(v.as_str().to_owned())
            })
        })
        .placeholder(move || {
            placeholder
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default()
        })
        .readonly(move || readonly.get() || disabled.get())
        .disabled(disabled)
        .auto_focus(auto_focus)
        .select_text_on_focus(select_text_on_focus)
        .when(has_max_length, |el| {
            el.max_length(move || max_length.get().unwrap_or(u32::MAX))
        })
        .keyboard_type(move || keyboard_type.get().unwrap_or_default())
        .return_key_type(move || return_key_type.get().unwrap_or_default())
        .auto_capitalize(move || auto_capitalize.get().unwrap_or_default())
        .auto_correct(move || auto_correct.get().unwrap_or(true))
        .auto_fill(move || parse_auto_fill(auto_complete.get()))
        .when(has_submit_behavior, |el| {
            el.submit_behavior(move || submit_behavior.get().unwrap_or(SubmitBehavior::Newline))
        })
        .when(has_selected_range, |el| {
            el.selected_range(move || {
                let r = selected_range.get().unwrap_or_default();
                (r.start, r.end.unwrap_or(r.start))
            })
        })
        .optional_label(accessibility_label)
        .optional_hint(accessibility_hint)
        .accessibility_described_by_target(accessibility_described_by)
        .accessibility_state(move || AccessibilityState {
            disabled: disabled.get(),
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            Some(SharedString::from(cn(&[
                &frame_fn(),
                &field_text(mono.get()),
            ])))
        });

    wire_input_events(el, cx)
}

/// Multi-line input primitive sharing all textarea behavior while taking an explicit `frame` class
/// recipe (used directly by custom-framed composers and `TextareaBase` in TSX).
#[component]
pub fn TextareaBase(props: TextareaBaseProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let frame = props.frame;
    let invalid = props.invalid;
    build_textarea(
        props.value,
        props.default_value,
        props.placeholder,
        props.invalid,
        props.mono,
        props.disabled,
        props.readonly,
        props.auto_focus,
        props.select_text_on_focus,
        props.max_length,
        props.keyboard_type,
        props.return_key_type,
        props.auto_capitalize,
        props.auto_correct,
        props.auto_complete,
        props.submit_behavior,
        props.selected_range,
        props.accessibility_label,
        props.accessibility_hint,
        props.accessibility_described_by,
        move || {
            frame
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_else(|| textarea_box(invalid.get()))
        },
        cx,
    )
}

/// Styled multi-line `Textarea` built on `nsh_base::input().multiline(true)` with `textarea_box`
/// (`min-h-16 px-3 py-2` + `field_frame(invalid)`) and `field_text(mono)`.
#[component]
pub fn Textarea(props: TextareaProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let invalid = props.invalid;
    build_textarea(
        props.value,
        props.default_value,
        props.placeholder,
        props.invalid,
        props.mono,
        props.disabled,
        props.readonly,
        props.auto_focus,
        props.select_text_on_focus,
        props.max_length,
        props.keyboard_type,
        props.return_key_type,
        props.auto_capitalize,
        props.auto_correct,
        props.auto_complete,
        props.submit_behavior,
        props.selected_range,
        props.accessibility_label,
        props.accessibility_hint,
        props.accessibility_described_by,
        move || textarea_box(invalid.get()),
        cx,
    )
}

/// Borderless multi-line input sized for an [`crate::native::InputGroup`] composer (`min-h-12
/// max-h-60 self-stretch bg-transparent px-3 pt-3 pb-1`).
#[component]
pub fn InputGroupTextarea(props: TextareaProps, cx: Scope<InputEvent>) -> impl IntoElement {
    build_textarea(
        props.value,
        props.default_value,
        props.placeholder,
        props.invalid,
        props.mono,
        props.disabled,
        props.readonly,
        props.auto_focus,
        props.select_text_on_focus,
        props.max_length,
        props.keyboard_type,
        props.return_key_type,
        props.auto_capitalize,
        props.auto_correct,
        props.auto_complete,
        props.submit_behavior,
        props.selected_range,
        props.accessibility_label,
        props.accessibility_hint,
        props.accessibility_described_by,
        || INPUT_GROUP_TEXTAREA_FRAME.to_owned(),
        cx,
    )
}

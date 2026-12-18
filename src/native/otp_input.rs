//! Native Rust `OtpInput` built on `nsh_base::otp_input()`: after gpui-kit's and shadcn/ui's
//! look, a row of 36 pt boxes in Input's frame (the box that takes the next character ringed
//! while focused, a blinking caret in it), digits or letters and digits, an optional dash
//! between two halves, masked or not.

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{MOTION_COLOR, cn};

pub use nsh_base::OtpInputValidationType;

/// Side of a box, in points (`size-9`).
pub const OTP_CELL_SIZE: f32 = 36.0;
/// Space between two boxes of a group, in points (`gap-2`).
pub const OTP_CELL_GAP: f32 = 8.0;
/// Space between the two halves while `separator` is on, in points (`gap-6`), the dash in it.
pub const OTP_GROUP_GAP: f32 = 24.0;
/// Classes of the caret in the empty box that takes the next character.
pub const OTP_CARET_CLASS: &str = "h-4 w-px bg-foreground";
/// Classes of the dash between the halves.
pub const OTP_SEPARATOR_CLASS: &str = "text-muted-foreground";

/// Classes of each box: Input's frame (`border-input`, or the destructive ring while
/// `invalid`), ringed while it takes the next character with the focus.
pub fn otp_cell_classes(invalid: bool) -> String {
    cn(&[
        "size-9 items-center justify-center rounded-md border bg-transparent shadow-xs dark:bg-input/30",
        "text-sm font-medium text-foreground tabular-nums",
        if invalid {
            "border-destructive ring-[3px] ring-destructive/20 dark:ring-destructive/40"
        } else {
            "border-input focus:border-ring focus:ring-[3px] focus:ring-ring/50"
        },
        MOTION_COLOR,
        "disabled:opacity-50",
    ])
}

/// Classes of a group of boxes.
pub const OTP_GROUP_CLASS: &str = "flex-row items-center gap-2";

/// Classes of the input's row of groups: the halves further apart while `separator` is on.
pub const fn otp_root_classes(separator: bool) -> &'static str {
    if separator {
        "flex-row items-center gap-6"
    } else {
        "flex-row items-center gap-2"
    }
}

/// Where the dash starts from the input's left edge, in points, for `length` boxes split in two
/// halves (the first takes the odd one): after the first half and half the gap, less half the
/// 16 pt dash.
pub fn otp_separator_offset(length: u32) -> f32 {
    let first = length.div_ceil(2).max(1) as f32;
    first * OTP_CELL_SIZE + (first - 1.0) * OTP_CELL_GAP + OTP_GROUP_GAP / 2.0 - 8.0
}

/// Props of [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// How many characters the code has: one box each (default 6).
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// The code (controlled: set it from `on_change`). Omit it to let the input keep its own
    /// from `default_value`.
    pub value: Prop<Option<SharedString>>,
    /// The code at first while `value` is omitted.
    pub default_value: Prop<Option<SharedString>>,
    /// `numeric` (digits, the number pad; default) or `alphanumeric` (ASCII letters and digits,
    /// letters upper-cased).
    #[prop(default)]
    pub validation_type: Prop<OtpInputValidationType>,
    /// Filled boxes show a bullet, and screen readers do not read the code.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// A dash between the two halves of the boxes (3 – 3 for six).
    #[prop(default)]
    pub separator: Prop<bool>,
    /// The destructive ring on every box (a wrong code).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// No focus and no editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the field (default "Verification code, 6 digits").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// The user changed the code (typed, deleted, pasted, autofilled): the new code.
    #[args(value)]
    Change(SharedString),
    /// The user's change filled the last box, after `Change`: the code, to verify.
    #[args(value)]
    Complete(SharedString),
}

/// A one-time code (a text message's, an authenticator's) entered into boxes: typing fills the
/// next box, Backspace empties the last, a paste or the system's autofill fills them all.
#[component]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let length = props.length;
    let separator = props.separator;
    let invalid = props.invalid;
    let label = props.accessibility_label;
    let validation = props.validation_type;
    view()
        .app_class("self-start")
        .child(
            nsh_base::otp_input()
                .length(length)
                .value(props.value)
                .default_value(props.default_value)
                .validation_type(validation)
                .masked(props.masked)
                .disabled(props.disabled)
                .groups(move || if separator.get() { 2_u32 } else { 1 })
                .accessibility_label(move || {
                    Some(label.get().unwrap_or_else(|| {
                        let unit = match validation.get() {
                            OtpInputValidationType::Numeric => "digits",
                            OtpInputValidationType::Alphanumeric => "characters",
                        };
                        SharedString::from(format!("Verification code, {} {unit}", length.get()))
                    }))
                })
                .app_class(move || Some(SharedString::from(otp_root_classes(separator.get()))))
                .group_class(Some(SharedString::from(OTP_GROUP_CLASS)))
                .cell_class(move || Some(SharedString::from(otp_cell_classes(invalid.get()))))
                .caret_class(Some(SharedString::from(OTP_CARET_CLASS)))
                .on_change(move |value: &SharedString| {
                    cx.emit(OtpInputEvent::Change(value.clone()))
                })
                .on_complete(move |e: &nsh_base::OtpInputCompleteEvent| {
                    cx.emit(OtpInputEvent::Complete(e.value.clone()))
                }),
        )
        .child(when(
            move || separator.get() && length.get() > 1,
            move || {
                view()
                    .app_class(move || {
                        Some(SharedString::from(format!(
                            "absolute inset-y-0 left-[{}px] justify-center",
                            otp_separator_offset(length.get())
                        )))
                    })
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .child(
                        icon()
                            .name("minus")
                            .size(16.0)
                            .icon_class(Some(SharedString::from(OTP_SEPARATOR_CLASS))),
                    )
            },
        ))
}

//! Native Rust `Input` (root styled field), `InputGroupInput` (borderless inline input), and
//! `TypographyInput` (unstyled font-aware `nsh-design/typography` input) built on
//! `nsh_base::input()`.

use std::cell::Cell;
use std::sync::Arc;

use nsh_core::element::{
    AutoFill, ElementTarget, InputPartStyle, JsHost, JsIn, JsKind, JsOwned, JsValue, PropError,
    Style, TsTypes,
};
use nsh_core::prelude::*;
use nsh_core::{ImageData, PasteEvent, ScrollbarSetting};

use crate::native::typography::merge_text_base_with_user;
use crate::recipes::{
    INPUT_GROUP_INPUT_FRAME, InputSize, InputType, cn, field_text, input_box,
};

/// The `max_length` of an input without one: the prop takes a number, so "none" has to be one no text reaches. The web
/// platform adds the text's length to it and stores it in the DOM's signed 32-bit `maxLength`, which throws below zero,
/// so it stays well under `i32::MAX`.
pub(crate) const NO_MAX_LENGTH: u32 = 1 << 30;

/// Controlled UTF-16 selection range (`end` defaults to `start`, placing a caret).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
pub struct SelectedRange {
    /// Selection start offset in UTF-16 code units.
    pub start: u32,
    /// Optional selection end offset in UTF-16 code units (defaults to `start`).
    pub end: Option<u32>,
}

/// JS-bridge wrapper around [`nsh_core::PasteEvent`] preserving `text`, `html`, `files: File[]`,
/// `tooLarge: UnreadFile[]`, and `uris: string[]` across the Rust/TSX boundary.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PastePayload(pub PasteEvent);

impl From<PasteEvent> for PastePayload {
    fn from(event: PasteEvent) -> Self {
        Self(event)
    }
}

impl JsValue for PastePayload {
    fn ts_type(_types: &mut TsTypes) -> String {
        "{ text: string; html: string; files: File[]; tooLarge: { name: string; type: string; size: number }[]; uris: string[] }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("PasteEvent is output-only"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        host.set_field(obj, "text", host.new_string(&self.0.text)?)?;
        host.set_field(obj, "html", host.new_string(&self.0.html)?)?;

        let mut files = Vec::with_capacity(self.0.files.len());
        for file in &self.0.files {
            let data = ImageData::new(file.data.clone());
            files.push(host.new_file(&data, &file.mime, &file.name, None)?);
        }
        host.set_field(obj, "files", host.new_array(files)?)?;

        let mut too_large = Vec::with_capacity(self.0.too_large.len());
        for file in &self.0.too_large {
            let entry = JsOwned::new(host, host.new_object()?);
            let raw = entry.get().raw();
            host.set_field(raw, "name", host.new_string(&file.name)?)?;
            host.set_field(raw, "type", host.new_string(&file.mime)?)?;
            host.set_field(raw, "size", host.new_number(file.len as f64))?;
            too_large.push(entry.into_raw());
        }
        host.set_field(obj, "tooLarge", host.new_array(too_large)?)?;

        let mut uris = Vec::with_capacity(self.0.uris.len());
        for uri in &self.0.uris {
            uris.push(host.new_string(uri)?);
        }
        host.set_field(obj, "uris", host.new_array(uris)?)?;
        Ok(owned)
    }
}

/// JS-bridge wrapper around [`nsh_core::ScrollbarSetting`] accepting a boolean or `ScrollbarTheme`
/// object from TSX while supporting full [`ScrollbarSetting`] values in Rust.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollbarProp(pub ScrollbarSetting);

impl From<bool> for ScrollbarProp {
    fn from(shown: bool) -> Self {
        Self(ScrollbarSetting::from(shown))
    }
}

impl From<ScrollbarSetting> for ScrollbarProp {
    fn from(setting: ScrollbarSetting) -> Self {
        Self(setting)
    }
}

impl JsValue for ScrollbarProp {
    fn ts_type(_types: &mut TsTypes) -> String {
        "boolean | object".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self(ScrollbarSetting::Shown)),
            JsKind::Bool => Ok(Self(ScrollbarSetting::from(
                value.as_bool().unwrap_or(true),
            ))),
            JsKind::Object => Ok(Self(ScrollbarSetting::Themed(Arc::new(value.to_json()?)))),
            _ => Err(value.expected("a boolean or ScrollbarTheme object")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            ScrollbarSetting::Shown | ScrollbarSetting::ThemeValue(_) => {
                Ok(JsOwned::new(host, host.new_bool(true)))
            }
            ScrollbarSetting::Hidden => Ok(JsOwned::new(host, host.new_bool(false))),
            ScrollbarSetting::Themed(json) => Ok(JsOwned::new(host, host.json(json)?)),
        }
    }
}

/// Events emitted by [`Input`], [`InputGroupInput`], [`TypographyInput`], and textarea controls.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    /// The user edited the text (`{ value }`).
    #[args(value)]
    Change(SharedString),
    /// The return key submitted the input (`{ text }`).
    #[args(text)]
    Submit(SharedString),
    /// A key was pressed before the text changed (`{ key }`).
    #[args(key)]
    KeyPress(SharedString),
    /// The input gained keyboard focus.
    Focus,
    /// The input lost keyboard focus.
    Blur,
    /// The selection or caret moved (`{ start, end }` in UTF-16 code units).
    #[args(start, end)]
    SelectionChange(u32, u32),
    /// The caret moved within the input (`{ bounds, pageBounds }`).
    #[args(bounds, page_bounds)]
    CaretMove(Bounds<Points>, Bounds<Points>),
    /// The user pasted text, files, or local file URLs into the input.
    #[args(event)]
    Paste(PastePayload),
    /// An input method's composition started, changed, or ended (`{ composing, text }`).
    #[args(composing, text)]
    CompositionChange(bool, SharedString),
    /// The text content size changed (`{ size }`).
    #[args(size)]
    ContentSizeChange(Size<Points>),
}

/// Parses an `autoComplete` / `textContentType` string into `nsh_core::element::AutoFill`.
pub(crate) fn parse_auto_fill(value: Option<SharedString>) -> AutoFill {
    value
        .as_deref()
        .and_then(AutoFill::parse)
        .unwrap_or_default()
}

/// Applies `selected_range` both at initial mount (if `Some`) and reactively on subsequent
/// transitions to `Some(...)`, without clobbering the user's selection when `selected_range`
/// starts as `None` or transitions `Some -> None`.
pub(crate) fn bind_reactive_selected_range(
    el: nsh_base::Input,
    selected_range: Prop<Option<SelectedRange>>,
) -> nsh_base::Input {
    let inner_ref = element_ref();
    let initial = selected_range.get_untracked();
    let last = Cell::new(initial);
    effect(move || {
        let next = selected_range.get();
        if next != last.get() {
            last.set(next);
            if let Some(r) = next {
                inner_ref.set_selection(r.start, r.end.unwrap_or(r.start));
            }
        }
    });
    el.element_ref(&inner_ref).when_some(initial, |el, r| {
        el.selected_range((r.start, r.end.unwrap_or(r.start)))
    })
}

/// Binds the text of a field whose `value` and `default_value` can each arrive after mount.
///
/// `nsh_base::Input::value` takes a `String`, not an `Option`, and NSH sends it only when it
/// differs from the last one bound. The field therefore keeps its own text while `value` is
/// `None`, so a later `Some("")` still differs from what the user typed and clears it.
pub(crate) fn bind_text(
    el: nsh_base::Input,
    value: Prop<Option<SharedString>>,
    default_value: Prop<Option<SharedString>>,
) -> nsh_base::Input {
    let initial = value
        .get_untracked()
        .is_none()
        .then(|| default_value.get_untracked());
    // As in NSH, the first default applies until a value or a default has been set.
    let unset = Cell::new(initial == Some(None));
    let own_text = signal(initial.flatten().unwrap_or_default());
    effect(move || {
        if value.get().is_some() {
            unset.set(false);
            untracked(|| own_text.set(SharedString::default()));
        } else if let Some(text) = default_value.get()
            && unset.replace(false)
        {
            untracked(|| own_text.set(text));
        }
    });
    el.value(move || {
        value
            .get()
            .unwrap_or_else(|| own_text.get())
            .as_str()
            .to_owned()
    })
    .on_change(move |text: &str| {
        if value.get_untracked().is_none() {
            own_text.set(SharedString::from(text.to_owned()));
        }
    })
}

/// Attaches the standard single-delivery event forwarders to an `nsh_base::Input`.
pub(crate) fn wire_input_events(
    el: nsh_base::Input,
    cx: Scope<InputEvent>,
) -> nsh_base::Input {
    el.on_change(move |v: &str| cx.emit(InputEvent::Change(SharedString::from(v.to_owned()))))
        .on_submit(move |t: &str| cx.emit(InputEvent::Submit(SharedString::from(t.to_owned()))))
        .on_key_press(move |k: &str| cx.emit(InputEvent::KeyPress(SharedString::from(k.to_owned()))))
        .on_focus(move |_: &()| cx.emit(InputEvent::Focus))
        .on_blur(move |_: &()| cx.emit(InputEvent::Blur))
        .on_selection_change(move |sel: &Selection| {
            cx.emit(InputEvent::SelectionChange(sel.start, sel.end));
        })
        .on_caret_move(move |caret: &CaretEvent| {
            cx.emit(InputEvent::CaretMove(caret.bounds, caret.page_bounds));
        })
        .on_paste(move |paste: &PasteEvent| {
            cx.emit(InputEvent::Paste(PastePayload(paste.clone())));
        })
        .on_composition_change(move |comp: &Composition| {
            cx.emit(InputEvent::CompositionChange(
                comp.composing,
                SharedString::from(comp.text.clone()),
            ));
        })
        .on_content_size_change(move |sz: &Size<Points>| {
            cx.emit(InputEvent::ContentSizeChange(*sz));
        })
}

/// Props of root styled [`Input`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    /// Entry mode: `"text"` (default) or `"password"` (masked).
    #[prop(default, rename = "type")]
    pub input_type: Prop<InputType>,
    /// Height scale: `"default"` (`h-9`, 36 pt) or `"sm"` (`h-8`, 32 pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// Switches to the monospace family (`font-mono`), for identifiers, paths, or numbers.
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Controlled text value. Omit (`None`) for an uncontrolled input.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value for an uncontrolled input.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Marks the field invalid (destructive border/ring and `accessibilityState.invalid`).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Disables focus, editing, and dims the field (`disabled` and `readonly` are both enforced).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Prevents edits while still allowing focus, selection, and copy.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Requests keyboard focus when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the input takes focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Maximum Unicode scalar (`char`) length accepted by user edits.
    pub max_length: Prop<Option<u32>>,
    /// Software keyboard layout (`"default"`, `"email-address"`, `"number-pad"`, `"phone-pad"`, `"url"`, etc.).
    pub keyboard_type: Prop<Option<KeyboardType>>,
    /// Software keyboard return key label (`"default"`, `"done"`, `"go"`, `"next"`, `"search"`, `"send"`).
    pub return_key_type: Prop<Option<ReturnKeyType>>,
    /// Automatic capitalization mode (`"none"`, `"sentences"`, `"words"`, `"characters"`).
    pub auto_capitalize: Prop<Option<AutoCapitalize>>,
    /// System spelling/autocorrect toggle (defaults to `true`).
    pub auto_correct: Prop<Option<bool>>,
    /// Autofill hint (`"username"`, `"current-password"`, `"email"`, `"one-time-code"`, `"off"`, etc.).
    pub auto_complete: Prop<Option<SharedString>>,
    /// Return key behavior (`"submit"`, `"blurAndSubmit"`, `"newline"`).
    pub submit_behavior: Prop<Option<SubmitBehavior>>,
    /// Controlled selection range in UTF-16 code units.
    pub selected_range: Prop<Option<SelectedRange>>,
    /// Screen-reader name for the field.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Screen-reader hint read after the label.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Element describing this field (such as its [`crate::native::FieldDescription`] or [`crate::native::FieldError`]).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Root styled single-line text input built on `nsh_base::input()` with shared `field_frame` and
/// `field_text` recipes, `default` (`h-9`) / `sm` (`h-8`) heights, password masking, phone
/// keyboard/autofill options, IME composition events, and `accessibilityState` /
/// `accessibilityDescribedBy` wiring.
#[component]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let el = nsh_base::input()
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default()
        })
        .masked(move || props.input_type.get() == InputType::Password)
        .readonly(move || props.readonly.get() || props.disabled.get())
        .disabled(props.disabled)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .max_length(move || props.max_length.get().unwrap_or(NO_MAX_LENGTH))
        .keyboard_type(move || props.keyboard_type.get().unwrap_or_default())
        .return_key_type(move || props.return_key_type.get().unwrap_or_default())
        .auto_capitalize(move || props.auto_capitalize.get().unwrap_or_default())
        .auto_correct(move || props.auto_correct.get().unwrap_or(true))
        .auto_fill(move || parse_auto_fill(props.auto_complete.get()))
        .submit_behavior(move || {
            props
                .submit_behavior
                .get()
                .unwrap_or(SubmitBehavior::BlurAndSubmit)
        })
        .optional_label(props.accessibility_label)
        .optional_hint(props.accessibility_hint)
        .accessibility_described_by_target(props.accessibility_described_by)
        .accessibility_state(move || AccessibilityState {
            disabled: props.disabled.get(),
            invalid: props.invalid.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            Some(SharedString::from(cn(&[
                &input_box(props.size.get(), props.invalid.get()),
                &field_text(props.mono.get()),
            ])))
        });

    let el = bind_text(el, props.value, props.default_value);
    let el = bind_reactive_selected_range(el, props.selected_range);
    wire_input_events(el, cx)
}

/// Props of borderless [`InputGroupInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupInputProps {
    /// Switches to the monospace family (`font-mono`).
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Controlled text value. Omit (`None`) for an uncontrolled input.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value for an uncontrolled input.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Disables focus and editing (`disabled` and `readonly` are both enforced).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Prevents edits while still allowing focus, selection, and copy.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Requests keyboard focus when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the input takes focus.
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
    /// Return key behavior.
    pub submit_behavior: Prop<Option<SubmitBehavior>>,
    /// Controlled selection range in UTF-16 code units.
    pub selected_range: Prop<Option<SelectedRange>>,
    /// Screen-reader name for the field.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Screen-reader hint read after the label.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Element describing this field.
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Borderless single-line input designed to sit inside an [`crate::native::InputGroup`] beside
/// inline addons (such as a search icon or shortcut keycap).
#[component]
pub fn InputGroupInput(props: InputGroupInputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let el = nsh_base::input()
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default()
        })
        .readonly(move || props.readonly.get() || props.disabled.get())
        .disabled(props.disabled)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .max_length(move || props.max_length.get().unwrap_or(NO_MAX_LENGTH))
        .keyboard_type(move || props.keyboard_type.get().unwrap_or_default())
        .return_key_type(move || props.return_key_type.get().unwrap_or_default())
        .auto_capitalize(move || props.auto_capitalize.get().unwrap_or_default())
        .auto_correct(move || props.auto_correct.get().unwrap_or(true))
        .auto_fill(move || parse_auto_fill(props.auto_complete.get()))
        .submit_behavior(move || {
            props
                .submit_behavior
                .get()
                .unwrap_or(SubmitBehavior::BlurAndSubmit)
        })
        .optional_label(props.accessibility_label)
        .optional_hint(props.accessibility_hint)
        .accessibility_described_by_target(props.accessibility_described_by)
        .accessibility_state(move || AccessibilityState {
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            Some(SharedString::from(cn(&[
                INPUT_GROUP_INPUT_FRAME,
                &field_text(props.mono.get()),
            ])))
        });

    let el = bind_text(el, props.value, props.default_value);
    let el = bind_reactive_selected_range(el, props.selected_range);
    wire_input_events(el, cx)
}

/// Props of unstyled font-aware [`TypographyInput`] (`nsh-design/typography`'s `Input`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypographyInputProps {
    /// Selects the monospace font stack (`font-mono`) and omits prose body tracking / smoothing.
    #[prop(default)]
    pub mono: Prop<bool>,
    /// Caller inline input styles applied over the resolved font stack so explicit `fontFamily`,
    /// `letterSpacing`, `placeholderColor`, etc. always win.
    #[prop(default)]
    pub style: Prop<InputPartStyle>,
    /// Controlled text value. Omit (`None`) for an uncontrolled input.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value for an uncontrolled input.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Hides entered characters (password input).
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Enables multi-line text editing.
    #[prop(default)]
    pub multiline: Prop<bool>,
    /// Prevents edits while allowing focus and selection.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Disables the input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Requests focus when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the input takes focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Draws the caret (defaults to `true`).
    #[prop(default = true)]
    pub caret: Prop<bool>,
    /// Controls multiline scrollbar visibility or custom `ScrollbarTheme` (defaults to shown).
    #[prop(default)]
    pub scrollbar: Prop<ScrollbarProp>,
    /// Maximum Unicode scalar (`char`) length accepted by user edits.
    pub max_length: Prop<Option<u32>>,
    /// Software keyboard layout.
    pub keyboard_type: Prop<Option<KeyboardType>>,
    /// iOS software keyboard light/dark appearance.
    pub keyboard_appearance: Prop<Option<KeyboardAppearance>>,
    /// Software keyboard return key label.
    pub return_key_type: Prop<Option<ReturnKeyType>>,
    /// Automatic capitalization mode.
    pub auto_capitalize: Prop<Option<AutoCapitalize>>,
    /// System spelling/autocorrect toggle (defaults to `true`).
    pub auto_correct: Prop<Option<bool>>,
    /// Autofill hint (`autoComplete` / `textContentType`).
    pub auto_complete: Prop<Option<SharedString>>,
    /// Return key behavior.
    pub submit_behavior: Prop<Option<SubmitBehavior>>,
    /// Paste handling behavior (`"insert"` or `"report"`).
    pub paste_behavior: Prop<Option<PasteBehavior>>,
    /// Maximum pasted file size read in bytes.
    pub paste_max_size: Prop<Option<u64>>,
    /// Native ID of an iOS input accessory view shown over the keyboard.
    #[prop(rename = "inputAccessoryViewID")]
    pub input_accessory_view_id: Prop<Option<SharedString>>,
    /// Controlled selection range in UTF-16 code units.
    pub selected_range: Prop<Option<SelectedRange>>,
    /// Screen-reader name for the input.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Screen-reader hint read after the label.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Element describing this input for assistive technologies.
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Unstyled font-aware `Input` backing `nsh-design/typography` (kept strictly distinct from root
/// styled [`Input`]): applies only the active prose/mono CJK font stack, lazy per-runtime WOFF2
/// registration, `FontSmoothing::Antialiased`, and `tracking-body` letter spacing, with zero box
/// frame or padding classes so callers own all visual styling.
#[component]
pub fn TypographyInput(props: TypographyInputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let el = nsh_base::input()
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default()
        })
        .masked(props.masked)
        .multiline(props.multiline)
        .readonly(props.readonly)
        .disabled(props.disabled)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .caret(props.caret)
        .scrollbar(move || props.scrollbar.get().0)
        .max_length(move || props.max_length.get().unwrap_or(NO_MAX_LENGTH))
        .keyboard_type(move || props.keyboard_type.get().unwrap_or_default())
        .keyboard_appearance(move || props.keyboard_appearance.get().unwrap_or_default())
        .return_key_type(move || props.return_key_type.get().unwrap_or_default())
        .auto_capitalize(move || props.auto_capitalize.get().unwrap_or_default())
        .auto_correct(move || props.auto_correct.get().unwrap_or(true))
        .auto_fill(move || parse_auto_fill(props.auto_complete.get()))
        .submit_behavior(move || {
            props.submit_behavior.get().unwrap_or(if props.multiline.get() {
                SubmitBehavior::Newline
            } else {
                SubmitBehavior::BlurAndSubmit
            })
        })
        .paste_behavior(move || props.paste_behavior.get().unwrap_or_default())
        .paste_max_size(move || props.paste_max_size.get().unwrap_or(u64::MAX))
        .input_accessory(move || {
            props
                .input_accessory_view_id
                .get()
                .map(|s| s.as_str().to_owned())
                .unwrap_or_default()
        })
        .optional_label(props.accessibility_label)
        .optional_hint(props.accessibility_hint)
        .accessibility_described_by_target(props.accessibility_described_by)
        .state_inline_style(move || {
            merge_text_base_with_user(props.mono.get(), Style::from(props.style.get()))
        });

    let el = bind_text(el, props.value, props.default_value);
    let el = bind_reactive_selected_range(el, props.selected_range);
    wire_input_events(el, cx)
}

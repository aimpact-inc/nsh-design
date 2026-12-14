//! Native Rust `Toggle` and `ToggleGroup` components built on `nsh_base::{toggle, toggle_group}`.

use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::recipes::{
    ToggleGroupMode, ToggleSize, ToggleVariant, toggle_box_classes, toggle_foreground,
    toggle_group_classes, toggle_text_classes,
};

/// Controlled or uncontrolled pressed state for [`Toggle`].
///
/// Omitting `pressed` (`Uncontrolled` / JS `undefined`) lets the toggle (or its enclosing
/// [`ToggleGroup`]) own state; passing `Controlled(bool)` makes the caller own state without
/// mutating internal state on press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TogglePressed {
    /// Uncontrolled mode: owned internally (starting from `default_pressed`) or by an enclosing
    /// [`ToggleGroup`] when `value` is set.
    #[default]
    Uncontrolled,
    /// Controlled mode: caller owns the pressed boolean.
    Controlled(bool),
}

impl From<bool> for TogglePressed {
    fn from(pressed: bool) -> Self {
        Self::Controlled(pressed)
    }
}

impl From<Option<bool>> for TogglePressed {
    fn from(pressed: Option<bool>) -> Self {
        match pressed {
            Some(b) => Self::Controlled(b),
            None => Self::Uncontrolled,
        }
    }
}

impl JsValue for TogglePressed {
    fn ts_type(_types: &mut TsTypes) -> String {
        "boolean | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(false)),
            _ => value
                .as_bool()
                .map(Self::Controlled)
                .ok_or_else(|| value.expected("a boolean or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(b) => b.to_js(host),
        }
    }
}

/// Controlled or uncontrolled selection value for [`ToggleGroup`].
///
/// Accepts JS `undefined` (`Uncontrolled`), `null` / `""` / `[]` (`Controlled(vec![])`), a single
/// `string` (`Controlled(vec![s])`), or a `string[]` (`Controlled(items)`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ToggleGroupValue {
    /// Uncontrolled mode: the group owns selection internally starting from `default_value`.
    #[default]
    Uncontrolled,
    /// Controlled mode: the caller owns the active values (empty means nothing is pressed).
    Controlled(Vec<SharedString>),
}

impl ToggleGroupValue {
    /// Extracts the underlying list of values (`vec![]` when `Uncontrolled`).
    pub fn into_vec(self) -> Vec<SharedString> {
        match self {
            Self::Uncontrolled => Vec::new(),
            Self::Controlled(v) => v,
        }
    }
}

impl From<SharedString> for ToggleGroupValue {
    fn from(value: SharedString) -> Self {
        if value.is_empty() {
            Self::Controlled(Vec::new())
        } else {
            Self::Controlled(vec![value])
        }
    }
}

impl From<String> for ToggleGroupValue {
    fn from(value: String) -> Self {
        Self::from(SharedString::from(value))
    }
}

impl From<&'static str> for ToggleGroupValue {
    fn from(value: &'static str) -> Self {
        Self::from(SharedString::from(value))
    }
}

impl From<Option<SharedString>> for ToggleGroupValue {
    fn from(value: Option<SharedString>) -> Self {
        match value.filter(|s| !s.is_empty()) {
            Some(s) => Self::Controlled(vec![s]),
            None => Self::Controlled(Vec::new()),
        }
    }
}

impl From<Option<String>> for ToggleGroupValue {
    fn from(value: Option<String>) -> Self {
        Self::from(value.map(SharedString::from))
    }
}

impl From<Option<&'static str>> for ToggleGroupValue {
    fn from(value: Option<&'static str>) -> Self {
        Self::from(value.map(SharedString::from))
    }
}

impl From<Vec<SharedString>> for ToggleGroupValue {
    fn from(values: Vec<SharedString>) -> Self {
        Self::Controlled(values)
    }
}

impl From<Vec<String>> for ToggleGroupValue {
    fn from(values: Vec<String>) -> Self {
        Self::Controlled(values.into_iter().map(SharedString::from).collect())
    }
}

impl From<Vec<&'static str>> for ToggleGroupValue {
    fn from(values: Vec<&'static str>) -> Self {
        Self::Controlled(values.into_iter().map(SharedString::from).collect())
    }
}

impl From<&[&'static str]> for ToggleGroupValue {
    fn from(values: &[&'static str]) -> Self {
        Self::Controlled(values.iter().copied().map(SharedString::from).collect())
    }
}

impl JsValue for ToggleGroupValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | string[] | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(Vec::new())),
            JsKind::String => {
                let s = value
                    .as_string()
                    .ok_or_else(|| value.expected("a string"))?;
                if s.is_empty() {
                    Ok(Self::Controlled(Vec::new()))
                } else {
                    Ok(Self::Controlled(vec![SharedString::from(s)]))
                }
            }
            _ => Vec::<SharedString>::from_js(value)
                .map(Self::Controlled)
                .map_err(|_| value.expected("a string, string[], or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(values) => values.to_js(host),
        }
    }
}

fn normalize_group_values(mode: ToggleGroupMode, mut values: Vec<SharedString>) -> Vec<SharedString> {
    let mut deduped = Vec::with_capacity(values.len());
    for value in values.drain(..) {
        if !value.is_empty() && !deduped.iter().any(|existing| existing == &value) {
            deduped.push(value);
        }
    }
    if mode == ToggleGroupMode::Single && deduped.len() > 1 {
        deduped.truncate(1);
    }
    deduped
}

#[derive(Clone)]
struct ToggleGroupStateCtx {
    values: Memo<Vec<SharedString>>,
    disabled: Prop<bool>,
    variant: Prop<Option<ToggleVariant>>,
    size: Prop<Option<ToggleSize>>,
    toggle: Rc<dyn Fn(SharedString) -> bool>,
}

/// Props of [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleGroupProps {
    /// Selection cardinality (`"single"` by default, or `"multiple"`).
    #[prop(default, rename = "type")]
    pub mode: Prop<ToggleGroupMode>,
    /// Controlled selection (`Uncontrolled` / JS `undefined` for internal state; `""`, `null`,
    /// `string`, or `string[]` for controlled state).
    #[prop(default)]
    pub value: Prop<ToggleGroupValue>,
    /// Initial selection when operating in uncontrolled mode.
    #[prop(default)]
    pub default_value: Prop<ToggleGroupValue>,
    /// Layout and arrow-key navigation axis (`horizontal` or `vertical`). Read once at mount.
    pub axis: Prop<Option<Axis>>,
    /// Disables every [`Toggle`] inside the group.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional default [`ToggleVariant`] inherited by child [`Toggle`] items.
    pub variant: Prop<Option<ToggleVariant>>,
    /// Optional default [`ToggleSize`] inherited by child [`Toggle`] items.
    pub size: Prop<Option<ToggleSize>>,
    /// Optional screen-reader label for the toolbar/group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Child [`Toggle`] controls (and optional dividers).
    pub children: Prop<Children>,
}

/// Events emitted by [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleGroupEvent {
    /// Emitted once whenever a managed child [`Toggle`] is activated, carrying the next active
    /// values list (`[]` when deselected, `[value]` in single mode, or active list in multiple
    /// mode).
    #[args(value)]
    ValueChange(Vec<SharedString>),
}

/// Toolbar container around a set of [`Toggle`] controls built on `nsh_base::toggle_group()`,
/// supporting controlled and uncontrolled `single` / `multiple` selection, roving arrow-key focus,
/// group-wide `disabled`, and inherited `variant` / `size`.
#[component]
pub fn ToggleGroup(props: ToggleGroupProps, cx: Scope<ToggleGroupEvent>) -> impl IntoElement {
    let mode = props.mode;
    let value_prop = props.value;
    let disabled = props.disabled;

    let initial = normalize_group_values(
        mode.get_untracked(),
        props.default_value.get_untracked().into_vec(),
    );
    let internal = signal(initial);

    let active_values = computed(move || match value_prop.get() {
        ToggleGroupValue::Controlled(v) => normalize_group_values(mode.get(), v),
        ToggleGroupValue::Uncontrolled => normalize_group_values(mode.get(), internal.get()),
    });

    let toggle: Rc<dyn Fn(SharedString) -> bool> = Rc::new(move |item_value: SharedString| {
        if disabled.get_untracked() {
            return active_values
                .get_untracked()
                .iter()
                .any(|v| v == &item_value);
        }
        let current = active_values.get_untracked();
        let current_mode = mode.get_untracked();
        let was_pressed = current.iter().any(|v| v == &item_value);
        let (next_values, next_pressed) = match current_mode {
            ToggleGroupMode::Single => {
                if was_pressed {
                    (Vec::new(), false)
                } else {
                    (vec![item_value], true)
                }
            }
            ToggleGroupMode::Multiple => {
                if was_pressed {
                    let filtered = current
                        .into_iter()
                        .filter(|v| v != &item_value)
                        .collect();
                    (filtered, false)
                } else {
                    let mut next = current;
                    next.push(item_value);
                    (next, true)
                }
            }
        };
        if matches!(value_prop.get_untracked(), ToggleGroupValue::Uncontrolled) {
            internal.set(next_values.clone());
        }
        cx.emit(ToggleGroupEvent::ValueChange(next_values));
        next_pressed
    });

    provide_context(ToggleGroupStateCtx {
        values: active_values,
        disabled,
        variant: props.variant,
        size: props.size,
        toggle,
    });

    let has_label = props
        .accessibility_label
        .get_untracked()
        .is_some_and(|s| !s.is_empty());
    let a11y_label = props.accessibility_label;

    nsh_base::toggle_group()
        .axis(props.axis)
        .disabled(disabled)
        .when(has_label, |el| {
            el.accessibility_label(move || a11y_label.get().unwrap_or_default())
        })
        .app_class(move || Some(SharedString::from(toggle_group_classes(props.axis.get()))))
        .child(props.children)
}

/// Props of [`Toggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleProps {
    /// Controlled pressed state (`Uncontrolled` / JS `undefined` lets the toggle or its enclosing
    /// [`ToggleGroup`] own pressed state).
    #[prop(default)]
    pub pressed: Prop<TogglePressed>,
    /// Initial pressed state when operating standalone in uncontrolled mode.
    #[prop(default)]
    pub default_pressed: Prop<bool>,
    /// Optional item value used to bind this toggle to an enclosing [`ToggleGroup`]'s `single` or
    /// `multiple` selection state.
    pub value: Prop<Option<SharedString>>,
    /// Visual style (`default` or `outline`); inherits from enclosing [`ToggleGroup`] when `None`.
    pub variant: Prop<Option<ToggleVariant>>,
    /// Size scale (`default`, `sm`, or `lg`); inherits from enclosing [`ToggleGroup`] when `None`.
    pub size: Prop<Option<ToggleSize>>,
    /// Disables presses, keyboard activation, and applies `disabled:` styling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Screen-reader name (required when the toggle contains only an icon).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Toggle label text, an [`crate::native::Icon`], or both.
    pub children: Prop<Children>,
}

/// Events emitted by [`Toggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleEvent {
    /// Emitted once per activation with the requested next `pressed` state.
    #[args(pressed)]
    PressedChange(bool),
    /// A press went down on the toggle.
    PressDown,
    /// The press ended.
    PressUp,
}

/// Two-state toggle button built on `nsh_base::toggle()` with controlled and uncontrolled modes,
/// `ToggleGroup` single/multiple selection integration, `accent` pressed surface, reactive
/// `ForegroundCtx`, disabled suppression, and pointer + keyboard activation.
#[component]
pub fn Toggle(props: ToggleProps, cx: Scope<ToggleEvent>) -> impl IntoElement {
    let group = use_context::<ToggleGroupStateCtx>();
    let group_for_pressed = group.clone();
    let group_for_disabled = group.clone();
    let group_for_style = group.clone();
    let group_for_change = group;

    let pressed_prop = props.pressed;
    let value_prop = props.value;
    let internal = signal(props.default_pressed.get_untracked());

    let is_pressed = computed(move || match pressed_prop.get() {
        TogglePressed::Controlled(on) => on,
        TogglePressed::Uncontrolled => {
            if let (Some(g), Some(val)) = (
                group_for_pressed.as_ref(),
                value_prop.get().filter(|s| !s.is_empty()),
            ) {
                g.values.get().iter().any(|active| active == &val)
            } else {
                internal.get()
            }
        }
    });

    let is_disabled = computed(move || {
        props.disabled.get()
            || group_for_disabled
                .as_ref()
                .is_some_and(|g| g.disabled.get())
    });

    provide_foreground(move || SharedString::from(toggle_foreground(is_pressed.get())));

    nsh_base::toggle()
        .pressed(is_pressed)
        .disabled(is_disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(move || {
            let effective_variant = props
                .variant
                .get()
                .or_else(|| group_for_style.as_ref().and_then(|g| g.variant.get()))
                .unwrap_or_default();
            let effective_size = props
                .size
                .get()
                .or_else(|| group_for_style.as_ref().and_then(|g| g.size.get()))
                .unwrap_or_default();
            Some(SharedString::from(toggle_box_classes(
                effective_variant,
                effective_size,
                is_pressed.get(),
            )))
        })
        .on_change(move |&next: &bool| {
            if is_disabled.get_untracked() {
                return;
            }
            match pressed_prop.get_untracked() {
                TogglePressed::Controlled(_) => {
                    cx.emit(ToggleEvent::PressedChange(next));
                }
                TogglePressed::Uncontrolled => {
                    if let (Some(g), Some(val)) = (
                        group_for_change.as_ref(),
                        value_prop.get_untracked().filter(|s| !s.is_empty()),
                    ) {
                        let group_next = (g.toggle)(val);
                        cx.emit(ToggleEvent::PressedChange(group_next));
                    } else {
                        internal.set(next);
                        cx.emit(ToggleEvent::PressedChange(next));
                    }
                }
            }
        })
        .on_press_down(move |_: &()| cx.emit(ToggleEvent::PressDown))
        .on_press_up(move |_: &()| cx.emit(ToggleEvent::PressUp))
        .children_each(props.children, move |child, _| {
            if child.is_text() {
                text("")
                    .app_class(move || Some(SharedString::from(toggle_text_classes(is_pressed.get()))))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

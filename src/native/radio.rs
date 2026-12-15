//! Native Rust `RadioGroup` and `RadioGroupItem` components built on `nsh_base::{radio_group, radio}`.

use std::rc::Rc;

use nsh_core::element::{ElementTarget, JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::controls::RadioIndicator;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};
use crate::runtime::control_defaults;
use crate::touch::current_touch_row;

/// Controlled or uncontrolled selection value for [`RadioGroup`].
///
/// Mirrors `nsh_base::SelectValue`: omitting `value` (`Uncontrolled` / JS `undefined`) lets the
/// group own its selection from `default_value`; passing `Controlled(None)` (JS `null`) or
/// `Controlled(Some(v))` (JS `string`) makes the caller own selection.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RadioGroupValue {
    /// Uncontrolled mode: the group manages selection internally starting from `default_value`.
    #[default]
    Uncontrolled,
    /// Controlled mode: the caller owns the active value (`None` means no option is selected).
    Controlled(Option<SharedString>),
}

impl From<Option<SharedString>> for RadioGroupValue {
    fn from(value: Option<SharedString>) -> Self {
        Self::Controlled(value)
    }
}

impl From<Option<String>> for RadioGroupValue {
    fn from(value: Option<String>) -> Self {
        Self::Controlled(value.map(SharedString::from))
    }
}

impl From<Option<&'static str>> for RadioGroupValue {
    fn from(value: Option<&'static str>) -> Self {
        Self::Controlled(value.map(SharedString::from))
    }
}

impl From<SharedString> for RadioGroupValue {
    fn from(value: SharedString) -> Self {
        Self::Controlled(Some(value))
    }
}

impl From<String> for RadioGroupValue {
    fn from(value: String) -> Self {
        Self::Controlled(Some(value.into()))
    }
}

impl From<&'static str> for RadioGroupValue {
    fn from(value: &'static str) -> Self {
        Self::Controlled(Some(value.into()))
    }
}

impl JsValue for RadioGroupValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(None)),
            _ => value
                .as_string()
                .map(|s| Self::Controlled(Some(s.into())))
                .ok_or_else(|| value.expected("a string or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(value) => value.to_js(host),
        }
    }
}

/// Computes the container Tailwind classes for [`RadioGroup`].
pub fn radio_group_classes(axis: Option<Axis>) -> String {
    cn(&[
        "gap-1",
        if axis == Some(Axis::Horizontal) {
            "flex-row flex-wrap"
        } else {
            ""
        },
    ])
}

/// Computes the interactive row Tailwind classes for [`RadioGroupItem`].
pub fn radio_item_classes(touch_row: &str) -> String {
    cn(&[
        "flex-row items-center gap-3 rounded-md px-3 py-2 hover:bg-accent disabled:opacity-50",
        touch_row,
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Computes the 16 pt outer disc Tailwind classes for [`RadioGroupItem`].
pub fn radio_disc_classes(checked: bool, indicator: RadioIndicator) -> String {
    let state_cls = if checked {
        match indicator {
            RadioIndicator::Solid => "border-primary bg-primary dark:bg-primary",
            RadioIndicator::Ring => "border-primary dark:bg-input/30",
        }
    } else {
        "border-input dark:bg-input/30"
    };
    cn(&[
        "size-4 shrink-0 items-center justify-center rounded-full border shadow-xs",
        state_cls,
    ])
}

/// Computes the inner selection dot Tailwind classes for [`RadioGroupItem`].
pub const fn radio_dot_classes(indicator: RadioIndicator) -> &'static str {
    match indicator {
        RadioIndicator::Solid => "size-1.5 rounded-full bg-primary-foreground",
        RadioIndicator::Ring => "size-2 rounded-full bg-primary",
    }
}

/// Composable typed Rust radio-group recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RadioGroupStyle {
    /// Layout and roving arrow-navigation axis (`Some(Axis::Horizontal)` wraps items in a row).
    pub axis: Option<Axis>,
}

/// Starts a typed [`RadioGroupStyle`] recipe builder.
pub const fn radio_group_style() -> RadioGroupStyle {
    RadioGroupStyle { axis: None }
}

impl RadioGroupStyle {
    /// Sets the layout axis (`Some(Axis::Horizontal)`, `Some(Axis::Vertical)`, or `None`).
    pub const fn axis(mut self, axis: Option<Axis>) -> Self {
        self.axis = axis;
        self
    }

    /// Resolves the container classes (`radio_group_classes`).
    pub fn class(self) -> String {
        radio_group_classes(self.axis)
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element (such as
    /// `nsh_base::radio_group()`) with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.class())))
    }
}

/// Composable typed Rust radio-item recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RadioItemStyle {
    /// Whether the radio item is currently selected (selects active disc fill/border).
    pub checked: bool,
}

/// Starts a typed [`RadioItemStyle`] recipe builder.
pub const fn radio_item_style() -> RadioItemStyle {
    RadioItemStyle { checked: false }
}

impl RadioItemStyle {
    /// Sets whether this item is checked.
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Resolves the interactive row classes (`radio_item_classes`) for the active platform.
    pub fn box_class(self) -> String {
        radio_item_classes(current_touch_row())
    }

    /// Resolves the 16 pt outer disc classes (`radio_disc_classes`) using the active `radio_indicator` default.
    pub fn disc_class(self) -> String {
        let indicator = control_defaults().radio_indicator.unwrap_or_default();
        radio_disc_classes(self.checked, indicator)
    }

    /// Resolves the inner selection dot classes (`radio_dot_classes`) using the active `radio_indicator` default.
    pub fn dot_class(self) -> &'static str {
        let indicator = control_defaults().radio_indicator.unwrap_or_default();
        radio_dot_classes(indicator)
    }

    /// Applies reactive row `.app_class(...)` directly to any host-owned element (such as
    /// `nsh_base::radio()`) with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.box_class())))
    }
}

#[derive(Clone)]
struct RadioGroupStateCtx {
    value: Memo<Option<SharedString>>,
    select: Rc<dyn Fn(SharedString)>,
}

/// Props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Controlled active option value (`None` / `null` for nothing selected; omit for
    /// uncontrolled mode).
    #[prop(default)]
    pub value: Prop<RadioGroupValue>,
    /// Initial selected value when operating in uncontrolled mode.
    pub default_value: Prop<Option<SharedString>>,
    /// Screen-reader name for the radio group, announced on entry.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional element describing the group (propagated to each [`RadioGroupItem`]).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Optional layout and arrow-key axis (`horizontal` or `vertical`); read once at mount.
    pub axis: Prop<Option<Axis>>,
    /// [`RadioGroupItem`] options belonging to this group.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Emitted once whenever an unchecked option is pressed or arrow-focused, carrying its value.
    #[args(value)]
    ValueChange(SharedString),
}

/// Single-choice radio group built on `nsh_base::radio_group()` with roving keyboard focus,
/// controlled and uncontrolled selection, and `accessibility_described_by` propagation.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let internal = signal(props.default_value.get_untracked());
    let value_prop = props.value;
    let current = computed(move || match value_prop.get() {
        RadioGroupValue::Controlled(v) => v,
        RadioGroupValue::Uncontrolled => internal.get(),
    });
    let select: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        if matches!(value_prop.get_untracked(), RadioGroupValue::Uncontrolled) {
            internal.set(Some(next.clone()));
        }
        cx.emit(RadioGroupEvent::ValueChange(next));
    });

    provide_context(RadioGroupStateCtx {
        value: current,
        select,
    });

    nsh_base::radio_group()
        .axis(props.axis)
        .accessibility_label(props.accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .app_class(move || Some(SharedString::from(radio_group_classes(props.axis.get()))))
        .child(props.children)
}

/// Props of [`RadioGroupItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupItemProps {
    /// Option value matched against the enclosing [`RadioGroup`]'s active value.
    pub value: Prop<SharedString>,
    /// Primary visible option label (also the default screen-reader name).
    pub label: Prop<SharedString>,
    /// Optional secondary muted description rendered beneath `label`.
    pub description: Prop<Option<SharedString>>,
    /// Disables presses, skips the item in roving arrow navigation, and applies `disabled:` styles.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional screen-reader name override; defaults to `label` when omitted.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Test ID applied to the radio row, with `<id>-disc` and `<id>-dot` on the hidden indicator.
    pub item_test_id: Prop<Option<SharedString>>,
    /// Optional visual slot placed between the radio ring and the label (e.g. a service icon).
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing content read alongside the item (e.g. a status badge).
    pub children: Prop<Children>,
}

/// One pressable option inside a [`RadioGroup`]: a 16 pt ring (`solid` or `ring` per
/// `control_defaults().radio_indicator`), optional `leading` slot, `label`, optional
/// `description`, trailing `children`, and phone `touch_row` height (`>= 44 pt` iOS / `>= 48 dp`
/// Android / compact desktop).
#[component]
pub fn RadioGroupItem(props: RadioGroupItemProps) -> impl IntoElement {
    let group = use_context::<RadioGroupStateCtx>();
    let group_for_checked = group.clone();
    let group_for_change = group;
    let item_value = props.value;

    let checked = computed(move || {
        group_for_checked
            .as_ref()
            .and_then(|g| g.value.get())
            .is_some_and(|active| active == item_value.get())
    });

    let tid = props
        .item_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());
    let disc_tid = tid.as_ref().map(|id| format!("{id}-disc"));
    let dot_tid_prop = props.item_test_id;

    nsh_base::radio()
        .when_some(tid, |el, id| el.test_id(&id))
        .checked(checked)
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| Some(props.label.get()))
        })
        .app_class(move || Some(SharedString::from(radio_item_classes(current_touch_row()))))
        .on_change(move |&on: &bool| {
            if on && let Some(ref g) = group_for_change {
                (g.select)(item_value.get_untracked());
            }
        })
        .child(
            view()
                .when_some(disc_tid, |v, id| v.test_id(&id))
                .accessibility_elements_hidden(true)
                .app_class(move || {
                    Some(SharedString::from(radio_disc_classes(
                        checked.get(),
                        control_defaults().effective_radio_indicator(),
                    )))
                })
                .child(when(checked, move || {
                    let dot_tid = dot_tid_prop
                        .get_untracked()
                        .filter(|id| !id.is_empty())
                        .map(|id| format!("{id}-dot"));
                    view()
                        .when_some(dot_tid, |v, id| v.test_id(&id))
                        .accessibility_elements_hidden(true)
                        .app_class(move || {
                            Some(SharedString::from(radio_dot_classes(
                                control_defaults().effective_radio_indicator(),
                            )))
                        })
                })),
        )
        // Wrap the slot in a view so `nsh_base::radio()` never sees a `componentSlot` node
        // directly (which would warn `the component has no slot 'leading'` and detach it).
        .child(when(
            move || props.leading.get().is_some(),
            move || view().app_class("shrink-0").child(props.leading.place(|slot| slot)),
        ))
        .child(
            view()
                .app_class("min-w-0 flex-1 gap-1")
                .child(
                    text(props.label)
                        .app_class("text-sm font-medium leading-snug text-foreground"),
                )
                .child(when(
                    move || props.description.get().is_some_and(|d| !d.is_empty()),
                    move || {
                        text(move || props.description.get().unwrap_or_default())
                            .app_class("text-sm text-muted-foreground")
                    },
                )),
        )
        .child(props.children)
}

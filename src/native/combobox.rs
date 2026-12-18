//! Native Rust `Combobox` built on `nsh_base::combobox()`: a searchable select, after gpui-kit's
//! look. The input sits in `Input`'s frame with a chevron (and a clear button), and the filtered
//! items show in a popup styled as `Select`'s list, with an empty state.

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

pub use nsh_base::{SelectEntry, SelectGroup, SelectItem};

use crate::native::icon::icon;
use crate::native::overlay::track_overlay;
use crate::native::popup::popup_surface;
use crate::native::select::{SELECT_GROUP_CLASS, select_item_classes};
use crate::recipes::{
    InputSize, MOTION_COLOR, MOTION_POPUP_HIDDEN, cn, field_text, input_group_box,
};
use crate::touch::current_touch_row;

/// Classes of the whole field: `Input`'s frame around the input, the clear button and the chevron.
pub fn combobox_box(size: InputSize, invalid: bool, disabled: bool) -> String {
    let height = match size {
        InputSize::Default => "h-9",
        InputSize::Sm => "h-8",
    };
    cn(&[
        height,
        "flex-row items-center pr-2",
        &input_group_box(invalid, disabled),
    ])
}

/// Classes of the text input that filters the items.
pub fn combobox_input_classes() -> String {
    cn(&[
        "min-w-0 flex-1 self-stretch bg-transparent px-3",
        &field_text(false),
    ])
}

/// Classes of the clear button and the chevron after the input.
pub fn combobox_button_classes() -> String {
    cn(&[
        "size-5 items-center justify-center rounded-sm text-muted-foreground",
        "hover:bg-accent hover:text-foreground active:bg-accent disabled:opacity-50",
        MOTION_COLOR,
    ])
}

/// Classes of the popup: `Select`'s surface around the list.
pub fn combobox_popup_classes() -> String {
    cn(&[&popup_surface(), "p-1"])
}

/// Classes of the list: at most 288 pt tall before it scrolls.
pub const COMBOBOX_LIST_CLASS: &str = "max-h-72 gap-0.5";

/// Classes of the empty state.
pub const COMBOBOX_EMPTY_CLASS: &str = "py-6 text-center text-sm text-muted-foreground";

/// Props of [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// The items in order; adjacent items with the same `group` show under one header.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen values (controlled; one at most without `multiple`). Omit it to let the combobox
    /// keep its own from `default_value`.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// The values at first while `value` is omitted.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Several values: a choice toggles its item and the list stays open.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Shown in the input while it is empty (default "Search…").
    pub placeholder: Prop<Option<SharedString>>,
    /// What the list shows when nothing matches (default "No results.").
    pub empty_text: Prop<Option<SharedString>>,
    /// A clear button while a value is chosen.
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Field height: `default` (36 pt) or `sm` (32 pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// Destructive border and ring.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// It does not open; dims the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it: what the choice is about.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the field (its help or error line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Test ID of the input, with `<id>-clear` on the clear icon and `<id>-chevron` on the chevron
    /// button.
    pub input_test_id: Prop<Option<SharedString>>,
}

/// Events emitted by [`Combobox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// The chosen values changed (a choice, a toggle, the clear button).
    #[args(value)]
    Change(Vec<SharedString>),
    /// The user typed in the input.
    #[args(query)]
    QueryChange(SharedString),
    /// The list opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A searchable select, after gpui-kit's look: an input in `Input`'s frame with a chevron (and a
/// clear button with `clearable`); typing opens the list and filters it by title, Up / Down move
/// the highlight, Return chooses, Escape closes. One value, or several with `multiple`.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let shown = signal(false);
    track_overlay(move || shown.get());
    let (size, invalid, disabled) = (props.size, props.invalid, props.disabled);
    let placeholder = props.placeholder;
    let empty_text = props.empty_text;
    let tid = props
        .input_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());
    let clear_tid = tid.as_ref().map(|id| format!("{id}-clear"));
    let chevron_tid = tid.as_ref().map(|id| format!("{id}-chevron"));
    let glyph = |name: &'static str, tid: Option<String>| {
        icon()
            .when_some(tid, |el, id| el.test_id(&id))
            .name(name)
            .size(14.0)
            .icon_class(Some(SharedString::from("text-current")))
    };

    nsh_base::combobox()
        .items(props.items)
        .value(props.value)
        .default_value(props.default_value)
        .multiple(props.multiple)
        .placeholder(move || Some(placeholder.get().unwrap_or_else(|| "Search…".into())))
        .cleanable(props.clearable)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .input_test_id(tid)
        .offset(px(4.0))
        .app_class(move || {
            SharedString::from(combobox_box(size.get(), invalid.get(), disabled.get()))
        })
        .input_class(Some(SharedString::from(combobox_input_classes())))
        .clear_button(glyph("x", clear_tid))
        .clear_button_class(Some(SharedString::from(combobox_button_classes())))
        .clear_button_accessibility_label(Some(SharedString::from("Clear")))
        .trigger_button(
            view()
                .when_some(chevron_tid, |el, id| el.test_id(&id))
                .app_class(combobox_button_classes())
                .child(glyph("chevrons-up-down", None)),
        )
        .popup_class(Some(SharedString::from(combobox_popup_classes())))
        .popup_starting_class(Some(SharedString::from(MOTION_POPUP_HIDDEN)))
        .popup_ending_class(Some(SharedString::from(MOTION_POPUP_HIDDEN)))
        .list_class(Some(SharedString::from(COMBOBOX_LIST_CLASS)))
        .group_class(Some(SharedString::from(SELECT_GROUP_CLASS)))
        .item_class(move || Some(SharedString::from(select_item_classes(current_touch_row()))))
        .empty(
            text(move || empty_text.get().unwrap_or_else(|| "No results.".into()))
                .app_class(COMBOBOX_EMPTY_CLASS),
        )
        .on_change(move |value: &Vec<SharedString>| cx.emit(ComboboxEvent::Change(value.clone())))
        .on_query_change(move |query: &SharedString| {
            cx.emit(ComboboxEvent::QueryChange(query.clone()))
        })
        .on_open_change(move |event: &nsh_base::ComboboxEvent| {
            if let nsh_base::ComboboxEvent::OpenChange(open, _) = event {
                shown.set(*open);
                cx.emit(ComboboxEvent::OpenChange(*open));
            }
        })
}

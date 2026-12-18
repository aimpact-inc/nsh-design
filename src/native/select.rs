//! Native Rust `Select` component built on `nsh_base::select()`, sharing single-owner overlay
//! tracking (`track_overlay`), popup recipes (`popup_surface`, `popup_item`), and `field_frame`.

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

pub use nsh_base::{OpenChangeReason, SelectEntry, SelectGroup, SelectItem, SelectValue};

use crate::native::icon::icon;
use crate::native::overlay::track_overlay;
use crate::native::popup::{popup_item_with_touch_row, popup_surface};
use crate::recipes::{MOTION_POPUP_HIDDEN, cn, field_frame};
use crate::runtime::ui_strings;
use crate::touch::current_touch_row;

/// Alias for [`SelectItem`] matching `export type SelectOption = SelectItem` in `src/select.tsx`.
pub type SelectOption = SelectItem;

/// List container classes inside the [`Select`] popup (`gap-0.5`).
pub const SELECT_LIST_CLASS: &str = "gap-0.5";

/// Group section header classes inside the [`Select`] popup.
pub const SELECT_GROUP_CLASS: &str = "px-2 py-1.5 text-xs text-muted-foreground";

/// Height scale of a [`Select`] trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SelectSize {
    /// Standard 36 pt trigger height (`h-9`).
    #[default]
    Default,
    /// Dense 32 pt trigger height (`h-8`, shadcn/ui's `SelectTrigger size="sm"`).
    Sm,
}

impl SelectSize {
    /// Returns the canonical size string (`"default"` or `"sm"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Formats an option's trigger label: `"{group} › {title}"` when `item.group` is a non-empty group
/// name so duplicate display titles across groups remain unambiguous, otherwise `item.title`.
pub fn format_select_title(item: &SelectItem) -> SharedString {
    match item.group.as_deref().filter(|g| !g.is_empty()) {
        Some(group) => SharedString::from(format!("{group} › {}", item.title)),
        None => item.title.clone(),
    }
}

/// Resolves the trigger display label for the currently selected `value` in `items` (`"Group ›
/// Title"` when grouped, `"Title"` when ungrouped), or `None` when cleared or unmatched.
pub fn select_trigger_title(items: &[SelectItem], value: Option<&str>) -> Option<SharedString> {
    let current = value?;
    items
        .iter()
        .find(|entry| entry.value.as_ref() == current)
        .map(format_select_title)
}

/// Computes the trigger box Tailwind classes for [`Select`] (`h-9` or `h-8`, layout, dark hover
/// wash, and [`field_frame`]).
pub fn select_trigger_classes(size: SelectSize, invalid: bool) -> String {
    let height = match size {
        SelectSize::Default => "h-9",
        SelectSize::Sm => "h-8",
    };
    cn(&[
        height,
        "flex-row items-center justify-between gap-2 px-3 dark:hover:bg-input/50",
        &field_frame(invalid),
    ])
}

/// Returns the trigger label text Tailwind classes (`text-foreground` when a value is chosen,
/// `text-muted-foreground` while showing the placeholder).
pub const fn select_trigger_text_classes(has_value: bool) -> &'static str {
    if has_value {
        "min-w-0 flex-1 line-clamp-1 text-sm text-foreground"
    } else {
        "min-w-0 flex-1 line-clamp-1 text-sm text-muted-foreground"
    }
}

/// Popup minimum width for [`Select`] (`min-w-36`, 144 pt). `nsh/base` sizes the popup to its
/// trigger, so a short trigger such as "Allow" would otherwise clip longer options; the popup
/// stays at least as wide as the trigger.
pub const SELECT_POPUP_MIN_WIDTH: &str = "min-w-36";

/// Computes the popup container classes for [`Select`] (`popup_surface()` +
/// [`SELECT_POPUP_MIN_WIDTH`] + `"p-1"`).
pub fn select_popup_classes() -> String {
    cn(&[&popup_surface(), SELECT_POPUP_MIN_WIDTH, "p-1"])
}

/// Computes the option row classes for [`Select`] given an explicit `touch_row` (`"min-h-11"` on
/// iOS phones ≥44 pt, `"min-h-12"` on Android phones ≥48 dp, `""` → `"min-h-8"` on desktop).
pub fn select_item_classes(touch_row: &str) -> String {
    cn(&[
        &popup_item_with_touch_row(touch_row),
        "text-sm text-popover-foreground",
    ])
}

/// Composable typed Rust select recipe for pure-Rust consumers (e.g. `gen-ui#64`) that want
/// `nsh-design` trigger and popup styling directly on a host-owned `nsh_base::select()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectStyle {
    /// Trigger height scale (`Default` 36 pt `h-9` or `Sm` 32 pt `h-8`).
    pub size: SelectSize,
    /// Invalid border and destructive ring styling on the trigger.
    pub invalid: bool,
}

/// Starts a typed [`SelectStyle`] recipe builder.
pub const fn select_style() -> SelectStyle {
    SelectStyle {
        size: SelectSize::Default,
        invalid: false,
    }
}

impl SelectStyle {
    /// Sets the trigger height scale (`SelectSize::Default` or `SelectSize::Sm`).
    pub const fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the trigger invalid (destructive border and ring).
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Resolves the trigger box classes (`select_trigger_classes`).
    pub fn trigger_class(self) -> String {
        select_trigger_classes(self.size, self.invalid)
    }

    /// Resolves the popup surface classes (`select_popup_classes`).
    pub fn popup_class(self) -> String {
        select_popup_classes()
    }

    /// Returns the popup list classes (`SELECT_LIST_CLASS`).
    pub const fn list_class(self) -> &'static str {
        SELECT_LIST_CLASS
    }

    /// Returns the popup group header classes (`SELECT_GROUP_CLASS`).
    pub const fn group_class(self) -> &'static str {
        SELECT_GROUP_CLASS
    }

    /// Resolves the option row classes for the active runtime (`>= 44 pt` iOS / `>= 48 dp` Android
    /// / `32 pt` desktop).
    pub fn item_class(self) -> String {
        select_item_classes(current_touch_row())
    }

    /// Applies popup surface, motion, list, group, offset, and reactive touch-row item classes
    /// directly to a host-owned `nsh_base::select()` element with zero wrapper.
    pub fn apply(self, element: nsh_base::SelectElement) -> nsh_base::SelectElement {
        element
            .offset(px(4.0))
            .popup_class(self.popup_class())
            .popup_starting_class(MOTION_POPUP_HIDDEN)
            .popup_ending_class(MOTION_POPUP_HIDDEN)
            .list_class(self.list_class())
            .group_class(self.group_class())
            .item_class(move || Some(SharedString::from(self.item_class())))
    }

    /// Applies reactive trigger frame `.app_class(...)` directly to a host-owned trigger element.
    pub fn apply_trigger<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.trigger_class())))
    }
}

/// Props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Available options in order; adjacent items with the same `group` show under one header.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Controlled selected value (`Controlled(None)` / JS `null` for cleared; omit /
    /// `Uncontrolled` to let the select keep its own choice from `default_value`).
    #[prop(default)]
    pub value: Prop<SelectValue>,
    /// Initial selected value when operating in uncontrolled mode.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder shown when no option is selected (defaults to `ui_strings().select`).
    pub placeholder: Prop<Option<SharedString>>,
    /// Trigger height scale (`"default"` = 36 pt `h-9`, `"sm"` = 32 pt `h-8`).
    #[prop(default)]
    pub size: Prop<SelectSize>,
    /// Disables presses, keyboard focus, typeahead, and applies `disabled:` styles to the trigger.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks the combobox invalid for screen readers and outlines the trigger in destructive ring.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Screen-reader name describing what the choice is about.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional element describing the select (e.g. a field error or help line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Test ID placed directly on the combobox trigger element (its UI Automation AutomationId),
    /// with `<id>-chevron` placed on the trailing chevron icon.
    pub trigger_test_id: Prop<Option<SharedString>>,
    /// Layout/sizing classes merged onto the trigger combobox element (e.g. `"w-28"`).
    pub trigger_class: Prop<Option<SharedString>>,
}

/// Events emitted by [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// Emitted once whenever the chosen option changes (`None` / JS `null` when cleared).
    #[args(value)]
    ValueChange(Option<SharedString>),
    /// Emitted whenever the popup opens or closes, carrying the triggering [`OpenChangeReason`].
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// Selection combobox built on `nsh_base::select()` with single-owner overlay tracking
/// (`track_overlay`), grouped options and duplicate-title disambiguation (`"Group › Title"`),
/// controlled and uncontrolled selection, disabled options, typeahead, Escape dismissal, combobox
/// `trigger_test_id` placement, and phone `44 pt` iOS / `48 dp` Android option rows.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let shown = signal(false);
    track_overlay(move || shown.get());

    // Uncontrolled Select keeps its own picked value so the trigger reflects the last choice.
    let picked = signal(props.default_value.get_untracked());
    let value_prop = props.value;
    let items_prop = props.items;
    let placeholder_prop = props.placeholder;

    let current_value = computed(move || match value_prop.get() {
        SelectValue::Controlled(v) => v,
        SelectValue::Uncontrolled => picked.get(),
    });

    let title = computed(move || {
        let current = current_value.get();
        items_prop.with(|items| select_trigger_title(items, current.as_deref()))
    });

    let effective_placeholder =
        computed(move || placeholder_prop.get().unwrap_or_else(|| ui_strings().select));

    let tid = props
        .trigger_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());
    let chevron_tid = tid.as_ref().map(|id| format!("{id}-chevron"));

    let trigger = view()
        .when_some(tid, |v, id| v.test_id(&id))
        .accessibility_state(move || AccessibilityState {
            invalid: props.invalid.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            let base = select_trigger_classes(props.size.get(), props.invalid.get());
            let extra = props.trigger_class.get();
            Some(SharedString::from(cn(&[
                &base,
                extra.as_deref().unwrap_or(""),
            ])))
        })
        .child(
            text(move || title.get().unwrap_or_else(|| effective_placeholder.get())).app_class(
                move || {
                    Some(SharedString::from(select_trigger_text_classes(
                        title.with(Option::is_some),
                    )))
                },
            ),
        )
        .child(
            icon()
                .when_some(chevron_tid, |el, id| el.test_id(&id))
                .name("chevron-down")
                .icon_class("size-4 shrink-0 text-muted-foreground"),
        );

    nsh_base::select()
        .items(items_prop)
        .value(value_prop)
        .default_value(props.default_value)
        .placeholder(move || Some(effective_placeholder.get()))
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .accessibility_described_by(props.accessibility_described_by)
        .offset(px(4.0))
        .trigger(trigger)
        .popup_class(select_popup_classes())
        .popup_starting_class(MOTION_POPUP_HIDDEN)
        .popup_ending_class(MOTION_POPUP_HIDDEN)
        .list_class(SELECT_LIST_CLASS)
        .group_class(SELECT_GROUP_CLASS)
        .item_class(move || Some(SharedString::from(select_item_classes(current_touch_row()))))
        .on_change(move |next: &Option<SharedString>| {
            if matches!(value_prop.get_untracked(), SelectValue::Uncontrolled) {
                picked.set(next.clone());
            }
            cx.emit(SelectEvent::ValueChange(next.clone()));
        })
        .on_open_change(move |event: &nsh_base::SelectEvent| {
            if let nsh_base::SelectEvent::OpenChange(open, reason) = event {
                shown.set(*open);
                cx.emit(SelectEvent::OpenChange(*open, *reason));
            }
        })
}

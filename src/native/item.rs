//! Native Rust `Item` family: a row of media, content and actions (shadcn/ui's Item), with the same
//! recipes as the TSX parts.

use nsh_core::prelude::*;

use crate::native::separator::separator;
use crate::native::wrap_string_child;
use crate::recipes::{ItemSize, ItemVariant, cn, item_box, item_media_box};

/// Props of [`Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// Surface: `"default"`, `"outline"`, `"muted"`, or `"warning"` (a row that waits on the user).
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// Padding density: `"default"` or `"sm"`.
    #[prop(default)]
    pub size: Prop<ItemSize>,
    /// Makes the whole row one button (`role="button"`, hover, focus and keyboard activation).
    /// Read once, as the row mounts.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// The current one of a list (a sidebar's open conversation).
    #[prop(default)]
    pub selected: Prop<bool>,
    /// For a pressable row that shows and hides something: whether it is shown now.
    pub expanded: Prop<Option<bool>>,
    /// Dims the row and ignores presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Screen-reader name of the row.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// `ItemMedia`, `ItemContent` and `ItemActions`.
    pub children: Prop<Children>,
}

/// Events emitted by [`Item`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemEvent {
    /// A `pressable` row was pressed, by pointer or keyboard.
    Press,
}

/// A row of media, content and actions (a list row, a settings row, a resource).
#[component]
pub fn Item(props: ItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let pressable = props.pressable.get_untracked();
    let class = move || {
        Some(SharedString::from(item_box(
            props.variant.get(),
            props.size.get(),
            pressable,
            props.selected.get(),
            props.disabled.get(),
        )))
    };
    if pressable {
        return nsh_base::button()
            .disabled(props.disabled)
            .selected(props.selected)
            .expanded(props.expanded)
            .accessibility_label(props.accessibility_label)
            .app_class(class)
            .on_press(move |_: &()| cx.emit(ItemEvent::Press))
            .child(props.children)
            .into_element();
    }
    view()
        .accessible(move || props.accessibility_label.get().is_some())
        .optional_label(props.accessibility_label)
        .app_class(class)
        .child(props.children)
        .into_element()
}

/// Props of [`ItemMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemMediaProps {
    /// Puts an icon in a muted 32 pt tile; otherwise the children stand as given.
    #[prop(default)]
    pub icon: Prop<bool>,
    /// The icon, avatar or picture.
    pub children: Prop<Children>,
}

/// The row's leading media.
#[component]
pub fn ItemMedia(props: ItemMediaProps) -> impl IntoElement {
    view()
        .app_class(move || Some(SharedString::from(item_media_box(props.icon.get()))))
        .child(props.children)
}

/// Props of [`ItemContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemContentProps {
    /// `ItemTitle` and `ItemDescription`.
    pub children: Prop<Children>,
}

/// The row's words, taking the space media and actions leave.
#[component]
pub fn ItemContent(props: ItemContentProps) -> impl IntoElement {
    view()
        .app_class("min-w-0 flex-1 gap-1")
        .child(props.children)
}

/// Props of [`ItemTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemTitleProps {
    /// The title.
    pub text: Prop<Option<SharedString>>,
    /// Shows all of it on as many lines as it needs instead of one line with an ellipsis.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// What follows the title (a `Badge`).
    pub children: Prop<Children>,
}

/// The row's title.
#[component]
pub fn ItemTitle(props: ItemTitleProps) -> impl IntoElement {
    view()
        .app_class("min-w-0 flex-row items-center gap-2")
        .child(
            text(move || props.text.get().unwrap_or_default()).app_class(move || {
                Some(SharedString::from(cn(&[
                    "min-w-0 shrink text-sm font-medium leading-snug text-foreground",
                    if props.wrap.get() { "" } else { "line-clamp-1" },
                ])))
            }),
        )
        .children_each(props.children, wrap_string_child)
}

/// Props of [`ItemDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemDescriptionProps {
    /// The description.
    pub text: Prop<Option<SharedString>>,
    /// The most lines it takes before an ellipsis (`0`: as many as it needs).
    #[prop(default = 2)]
    pub lines: Prop<u32>,
    /// What stands before it (a `StatusIcon`).
    pub children: Prop<Children>,
}

/// The row's description, muted under its title.
#[component]
pub fn ItemDescription(props: ItemDescriptionProps) -> impl IntoElement {
    view()
        .app_class("min-w-0 flex-row items-start gap-1")
        .children_each(props.children, wrap_string_child)
        .child(
            text(move || props.text.get().unwrap_or_default()).app_class(move || {
                let clamp = match props.lines.get() {
                    0 => String::new(),
                    lines => format!("line-clamp-{lines}"),
                };
                Some(SharedString::from(cn(&[
                    "min-w-0 flex-1 text-sm text-muted-foreground",
                    &clamp,
                ])))
            }),
        )
}

/// Props of [`ItemActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemActionsProps {
    /// Buttons, a `Switch`, a menu.
    pub children: Prop<Children>,
}

/// The controls at the row's end.
#[component]
pub fn ItemActions(props: ItemActionsProps) -> impl IntoElement {
    view()
        .app_class("shrink-0 flex-row items-center gap-2")
        .child(props.children)
}

/// Props of [`ItemGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemGroupProps {
    /// `Item`s with `ItemSeparator`s between them.
    pub children: Prop<Children>,
}

/// Rows in one list.
#[component]
pub fn ItemGroup(props: ItemGroupProps) -> impl IntoElement {
    view().app_class("gap-0").child(props.children)
}

/// Props of [`ItemSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemSeparatorProps {}

/// The hairline between two rows.
#[component]
pub fn ItemSeparator(_props: ItemSeparatorProps) -> impl IntoElement {
    separator()
}

/// Props of [`ItemHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemHeaderProps {
    /// The heading.
    pub text: Prop<Option<SharedString>>,
}

/// A section's heading over a list of rows.
#[component]
pub fn ItemHeader(props: ItemHeaderProps) -> impl IntoElement {
    text(move || props.text.get().unwrap_or_default())
        .role(AccessibilityRole::Header)
        .accessibility_level(2)
        .app_class("text-sm font-medium text-foreground")
}

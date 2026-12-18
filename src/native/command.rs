//! Native Rust `Command` palette built on `nsh_base::command()`, and `CommandDialog` presenting it
//! in `Dialog`, after gpui-kit's and shadcn/ui's look: a search bar with a search icon over grouped
//! rows, each its label and an optional shortcut in a `Kbd`, an empty state, and the keys of
//! `nsh-base` (Up / Down, Page Up / Down, Return, Escape).

use nsh_core::prelude::*;

pub use nsh_base::{CommandEntry, CommandGroup, CommandItem};

use crate::native::dialog::dialog;
use crate::native::icon::icon;
use crate::native::kbd::kbd;
use crate::recipes::{MOTION_COLOR, cn, field_text};

/// Classes of the palette: the popover color, clipped to its corners.
pub const COMMAND_CLASS: &str = "w-full overflow-hidden rounded-md bg-popover";

/// Classes of the search bar: the search icon and the field over a rule.
pub const COMMAND_SEARCH_BAR_CLASS: &str =
    "h-10 flex-row items-center gap-2 border-b border-border px-3";

/// Classes of the search field.
pub fn command_search_classes() -> String {
    cn(&[
        "min-w-0 flex-1 self-stretch bg-transparent",
        &field_text(false),
    ])
}

/// Classes of the rows' scroll view (at most 300 pt tall).
pub const COMMAND_LIST_CLASS: &str = "max-h-[300px] p-1";

/// Classes of a section's heading.
pub const COMMAND_GROUP_CLASS: &str = "px-2 pb-1 pt-2 text-xs font-medium text-muted-foreground";

/// Classes of the rule between two sections.
pub const COMMAND_SEPARATOR_CLASS: &str = "-mx-1 my-1 h-px bg-border";

/// Classes of the empty state.
pub const COMMAND_EMPTY_CLASS: &str = "py-6 text-center text-sm text-muted-foreground";

/// Classes of a row: highlighted (`focus:`) with the keys or the pointer on it.
pub fn command_item_classes() -> String {
    cn(&[
        "group min-h-8 flex-row items-center gap-2 rounded-sm px-2 py-1.5",
        "text-sm text-popover-foreground",
        "focus:bg-accent focus:text-accent-foreground disabled:opacity-50",
        MOTION_COLOR,
    ])
}

/// Draws a row: its label, a check while `checked`, and its shortcut's keys in a `Kbd`.
pub fn command_item_content(entry: &CommandEntry) -> AnyElement {
    let shortcut = entry.shortcut_label.clone();
    view()
        .app_class("flex-1 flex-row items-center gap-2")
        .child(text(entry.label.clone()).app_class("min-w-0 flex-1 line-clamp-1"))
        .child(entry.checked.then(|| {
            icon()
                .name("check")
                .size(16.0)
                .icon_class(Some(SharedString::from("text-current")))
        }))
        .child(shortcut.map(|keys| kbd().child(text(keys))))
        .into_element()
}

/// Props of [`Command`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandProps {
    /// The commands in order; adjacent items with the same `group` show under one heading.
    #[prop(default)]
    pub items: Prop<Vec<CommandItem>>,
    /// Controlled query. Omit it to let the search field keep its own.
    pub query: Prop<Option<SharedString>>,
    /// The query at first while `query` is omitted.
    pub default_query: Prop<Option<SharedString>>,
    /// The search field's placeholder (default "Type a command or search…").
    pub placeholder: Prop<Option<SharedString>>,
    /// What shows when nothing matches (default "No results found.").
    pub empty_text: Prop<Option<SharedString>>,
    /// The search field takes the keyboard focus once shown.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// A search is under way: the empty state waits.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// What screen readers call the list and the search field (default "Commands").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Command`] and [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandEvent {
    /// The user chose an item (Return, a press): its id.
    #[args(id)]
    Select(SharedString),
    /// The user typed in the search field, or Escape cleared it.
    #[args(query)]
    QueryChange(SharedString),
    /// Escape with an empty query: close what holds the palette.
    Cancel,
}

fn styled_command(props: &CommandProps) -> nsh_base::CommandElement {
    let placeholder = props.placeholder;
    let empty_text = props.empty_text;
    let label = props.accessibility_label;
    nsh_base::command()
        .items(props.items)
        .query(props.query)
        .default_query(props.default_query)
        .auto_focus(props.auto_focus)
        .loading(props.loading)
        .placeholder(move || {
            Some(
                placeholder
                    .get()
                    .unwrap_or_else(|| "Type a command or search…".into()),
            )
        })
        .accessibility_label(move || Some(label.get().unwrap_or_else(|| "Commands".into())))
        .app_class(COMMAND_CLASS)
        .search_bar_class(Some(SharedString::from(COMMAND_SEARCH_BAR_CLASS)))
        .search_class(Some(SharedString::from(command_search_classes())))
        .search_prefix(
            icon()
                .name("search")
                .size(16.0)
                .icon_class(Some(SharedString::from("text-muted-foreground"))),
        )
        .list_class(Some(SharedString::from(COMMAND_LIST_CLASS)))
        .group_class(Some(SharedString::from(COMMAND_GROUP_CLASS)))
        .separator_class(Some(SharedString::from(COMMAND_SEPARATOR_CLASS)))
        .item_class(Some(SharedString::from(command_item_classes())))
        .render_item(|entry: &CommandEntry| command_item_content(entry))
        .empty(
            text(move || {
                empty_text
                    .get()
                    .unwrap_or_else(|| "No results found.".into())
            })
            .app_class(COMMAND_EMPTY_CLASS),
        )
}

/// A command palette, after gpui-kit's look: a search bar with a search icon over grouped rows (a
/// label, a check while `checked`, the shortcut's keys), filtered as the user types; Up / Down
/// move the highlight, Return chooses, Escape clears the query and then cancels.
#[component]
pub fn Command(props: CommandProps, cx: Scope<CommandEvent>) -> impl IntoElement {
    styled_command(&props)
        .on_select(move |id: &SharedString| cx.emit(CommandEvent::Select(id.clone())))
        .on_query_change(move |query: &SharedString| {
            cx.emit(CommandEvent::QueryChange(query.clone()))
        })
        .on_cancel(move |_: &()| cx.emit(CommandEvent::Cancel))
}

/// Props of [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandDialogProps {
    /// Whether the dialog is open (controlled: set it from `on_open_change`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// The commands in order; adjacent items with the same `group` show under one heading.
    #[prop(default)]
    pub items: Prop<Vec<CommandItem>>,
    /// The search field's placeholder (default "Type a command or search…").
    pub placeholder: Prop<Option<SharedString>>,
    /// What shows when nothing matches (default "No results found.").
    pub empty_text: Prop<Option<SharedString>>,
    /// What screen readers call the dialog and the list (default "Command palette").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Test ID of the dialog (with `<id>-backdrop` on its scrim).
    pub dialog_test_id: Prop<Option<SharedString>>,
}

/// Events emitted by [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandDialogEvent {
    /// The user chose an item: its id. The dialog asks to close too (`OpenChange(false)`).
    #[args(id)]
    Select(SharedString),
    /// The dialog asks to open or close (Escape, the backdrop, a choice).
    #[args(open)]
    OpenChange(bool),
}

/// A [`Command`] palette in `Dialog`'s styling (no close button, no padding): its search field
/// takes the focus as it opens, a choice or Escape on an empty query closes it.
#[component]
pub fn CommandDialog(props: CommandDialogProps, cx: Scope<CommandDialogEvent>) -> impl IntoElement {
    let label = props.accessibility_label;
    let label = computed(move || label.get().unwrap_or_else(|| "Command palette".into()));
    let (items, placeholder, empty_text) = (props.items, props.placeholder, props.empty_text);
    dialog()
        .open(props.open)
        .show_close_button(false)
        .dialog_test_id(props.dialog_test_id)
        .accessibility_label(move || Some(label.get()))
        .panel_class(Some(SharedString::from(
            "max-w-lg gap-0 overflow-hidden p-0",
        )))
        .on_open_change(move |open: &bool| cx.emit(CommandDialogEvent::OpenChange(*open)))
        .child(
            styled_command(&CommandProps {
                items,
                query: Prop::default(),
                default_query: Prop::default(),
                placeholder,
                empty_text,
                auto_focus: Prop::from(true),
                loading: Prop::default(),
                accessibility_label: Prop::default(),
            })
            .accessibility_label(move || Some(label.get()))
            .on_select(move |id: &SharedString| {
                cx.emit(CommandDialogEvent::Select(id.clone()));
                cx.emit(CommandDialogEvent::OpenChange(false));
            })
            .on_cancel(move |_: &()| cx.emit(CommandDialogEvent::OpenChange(false))),
        )
}

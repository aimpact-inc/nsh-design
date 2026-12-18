//! Native Rust `Tree` built on `nsh_base::tree()`: expandable rows after gpui-kit's look (a chevron
//! that turns as a folder opens, indentation guides, optional folder and file icons, the selected
//! row filled with `accent`), over NSH's behavior (virtualized rows, the WAI-ARIA tree keys,
//! typeahead, controlled `expanded` and `selected`).

use nsh_core::prelude::*;

pub use nsh_base::{SelectValue, TreeEntry, TreeItem};

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Points each level of depth indents a row by (one indentation guide's column).
pub const TREE_INDENT: f32 = 16.0;

/// Classes of the rows' scroll view.
pub const TREE_LIST_CLASS: &str = "gap-px p-1";

/// Classes of a row: 32 pt, `accent` while hovered or selected, the keyboard's ring.
pub fn tree_item_classes() -> String {
    cn(&[
        "group h-8 flex-row items-center rounded-md pl-1 pr-2 text-sm text-foreground",
        "hover:bg-accent/60 selected:bg-accent selected:text-accent-foreground disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Classes of one indentation guide: a 16 pt column with a hairline in its middle.
pub const TREE_GUIDE_CLASS: &str = "w-4 self-stretch items-center";

/// Classes of the hairline inside a guide.
pub const TREE_GUIDE_LINE_CLASS: &str = "w-px flex-1 bg-border";

/// Classes of a folder's chevron, turned a quarter while it is expanded.
pub fn tree_chevron_classes() -> String {
    cn(&[
        "shrink-0 text-muted-foreground transition-transform duration-150 motion-reduce:transition-none",
        "group-aria-expanded:rotate-90",
    ])
}

/// Draws a row: a guide per level of depth, the chevron (a leaf keeps its place), the icon with
/// `icons`, then the label.
pub fn tree_item_content(entry: &TreeEntry, icons: bool) -> AnyElement {
    let guides = (0..entry.depth)
        .map(|_| {
            view()
                .app_class(TREE_GUIDE_CLASS)
                .child(view().app_class(TREE_GUIDE_LINE_CLASS))
                .into_element()
        })
        .collect::<Vec<_>>();
    let chevron = if entry.folder {
        icon()
            .name("chevron-right")
            .size(16.0)
            .icon_class(Some(SharedString::from(tree_chevron_classes())))
            .into_element()
    } else {
        view().app_class("size-4 shrink-0").into_element()
    };
    let glyph = icons.then(|| {
        icon()
            .name(if entry.folder { "folder" } else { "file" })
            .size(16.0)
            .icon_class(Some(SharedString::from("shrink-0 text-muted-foreground")))
    });
    view()
        .app_class("flex-1 self-stretch flex-row items-center gap-1.5")
        .child(view().app_class("self-stretch flex-row").children(guides))
        .child(chevron)
        .child(glyph)
        .child(text(entry.label.clone()).app_class("min-w-0 flex-1 line-clamp-1"))
        .into_element()
}

/// Props of [`Tree`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeProps {
    /// The items at the top, each with the items under it.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The expanded items' ids (controlled). Omit it to let the tree keep its own.
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// The expanded items at first while `expanded` is omitted.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// The selected item's id (controlled, `null` for none). Omit it to let the tree keep its own.
    #[prop(default)]
    pub selected: Prop<SelectValue>,
    /// The selected item at first while `selected` is omitted.
    pub default_selected: Prop<Option<SharedString>>,
    /// A folder icon before each folder's label and a file icon before each leaf's.
    #[prop(default)]
    pub icons: Prop<bool>,
    /// No presses or keys; dims the rows.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the tree.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Tree`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeEvent {
    /// The user expanded or collapsed an item: the expanded ids as they would be.
    #[args(expanded)]
    ExpandedChange(Vec<SharedString>),
    /// The user selected another item: its id.
    #[args(selected)]
    SelectedChange(SharedString),
    /// The user acted on an item: Return on a leaf, or a double press.
    #[args(id)]
    Action(SharedString),
}

/// Items that hold items, after gpui-kit's look: rows with a chevron that turns as a folder opens,
/// a guide per level, optional icons, the selected row filled. Up / Down move the selection,
/// Right / Left expand and collapse (or move in and out), Return acts, typeahead jumps. Give it a
/// height for its rows to scroll.
#[component]
pub fn Tree(props: TreeProps, cx: Scope<TreeEvent>) -> impl IntoElement {
    let icons = props.icons;
    nsh_base::tree()
        .items(props.items)
        .expanded(props.expanded)
        .default_expanded(props.default_expanded)
        .selected(props.selected)
        .default_selected(props.default_selected)
        .disabled(props.disabled)
        .reveal(move || !reduce_motion())
        .accessibility_label(props.accessibility_label)
        .app_class("w-full")
        .list_class(Some(SharedString::from(TREE_LIST_CLASS)))
        .item_class(Some(SharedString::from(tree_item_classes())))
        .render_item(move |entry: &TreeEntry| tree_item_content(entry, icons.get()))
        .on_expanded_change(move |expanded: &Vec<SharedString>| {
            cx.emit(TreeEvent::ExpandedChange(expanded.clone()))
        })
        .on_selected_change(move |id: &SharedString| cx.emit(TreeEvent::SelectedChange(id.clone())))
        .on_action(move |id: &SharedString| cx.emit(TreeEvent::Action(id.clone())))
}

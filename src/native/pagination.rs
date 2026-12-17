//! Native Rust `Pagination` built on `nsh_base::pagination()`: shadcn/ui's look, 32 pt ghost
//! page buttons with the current page outlined, chevrons for Previous / Next and an ellipsis for
//! the pages left out.

use nsh_base::{PaginationItemKind, PaginationItemState};
use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Classes of each item: a 32 pt square ghost button, outlined on the current page.
pub fn pagination_item_classes() -> String {
    cn(&[
        "size-8 shrink-0 items-center justify-center rounded-md border border-transparent",
        "text-sm font-medium text-foreground tabular-nums hover:bg-accent dark:hover:bg-accent/50",
        "selected:border-border selected:bg-background selected:shadow-xs dark:selected:border-input dark:selected:bg-input/30",
        "disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Props of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    /// The current page, from 1 (controlled: set it from `on_change`).
    pub page: Prop<u32>,
    /// How many pages there are (at least 1).
    pub total_pages: Prop<u32>,
    /// The most page buttons at once, the first and last included (at least 5; default 7).
    #[prop(default = 7)]
    pub visible_pages: Prop<u32>,
    /// Only Previous, the children and Next: a pager for a narrow screen.
    #[prop(default)]
    pub compact: Prop<bool>,
    /// No item takes a press.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the navigation (what it pages through).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// What screen readers say for Previous (default "Previous").
    pub previous_accessibility_label: Prop<Option<SharedString>>,
    /// What screen readers say for Next (default "Next").
    pub next_accessibility_label: Prop<Option<SharedString>>,
    /// Content after the pages, before Next ("3 of 12" while `compact`).
    pub children: Prop<Children>,
}

/// Events emitted by [`Pagination`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    /// The user picked a page (never the current one).
    #[args(page)]
    Change(u32),
}

/// The pages of a set as a row of buttons, with Previous / Next and ellipses.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    let previous = props.previous_accessibility_label;
    let next = props.next_accessibility_label;
    nsh_base::pagination()
        .page(props.page)
        .total_pages(props.total_pages)
        .visible_pages(props.visible_pages)
        .compact(props.compact)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .previous_accessibility_label(move || {
            Some(
                previous
                    .get()
                    .unwrap_or_else(|| SharedString::from("Previous")),
            )
        })
        .next_accessibility_label(move || {
            Some(next.get().unwrap_or_else(|| SharedString::from("Next")))
        })
        .app_class("flex-row items-center gap-1")
        .item_class(Some(SharedString::from(pagination_item_classes())))
        .render_item(|item: &PaginationItemState| -> AnyElement {
            let glyph = |name: &'static str| {
                icon()
                    .name(name)
                    .size(16.0)
                    .icon_class(Some(SharedString::from("text-current")))
                    .into_element()
            };
            match item.kind {
                PaginationItemKind::Previous => glyph("chevron-left"),
                PaginationItemKind::Next => glyph("chevron-right"),
                PaginationItemKind::Ellipsis => icon()
                    .name("ellipsis")
                    .size(16.0)
                    .icon_class(Some(SharedString::from("text-muted-foreground")))
                    .into_element(),
                _ => text(item.page.to_string()).into_element(),
            }
        })
        .on_change(move |page: &u32| cx.emit(PaginationEvent::Change(*page)))
        .child(props.children)
}

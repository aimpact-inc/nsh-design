//! Native Rust `Breadcrumb`: the path to the current page as muted links between chevrons, the
//! last item the current page (shadcn/ui's Breadcrumb in one control).

use nsh_core::prelude::*;
use nsh_core::{AccessibilityCurrent, AccessibilityState};

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Classes of a link item (every item but the last).
pub fn breadcrumb_link_classes() -> String {
    cn(&[
        "rounded-sm text-sm text-muted-foreground hover:text-foreground",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Classes of the current page (the last item).
pub const BREADCRUMB_PAGE_CLASS: &str = "text-sm font-normal text-foreground";
/// Classes of the chevron between items.
pub const BREADCRUMB_SEPARATOR_CLASS: &str = "text-muted-foreground";

/// Props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// The path, from the root to the current page (the last one).
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers call the navigation (default "Breadcrumb").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbEvent {
    /// A link was pressed: its index in `items` (never the current page's).
    #[args(index)]
    Select(u32),
}

/// The path to the current page: each earlier item a link that reports its index, chevrons
/// between them, the last item the current page for screen readers.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, cx: Scope<BreadcrumbEvent>) -> impl IntoElement {
    let items = props.items;
    let label = props.accessibility_label;
    let last = computed(move || items.with(|v| v.len().saturating_sub(1)));
    view()
        .role(AccessibilityRole::Navigation)
        .optional_label(move || {
            Some(
                label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Breadcrumb")),
            )
        })
        .app_class("flex-row flex-wrap items-center gap-1.5")
        .child(each(
            move || items.get().into_iter().enumerate().collect::<Vec<_>>(),
            |(i, item): &(usize, SharedString)| (*i, item.clone()),
            move |entry, _| {
                let index = entry.get_untracked().0;
                let name = move || entry.get().1;
                let current = move || index == last.get();
                view()
                    .app_class("flex-row items-center gap-1.5")
                    .child(when(
                        move || index > 0,
                        || {
                            icon()
                                .name("chevron-right")
                                .size(14.0)
                                .icon_class(Some(SharedString::from(BREADCRUMB_SEPARATOR_CLASS)))
                        },
                    ))
                    .child(
                        when(current, move || {
                            text(name)
                                .app_class(BREADCRUMB_PAGE_CLASS)
                                .role(AccessibilityRole::Link)
                                .disabled(true)
                                .accessibility_state(AccessibilityState {
                                    current: Some(AccessibilityCurrent::Page),
                                    ..AccessibilityState::default()
                                })
                        })
                        .otherwise(move || {
                            view()
                                .role(AccessibilityRole::Link)
                                .optional_label(move || Some(name()))
                                .app_class(breadcrumb_link_classes())
                                .on_press(move |_: &()| {
                                    cx.emit(BreadcrumbEvent::Select(index as u32))
                                })
                                .child(text(name))
                        }),
                    )
            },
        ))
}

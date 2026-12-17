//! Native Rust `Accordion` and `AccordionItem` built on `nsh_base`'s unstyled accordion parts:
//! shadcn/ui's look (a rule under each item, a 14 pt medium title and a chevron that turns as the
//! item opens), with controlled and uncontrolled `value`.

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Classes of an item: a rule under it.
pub const ACCORDION_ITEM_CLASS: &str = "border-b border-border";
/// Classes of an item's content, under the trigger.
pub const ACCORDION_CONTENT_CLASS: &str = "pb-4 text-sm text-foreground";
/// Classes of the trigger's title.
pub const ACCORDION_TITLE_CLASS: &str = "flex-1 text-sm font-medium text-foreground";

/// Classes of an item's trigger: a full-width row, its title then the chevron.
pub fn accordion_trigger_classes() -> String {
    cn(&[
        "group flex-row flex-1 items-start justify-between gap-4 rounded-md py-4 disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Classes of the chevron, turned half a turn while its item is open.
pub fn accordion_chevron_classes() -> String {
    cn(&[
        "shrink-0 text-muted-foreground transition-transform duration-200 motion-reduce:transition-none",
        "group-aria-expanded:rotate-180",
    ])
}

/// Props of [`Accordion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionProps {
    /// The open items' values. Omit it (`None` / JS `undefined`) to let the accordion keep its
    /// own from `default_value`.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// The open items at first while `value` is omitted.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Several items open at once; without it, opening an item closes the one that was.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// No item opens or closes.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The [`AccordionItem`]s.
    pub children: Prop<Children>,
}

/// Events emitted by [`Accordion`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccordionEvent {
    /// A trigger was pressed: the open items' values as they would be.
    #[args(value)]
    Change(Vec<SharedString>),
}

/// Stacked sections that expand and collapse under their titles (an FAQ, a settings page's
/// groups), one at a time or, with `multiple`, several.
#[component]
pub fn Accordion(props: AccordionProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    let controlled = props.value;
    let internal = signal(props.default_value.get_untracked());
    let open = computed(move || controlled.get().unwrap_or_else(|| internal.get()));
    nsh_base::accordion()
        .value(open)
        .multiple(props.multiple)
        .disabled(props.disabled)
        .app_class("w-full")
        .on_change(move |next: &Vec<SharedString>| {
            if controlled.get_untracked().is_none() {
                internal.set(next.clone());
            }
            cx.emit(AccordionEvent::Change(next.clone()));
        })
        .child(props.children)
}

/// Props of [`AccordionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionItemProps {
    /// What identifies the item in the accordion's `value` (not its title, which is translated).
    pub value: Prop<SharedString>,
    /// The title on the trigger; also what screen readers call the content.
    pub title: Prop<SharedString>,
    /// Its trigger takes no presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Heading level for screen readers (default 3).
    #[prop(default = 3)]
    pub level: Prop<u32>,
    /// The content shown while the item is open.
    pub children: Prop<Children>,
}

/// One section of an [`Accordion`]: a heading whose trigger shows the title and a chevron, and
/// the content revealed under it (no animation under reduced motion).
#[component]
pub fn AccordionItem(props: AccordionItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    nsh_base::accordion_item()
        .value(props.value)
        .disabled(props.disabled)
        .app_class(ACCORDION_ITEM_CLASS)
        .child(
            nsh_base::accordion_header().level(props.level).child(
                nsh_base::accordion_trigger()
                    .app_class(accordion_trigger_classes())
                    .child(text(move || title.get()).app_class(ACCORDION_TITLE_CLASS))
                    .child(
                        icon()
                            .name("chevron-down")
                            .size(16.0)
                            .icon_class(Some(SharedString::from(accordion_chevron_classes()))),
                    ),
            ),
        )
        .child(
            nsh_base::accordion_panel()
                .reveal(move || !reduce_motion())
                .accessibility_label(move || Some(title.get()))
                .child(
                    view()
                        .app_class(ACCORDION_CONTENT_CLASS)
                        .child(props.children),
                ),
        )
}

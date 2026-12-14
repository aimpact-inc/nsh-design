//! Native Rust `ScrollArea` component and `scrollbar_theme()` helper built on
//! `nsh_core::prelude::scroll()` and `nsh_base::ScrollbarTheme`.

use nsh_base::{ScrollbarLook, ScrollbarTheme};
use nsh_core::element::ScrollEvent;
use nsh_core::prelude::*;

use crate::recipes::{
    SCROLL_AREA_CLASS, SCROLLBAR_HORIZONTAL_CLASS, SCROLLBAR_THUMB_CLASS, SCROLLBAR_VERTICAL_CLASS,
    cn,
};

/// Returns the kit's shared [`ScrollbarTheme`]: a thin rounded `bg-border` thumb (`w-2.5 p-px`
/// vertical, `h-2.5 p-px` horizontal) on a clear track, shown while scrolling.
pub fn scrollbar_theme() -> ScrollbarTheme {
    let mut vertical = ScrollbarLook::default();
    vertical.class = Some(SharedString::from(SCROLLBAR_VERTICAL_CLASS));
    vertical.thumb_class = Some(SharedString::from(SCROLLBAR_THUMB_CLASS));

    let mut horizontal = ScrollbarLook::default();
    horizontal.class = Some(SharedString::from(SCROLLBAR_HORIZONTAL_CLASS));
    horizontal.thumb_class = Some(SharedString::from(SCROLLBAR_THUMB_CLASS));

    let mut theme = ScrollbarTheme::default();
    theme.vertical = Some(vertical);
    theme.horizontal = Some(horizontal);
    theme
}

/// Props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Scrolls horizontally when `true` (default `false`: vertical scrolling). Read once at mount.
    #[prop(default)]
    pub horizontal: Prop<bool>,
    /// Enables or disables user scrolling (default `true`).
    #[prop(default = true)]
    pub scrollable: Prop<bool>,
    /// Layout classes applied to the inner scrolling content container (e.g. `"gap-4 p-4"`).
    pub content_class: Prop<Option<SharedString>>,
    /// Scrolling content inside the viewport.
    pub children: Prop<Children>,
}

/// Events emitted by [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrollAreaEvent {
    /// Emitted when the scroll viewport moves, carrying the current content offset.
    #[args(offset)]
    Scroll(Point<Points>),
}

/// Scrollable viewport (`min-h-0`) styled with the kit's [`scrollbar_theme`].
#[component]
pub fn ScrollArea(props: ScrollAreaProps, cx: Scope<ScrollAreaEvent>) -> impl IntoElement {
    let horizontal = props.horizontal.get_untracked();
    let content_class = props.content_class;

    scroll()
        .when(horizontal, nsh_core::prelude::Scroll::horizontal)
        .scrollable(props.scrollable)
        .scrollbar(scrollbar_theme())
        .app_class(SCROLL_AREA_CLASS)
        .on_scroll(move |event: &ScrollEvent| {
            cx.emit(ScrollAreaEvent::Scroll(event.offset));
        })
        .child(
            view()
                .app_class(move || {
                    let extra = content_class.get().unwrap_or_default();
                    let dir = if horizontal { "flex-row" } else { "" };
                    let merged = cn(&[dir, &extra]);
                    (!merged.is_empty()).then(|| SharedString::from(merged))
                })
                .child(props.children),
        )
}

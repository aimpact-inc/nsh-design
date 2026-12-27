//! Native Rust `Empty` family: a centered state with media, a title, a description and the next
//! action (shadcn/ui's Empty), with the same recipes as the TSX parts.

use nsh_core::prelude::*;

use crate::recipes::{empty_box, empty_media_box};

/// Props of [`Empty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyProps {
    /// `EmptyHeader` and `EmptyContent`.
    pub children: Prop<Children>,
}

/// What stands in for a list or page with nothing in it yet; `border border-border` puts a dashed
/// frame around it.
#[component]
pub fn Empty(props: EmptyProps) -> impl IntoElement {
    view().app_class(empty_box()).child(props.children)
}

/// Props of [`EmptyHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyHeaderProps {
    /// `EmptyMedia`, `EmptyTitle` and `EmptyDescription`.
    pub children: Prop<Children>,
}

/// The state's media and words.
#[component]
pub fn EmptyHeader(props: EmptyHeaderProps) -> impl IntoElement {
    view()
        .app_class("max-w-sm items-center gap-2")
        .child(props.children)
}

/// Props of [`EmptyMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyMediaProps {
    /// Puts an icon in a muted 40 pt tile; otherwise the children stand as given.
    #[prop(default)]
    pub icon: Prop<bool>,
    /// The icon or picture.
    pub children: Prop<Children>,
}

/// The state's picture.
#[component]
pub fn EmptyMedia(props: EmptyMediaProps) -> impl IntoElement {
    view()
        .app_class(move || Some(SharedString::from(empty_media_box(props.icon.get()))))
        .child(props.children)
}

/// Props of [`EmptyTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyTitleProps {
    /// The title.
    pub text: Prop<Option<SharedString>>,
}

/// What is empty.
#[component]
pub fn EmptyTitle(props: EmptyTitleProps) -> impl IntoElement {
    text(move || props.text.get().unwrap_or_default())
        .app_class("text-center text-lg font-medium text-foreground")
}

/// Props of [`EmptyDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyDescriptionProps {
    /// The description.
    pub text: Prop<Option<SharedString>>,
}

/// What to do about it.
#[component]
pub fn EmptyDescription(props: EmptyDescriptionProps) -> impl IntoElement {
    text(move || props.text.get().unwrap_or_default())
        .app_class("text-center text-sm text-muted-foreground")
}

/// Props of [`EmptyContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyContentProps {
    /// Buttons.
    pub children: Prop<Children>,
}

/// The next action.
#[component]
pub fn EmptyContent(props: EmptyContentProps) -> impl IntoElement {
    view()
        .app_class("w-full max-w-sm min-w-0 items-center gap-4")
        .child(props.children)
}

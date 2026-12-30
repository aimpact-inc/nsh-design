//! Native Rust `Sidebar` family (shadcn/ui's Sidebar), with the same recipes as the TSX parts. Its
//! width comes from its column.

use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::native::icon_motion::plays_icons;
use crate::native::icon::icon;
use crate::native::scroll_area::scroll_area;
use crate::native::separator::separator;
use crate::recipes::{SidebarMenuButtonSize, sidebar_menu_button_box, sidebar_menu_button_text};

/// Props of [`Sidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarProps {
    /// `SidebarHeader`, `SidebarContent` and `SidebarFooter`.
    pub children: Prop<Children>,
}

/// The `sidebar` surface with its `sidebar-border` edge.
#[component]
pub fn Sidebar(props: SidebarProps) -> impl IntoElement {
    view()
        .app_class("flex-1 border-r border-sidebar-border bg-sidebar")
        .child(props.children)
}

/// Props of [`SidebarHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarHeaderProps {
    /// What stays above the scrolling middle.
    pub children: Prop<Children>,
}

/// The sidebar's top.
#[component]
pub fn SidebarHeader(props: SidebarHeaderProps) -> impl IntoElement {
    view().app_class("gap-2 p-2").child(props.children)
}

/// Props of [`SidebarContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarContentProps {
    /// `SidebarGroup`s.
    pub children: Prop<Children>,
}

/// The scrolling middle of the sidebar. A long list virtualizes itself instead (`list`).
#[component]
pub fn SidebarContent(props: SidebarContentProps) -> impl IntoElement {
    scroll_area()
        .app_class("flex-1")
        .child(view().app_class("gap-2").child(props.children))
}

/// Props of [`SidebarFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarFooterProps {
    /// What stays below the scrolling middle.
    pub children: Prop<Children>,
}

/// The sidebar's foot.
#[component]
pub fn SidebarFooter(props: SidebarFooterProps) -> impl IntoElement {
    view().app_class("gap-2 p-2").child(props.children)
}

/// Props of [`SidebarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarSeparatorProps {}

/// A hairline between groups.
#[component]
pub fn SidebarSeparator(_props: SidebarSeparatorProps) -> impl IntoElement {
    separator().app_class("mx-2 w-auto bg-sidebar-border")
}

/// Props of [`SidebarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupProps {
    /// A `SidebarGroupLabel` and a `SidebarMenu`.
    pub children: Prop<Children>,
}

/// One group of rows.
#[component]
pub fn SidebarGroup(props: SidebarGroupProps) -> impl IntoElement {
    view().app_class("min-w-0 p-2").child(props.children)
}

/// Props of [`SidebarGroupLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupLabelProps {
    /// The heading.
    pub text: Prop<Option<SharedString>>,
    /// An action at its end.
    pub children: Prop<Children>,
}

/// A group's heading, with an optional action at its end.
#[component]
pub fn SidebarGroupLabel(props: SidebarGroupLabelProps) -> impl IntoElement {
    view()
        .app_class("h-8 shrink-0 flex-row items-center gap-2 px-2")
        .child(
            text(move || props.text.get().unwrap_or_default())
                .role(AccessibilityRole::Header)
                .accessibility_level(2)
                .app_class("flex-1 text-xs font-medium text-muted-foreground"),
        )
        .child(props.children)
}

/// Props of [`SidebarMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuProps {
    /// `SidebarMenuButton`s.
    pub children: Prop<Children>,
}

/// The rows of a group.
#[component]
pub fn SidebarMenu(props: SidebarMenuProps) -> impl IntoElement {
    view().app_class("min-w-0 gap-1").child(props.children)
}

/// Props of [`SidebarMenuButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuButtonProps {
    /// Its name, also what screen readers say without an `accessibility_label`.
    pub label: Prop<Option<SharedString>>,
    /// Leading Lucide icon.
    pub icon: Prop<Option<SharedString>>,
    /// The current page or conversation.
    #[prop(default)]
    pub active: Prop<bool>,
    /// `"sm"` 28 pt, `"default"` 32 pt, `"lg"` 48 pt (a row with a second line).
    #[prop(default)]
    pub size: Prop<SidebarMenuButtonSize>,
    /// Dims the row and ignores presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Screen-reader name when it differs from `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Trailing elements (a `SidebarMenuBadge`).
    pub children: Prop<Children>,
}

/// Events emitted by [`SidebarMenuButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarMenuButtonEvent {
    /// Pressed, by pointer or keyboard.
    Press,
}

/// A row lit in `sidebar-accent` under the pointer and while active.
#[component]
pub fn SidebarMenuButton(
    props: SidebarMenuButtonProps,
    cx: Scope<SidebarMenuButtonEvent>,
) -> impl IntoElement {
    let active = props.active;
    provide_foreground(move || {
        SharedString::from(if active.get() {
            "text-sidebar-accent-foreground"
        } else {
            "text-sidebar-foreground"
        })
    });
    plays_icons(nsh_base::button(), move || props.disabled.get())
        .disabled(props.disabled)
        .selected(active)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
        })
        .app_class(move || {
            Some(SharedString::from(sidebar_menu_button_box(
                props.size.get(),
                active.get(),
                props.disabled.get(),
            )))
        })
        .on_press(move |_: &()| cx.emit(SidebarMenuButtonEvent::Press))
        .child(when(
            move || props.icon.get().is_some(),
            move || icon().name(move || props.icon.get().unwrap_or_default()),
        ))
        .child(when(
            move || props.label.get().is_some(),
            move || {
                text(move || props.label.get().unwrap_or_default()).app_class(move || {
                    Some(SharedString::from(sidebar_menu_button_text(
                        props.size.get(),
                        active.get(),
                    )))
                })
            },
        ))
        .child(props.children)
}

/// Props of [`SidebarMenuBadge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuBadgeProps {
    /// A count or a short status.
    pub text: Prop<Option<SharedString>>,
    /// What screen readers say for it ("3 waiting").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A count or status at the end of a [`SidebarMenuButton`].
#[component]
pub fn SidebarMenuBadge(props: SidebarMenuBadgeProps) -> impl IntoElement {
    view()
        .accessible(move || props.accessibility_label.get().is_some())
        .optional_label(props.accessibility_label)
        .app_class("h-5 min-w-5 shrink-0 items-center justify-center rounded-md px-1")
        .child(
            text(move || props.text.get().unwrap_or_default())
                .app_class("text-xs font-medium tabular-nums text-sidebar-foreground"),
        )
}

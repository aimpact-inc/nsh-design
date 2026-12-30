//! Native Rust `Toolbar`, `ToolbarGroup`, `ToolbarSeparator`, `ToolbarButton` and
//! `ToolbarToggle` built on `nsh_base`'s toolbar: after gpui-kit's look, a transparent bar of
//! quiet 32 pt ghost commands and toggles (Toggle's `sm` box, `bg-accent` while pressed), hairline
//! separators between runs, one stop of the keyboard focus whose arrow keys move between items.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::native::icon_motion::plays_icons;
use crate::native::icon::icon;
use crate::recipes::{
    MOTION_POPUP, MOTION_POPUP_HIDDEN, ToggleSize, ToggleVariant, cn, toggle_box_classes,
    toggle_foreground, toggle_text_classes,
};

/// The axis of the nearest [`Toolbar`], for its groups and separators.
#[derive(Clone, Copy)]
struct ToolbarAxis(Axis);

fn toolbar_axis() -> Axis {
    use_context::<ToolbarAxis>().map_or(Axis::Horizontal, |a| a.0)
}

/// Classes of a toolbar or one of its groups: a row (a column when vertical) of items 4 pt apart.
pub fn toolbar_classes(axis: Axis) -> &'static str {
    match axis {
        Axis::Horizontal => "flex-row items-center gap-1",
        Axis::Vertical => "flex-col items-center gap-1",
    }
}

/// Classes of a separator: a hairline across the toolbar, 20 pt long.
pub fn toolbar_separator_classes(axis: Axis) -> &'static str {
    match axis {
        Axis::Horizontal => "mx-1 h-5 w-px shrink-0 bg-border",
        Axis::Vertical => "my-1 h-px w-5 shrink-0 bg-border",
    }
}

/// Classes of a toolbar item: Toggle's `sm` box (32 pt high, at least 32 pt wide), `bg-accent`
/// while `pressed`, and its label text.
pub fn toolbar_item_classes(pressed: bool) -> String {
    cn(&[
        &toggle_box_classes(ToggleVariant::Default, ToggleSize::Sm, pressed),
        "shrink-0 gap-1.5",
        &toggle_text_classes(pressed),
    ])
}

/// The inverted tooltip of an icon-only item (IconButton's), saying its label.
fn label_tip(label: Prop<SharedString>) -> nsh_base::TooltipElement {
    nsh_base::tooltip()
        .placement(Placement::Top)
        .offset(px(4.0))
        .app_class(cn(&[
            "flex-row items-center gap-3 rounded-md bg-foreground px-3 py-1.5",
            MOTION_POPUP,
        ]))
        .starting_class(MOTION_POPUP_HIDDEN)
        .ending_class(MOTION_POPUP_HIDDEN)
        .child(text(label).app_class("text-xs text-background"))
}

/// An item's icon and, unless it is icon-only, its label.
fn item_content(
    icon_name: Prop<Option<SharedString>>,
    label: Prop<SharedString>,
    text_shown: bool,
) -> View {
    view()
        .app_class("flex-row items-center gap-1.5")
        .child(when(
            move || icon_name.with(Option::is_some),
            move || {
                icon()
                    .name(move || icon_name.get().unwrap_or_default())
                    .size(16.0)
            },
        ))
        .child(when(move || text_shown, move || text(label)))
}

/// Props of [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// `horizontal` (default) or `vertical`: the layout and the arrow keys. Read when it is made.
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// Every item is disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the toolbar ("Formatting").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The items, [`ToolbarGroup`]s and [`ToolbarSeparator`]s (and whatever else: a title, a
    /// spacer).
    pub children: Prop<Children>,
}

/// A transparent bar of commands (a text editor's formatting, a panel header's actions): one
/// stop of Tab, Left / Right (Up / Down when vertical), Home and End moving between its items.
#[component]
pub fn Toolbar(props: ToolbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let axis = props.orientation.get_untracked();
    provide_context(ToolbarAxis(axis));
    nsh_base::toolbar()
        .axis(axis)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(toolbar_classes(axis))
        .child(props.children)
}

/// Props of [`ToolbarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarGroupProps {
    /// Every item of the group is disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the run ("History", "Alignment").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The group's items.
    pub children: Prop<Children>,
}

/// A run of related items in a [`Toolbar`], read as one group by screen readers.
#[component]
pub fn ToolbarGroup(props: ToolbarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::toolbar_group()
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(toolbar_classes(toolbar_axis()))
        .child(props.children)
}

/// Props of [`ToolbarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarSeparatorProps {}

/// A hairline between runs of a [`Toolbar`]'s items, never a stop of the focus.
#[component]
pub fn ToolbarSeparator(_props: ToolbarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::toolbar_separator().app_class(toolbar_separator_classes(toolbar_axis()))
}

/// Props of [`ToolbarButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarButtonProps {
    /// Lucide icon name.
    pub icon: Prop<Option<SharedString>>,
    /// What it does: shown beside the icon, or, with `icon_only`, its tooltip and what screen
    /// readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Only the icon shows, the label in a tooltip. Read when it is made.
    #[prop(default)]
    pub icon_only: Prop<bool>,
    /// No presses; skipped by the arrow keys.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ToolbarButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarButtonEvent {
    /// The button was pressed.
    Press,
}

/// A command in a [`Toolbar`]: a quiet ghost button, its icon and label or the icon alone.
#[component]
pub fn ToolbarButton(props: ToolbarButtonProps, cx: Scope<ToolbarButtonEvent>) -> impl IntoElement {
    let label = props.label;
    let icon_only = props.icon_only.get_untracked() && props.icon.get_untracked().is_some();
    provide_foreground(|| SharedString::from(toggle_foreground(false)));
    plays_icons(nsh_base::button(), move || props.disabled.get())
        .accessibility_label(move || Some(label.get()))
        .disabled(props.disabled)
        .app_class(toolbar_item_classes(false))
        .when(icon_only, |b| b.tooltip(label_tip(label)))
        .on_press(move |_: &()| cx.emit(ToolbarButtonEvent::Press))
        .child(item_content(props.icon, label, !icon_only))
}

/// Props of [`ToolbarToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarToggleProps {
    /// Lucide icon name.
    pub icon: Prop<Option<SharedString>>,
    /// What it turns on: shown beside the icon, or, with `icon_only`, its tooltip and what
    /// screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Only the icon shows, the label in a tooltip. Read when it is made.
    #[prop(default)]
    pub icon_only: Prop<bool>,
    /// On or off (controlled: set it from `on_pressed_change`). Omit it to let the toggle keep
    /// its own from `default_pressed`.
    pub pressed: Prop<Option<bool>>,
    /// On at first while `pressed` is omitted.
    #[prop(default)]
    pub default_pressed: Prop<bool>,
    /// No presses; skipped by the arrow keys.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ToolbarToggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarToggleEvent {
    /// The toggle was pressed: the state it asks for.
    #[args(pressed)]
    PressedChange(bool),
}

/// A two-state item in a [`Toolbar`] (bold, italic): Toggle's `sm` box, `bg-accent` while on.
#[component]
pub fn ToolbarToggle(props: ToolbarToggleProps, cx: Scope<ToolbarToggleEvent>) -> impl IntoElement {
    let label = props.label;
    let icon_only = props.icon_only.get_untracked() && props.icon.get_untracked().is_some();
    let controlled = props.pressed;
    let own = signal(props.default_pressed.get_untracked());
    let pressed = computed(move || controlled.get().unwrap_or_else(|| own.get()));
    provide_foreground(move || SharedString::from(toggle_foreground(pressed.get())));
    plays_icons(nsh_base::toggle(), move || props.disabled.get())
        .pressed(pressed)
        .disabled(props.disabled)
        .accessibility_label(move || Some(label.get()))
        .app_class(move || Some(SharedString::from(toolbar_item_classes(pressed.get()))))
        .when(icon_only, |t| t.tooltip(label_tip(label)))
        .on_change(move |next: &bool| {
            if controlled.get_untracked().is_none() {
                own.set(*next);
            }
            cx.emit(ToolbarToggleEvent::PressedChange(*next));
        })
        .child(item_content(props.icon, label, !icon_only))
}

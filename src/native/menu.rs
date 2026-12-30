//! Native Rust `DropdownMenu*` and `ContextMenu*` components built on `nsh_base::{menu,
//! context_menu, menu_item, menu_separator, submenu}`.
//!
//! Both menus register once with single-owner [`track_overlay`], share [`popup_surface`] and
//! [`popup_item`] (`44 pt` iOS / `48 dp` Android phone rows, compact desktop rows), and omit
//! `popup_ending_class` so menus close immediately and never swallow Escape from a dialog opened
//! by a menu item.

use nsh_base::{MenuPresentation, OpenChangeReason};
use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::native::icon_motion::plays_icons;
use crate::native::icon::icon;
use crate::native::overlay::track_overlay;
use crate::native::popup::{popup_item, popup_surface};
use crate::recipes::{FOCUS_RING, MOTION_POPUP_HIDDEN, cn};
use crate::runtime::control_defaults;

/// Base width and padding classes shared by [`DropdownMenu`] and [`ContextMenu`] popups.
pub const MENU_POPUP_BASE: &str = "min-w-32 p-1";

/// Default gap (in points) between a [`DropdownMenu`] trigger and its popup.
pub const MENU_DEFAULT_OFFSET: f32 = 4.0;

/// Destructive hover and focus wash classes added to destructive menu items.
pub const MENU_ITEM_DESTRUCTIVE_CLASS: &str =
    "hover:bg-destructive/10 focus:bg-destructive/10 dark:hover:bg-destructive/20 dark:focus:bg-destructive/20";

/// Separator hairline classes for [`DropdownMenuSeparator`].
pub const MENU_SEPARATOR_CLASS: &str = "-mx-1 my-1 h-px bg-border";

/// Shortcut text classes for [`DropdownMenuShortcut`].
pub const MENU_SHORTCUT_CLASS: &str = "ml-auto text-xs tracking-widest text-muted-foreground";

/// Indicator column classes for [`DropdownMenuCheckboxItem`].
pub const MENU_INDICATOR_CLASS: &str = "w-4 items-center justify-center";

/// Computes the popup surface classes for [`DropdownMenu`] and [`ContextMenu`].
pub fn menu_popup_classes(extra: Option<&str>) -> String {
    let surface = popup_surface();
    cn(&[&surface, MENU_POPUP_BASE, extra.unwrap_or("")])
}

/// Computes the interactive row classes for [`DropdownMenuItem`], honoring phone touch targets
/// (`>= 44 pt` iOS / `>= 48 dp` Android / compact desktop) and destructive hover/focus wash.
pub fn menu_item_classes(destructive: bool) -> String {
    let base = popup_item();
    cn(&[
        &base,
        if destructive {
            MENU_ITEM_DESTRUCTIVE_CLASS
        } else {
            ""
        },
    ])
}

/// Computes the interactive row classes for a [`DropdownMenuSub`] trigger row.
pub fn menu_sub_trigger_classes() -> String {
    let base = popup_item();
    cn(&[&base, FOCUS_RING])
}

/// Visual tone of a [`DropdownMenuItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MenuItemVariant {
    /// Standard command row in popover foreground ink.
    #[default]
    Default,
    /// Destructive command (delete, remove, stop) tinted in status danger color.
    Destructive,
}

/// Indicator glyph style of a [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MenuCheckIndicator {
    /// Checkmark icon for independent boolean menu options (`role="menuitemcheckbox"`).
    #[default]
    Check,
    /// Filled dot for mutually exclusive menu choices (`role="menuitemradio"`).
    Radio,
}

/// Composable typed Rust menu recipe for pure-Rust consumers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuStyle {
    /// Optional additional classes merged after `min-w-32 p-1` on the menu surface.
    pub extra_class: Option<SharedString>,
}

/// Starts a typed [`MenuStyle`] recipe builder.
pub const fn menu_style() -> MenuStyle {
    MenuStyle { extra_class: None }
}

impl MenuStyle {
    /// Appends caller width/layout classes onto the menu popup surface recipe.
    pub fn extra_class(mut self, class: impl Into<SharedString>) -> Self {
        self.extra_class = Some(class.into());
        self
    }

    /// Resolves the menu popup classes (`menu_popup_classes`).
    pub fn popup_class(&self) -> String {
        menu_popup_classes(self.extra_class.as_deref())
    }

    /// Resolves the row classes for a regular or destructive menu item (`menu_item_classes`).
    pub fn item_class(&self, destructive: bool) -> String {
        menu_item_classes(destructive)
    }
}

/// Props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Controlled open state (`Some(true)` / `Some(false)`). Omit (`None`) for uncontrolled mode.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// How the menu presents itself (`auto`, `popover`, or `sheet`).
    #[prop(default)]
    pub presentation: Prop<MenuPresentation>,
    /// Side of the trigger where the popup opens (default `Placement::Bottom`).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (default `Align::Start`).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap in points between the trigger and popup (default `4 pt`).
    #[prop(default = Points(MENU_DEFAULT_OFFSET))]
    pub offset: Prop<Points>,
    /// Minimum distance in points kept from safe-area edges (default `0 pt`).
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Optional additional classes merged onto the menu popup surface (`min-w-32 p-1` default).
    pub popup_class: Prop<Option<SharedString>>,
    /// Optional classes for the backdrop when presented as a sheet on phones.
    pub backdrop_class: Prop<Option<SharedString>>,
    /// Trigger element (usually a [`crate::native::Button`]) that opens and anchors the menu.
    pub trigger: Prop<Option<Slot>>,
    /// Menu items, checkbox items, labels, separators, and submenus rendered lazily while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenu`] and [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Fired when the menu opens or closes, with the triggering [`OpenChangeReason`].
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// Fired once the menu is shown.
    Open,
    /// Fired once the menu has closed.
    Close,
    /// Fired when the user cancels the menu via Escape, back button, or outside/backdrop press.
    Cancel,
    /// Fired when the menu popup is positioned relative to its trigger or pointer.
    #[args(placement, bounds, available)]
    Position(Placement, Bounds<Points>, Size<Points>),
}

/// Trigger-anchored command menu built on `nsh_base::menu()` with single-owner [`track_overlay`],
/// keyboard arrow navigation, typeahead, submenus, Escape dismissal, and immediate exit (no
/// `popup_ending_class`) so a dialog opened from a menu item takes the very first Escape.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let shown = signal(props.default_open.get_untracked());
    let open_prop = props.open;

    track_overlay(move || open_prop.get().unwrap_or_else(|| shown.get()));

    nsh_base::menu()
        .open(props.open)
        .default_open(props.default_open)
        .presentation(props.presentation)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .margin(props.margin)
        .popup_class(move || {
            let extra = props.popup_class.get();
            Some(SharedString::from(menu_popup_classes(extra.as_deref())))
        })
        // Enter motion only: menus leave at once so a dialog opened by an item receives the first Escape.
        .popup_starting_class(MOTION_POPUP_HIDDEN)
        .backdrop_class(props.backdrop_class)
        .trigger(props.trigger.place(|el| el))
        .on_open_change(move |event: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, reason) = *event {
                if open_prop.get_untracked().is_none() {
                    shown.set(next);
                }
                cx.emit(DropdownMenuEvent::OpenChange(next, reason));
            }
        })
        .on_open(move |_: &()| cx.emit(DropdownMenuEvent::Open))
        .on_close(move |_: &()| cx.emit(DropdownMenuEvent::Close))
        .on_cancel(move |_: &()| cx.emit(DropdownMenuEvent::Cancel))
        .on_position(move |event: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::Position(placement, bounds, available) = *event {
                cx.emit(DropdownMenuEvent::Position(placement, bounds, available));
            }
        })
        .child(props.children)
}

/// Props of [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Controlled open state (`Some(true)` / `Some(false)`). Omit (`None`) for uncontrolled mode.
    pub open: Prop<Option<bool>>,
    /// Disables secondary-click, long-press, and keyboard context menu opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// How the menu presents itself (`auto`, `popover`, or `sheet`).
    #[prop(default)]
    pub presentation: Prop<MenuPresentation>,
    /// Gap in points between the pointer and popup (default `0 pt`).
    #[prop(default)]
    pub offset: Prop<Points>,
    /// Minimum distance in points kept from safe-area edges (default `0 pt`).
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Optional additional classes merged onto the menu popup surface (`min-w-32 p-1` default).
    pub popup_class: Prop<Option<SharedString>>,
    /// Optional classes for the backdrop when presented as a sheet on phones.
    pub backdrop_class: Prop<Option<SharedString>>,
    /// Target surface whose secondary click, held finger, or Shift+F10 opens the menu.
    pub trigger: Prop<Option<Slot>>,
    /// Menu items, checkbox items, labels, separators, and submenus rendered lazily while open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Secondary-click / long-press / Shift+F10 context menu built on `nsh_base::context_menu()`.
/// Shares [`track_overlay`] bookkeeping, [`popup_surface`], and immediate exit (no
/// `popup_ending_class`) with [`DropdownMenu`].
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let shown = signal(false);
    let open_prop = props.open;

    track_overlay(move || open_prop.get().unwrap_or_else(|| shown.get()));

    nsh_base::context_menu()
        .open(props.open)
        .disabled(props.disabled)
        .presentation(props.presentation)
        .offset(props.offset)
        .margin(props.margin)
        .popup_class(move || {
            let extra = props.popup_class.get();
            Some(SharedString::from(menu_popup_classes(extra.as_deref())))
        })
        // Enter motion only: context menus leave at once so a dialog opened by an item receives the first Escape.
        .popup_starting_class(MOTION_POPUP_HIDDEN)
        .backdrop_class(props.backdrop_class)
        .trigger(props.trigger.place(|el| el))
        .on_open_change(move |event: &nsh_base::ContextMenuEvents| {
            if let nsh_base::ContextMenuEvents::OpenChange(next, reason) = *event {
                if open_prop.get_untracked().is_none() {
                    shown.set(next);
                }
                cx.emit(DropdownMenuEvent::OpenChange(next, reason));
            }
        })
        .on_open(move |_: &()| cx.emit(DropdownMenuEvent::Open))
        .on_close(move |_: &()| cx.emit(DropdownMenuEvent::Close))
        .on_cancel(move |_: &()| cx.emit(DropdownMenuEvent::Cancel))
        .on_position(move |event: &nsh_base::ContextMenuEvents| {
            if let nsh_base::ContextMenuEvents::Position(placement, bounds, available) = *event {
                cx.emit(DropdownMenuEvent::Position(placement, bounds, available));
            }
        })
        .child(props.children)
}

/// Events emitted by [`DropdownMenuItem`] and [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// Fired once when the enabled menu item is activated by pointer press or keyboard Enter/Space.
    Select,
}

/// Shared row content layout used by [`DropdownMenuItem`], [`DropdownMenuCheckboxItem`], and
/// [`DropdownMenuSub`].
#[allow(clippy::too_many_arguments)]
fn item_content(
    leading: Option<Prop<Option<Slot>>>,
    icon_name: Option<Prop<Option<SharedString>>>,
    trailing_icon: Option<Prop<Option<SharedString>>>,
    shortcut: Option<Prop<Option<SharedString>>>,
    destructive: impl Fn() -> bool + Copy + 'static,
    label: Prop<SharedString>,
    description: Option<Prop<Option<SharedString>>>,
) -> impl IntoElement {
    let has_description = move || {
        description.is_some_and(|d| d.get().is_some_and(|text| !text.is_empty()))
    };
    let has_leading = move || leading.is_some_and(|slot| slot.get().is_some());

    view()
        .app_class(move || {
            Some(SharedString::from(cn(&[
                "min-w-0 flex-1 flex-row gap-2",
                if has_description() {
                    "items-start py-0.5"
                } else {
                    "items-center"
                },
            ])))
        })
        .when_some(leading, |el, slot| {
            el.child(when(
                move || slot.get().is_some(),
                move || view().app_class("shrink-0").child(slot.place(|node| node)),
            ))
        })
        .when_some(icon_name, |el, name_prop| {
            el.child(when(
                move || !has_leading() && name_prop.get().is_some_and(|n| !n.is_empty()),
                move || {
                    icon()
                        .name(move || name_prop.get().unwrap_or_default())
                        .icon_class(move || {
                            Some(SharedString::from(if destructive() {
                                control_defaults().status_text().danger
                            } else {
                                "text-muted-foreground"
                            }))
                        })
                },
            ))
        })
        .child(dynamic(move || {
            if has_description() {
                view()
                    .app_class("min-w-0 flex-1 gap-0.5")
                    .child(text(label).app_class(move || {
                        Some(SharedString::from(cn(&[
                            "text-sm",
                            if destructive() {
                                control_defaults().status_text().danger
                            } else {
                                "text-popover-foreground"
                            },
                        ])))
                    }))
                    .child(
                        text(move || {
                            description
                                .and_then(|d| d.get())
                                .unwrap_or_default()
                        })
                        .app_class("text-xs text-muted-foreground"),
                    )
                    .into_element()
            } else {
                text(label)
                    .app_class(move || {
                        Some(SharedString::from(cn(&[
                            "flex-1 text-sm",
                            if destructive() {
                                control_defaults().status_text().danger
                            } else {
                                "text-popover-foreground"
                            },
                        ])))
                    })
                    .into_element()
            }
        }))
        .when_some(trailing_icon, |el, trailing_prop| {
            el.child(when(
                move || trailing_prop.get().is_some_and(|n| !n.is_empty()),
                move || {
                    icon()
                        .name(move || trailing_prop.get().unwrap_or_default())
                        .icon_class("text-muted-foreground")
                },
            ))
        })
        .when_some(shortcut, |el, shortcut_prop| {
            el.child(when(
                move || shortcut_prop.get().is_some_and(|s| !s.is_empty()),
                move || {
                    text(move || shortcut_prop.get().unwrap_or_default())
                        .app_class(MENU_SHORTCUT_CLASS)
                },
            ))
        })
}

/// Check icon or radio dot shown while `checked`.
fn check_indicator(checked: Prop<bool>, indicator: Prop<MenuCheckIndicator>) -> impl IntoElement {
    view()
        .app_class("items-center justify-center")
        .child(when(checked, move || {
            dynamic(move || {
                if indicator.get() == MenuCheckIndicator::Radio {
                    view()
                        .app_class("size-2 rounded-full bg-popover-foreground")
                        .into_element()
                } else {
                    icon()
                        .name("check")
                        .icon_class("text-popover-foreground")
                        .into_element()
                }
            })
        }))
}

/// Props of [`DropdownMenuItemContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemContentProps {
    /// Visible row text.
    pub label: Prop<SharedString>,
    /// Optional muted second line rendered beneath `label`.
    pub description: Prop<Option<SharedString>>,
    /// Optional leading Lucide icon name (muted, or status danger when `destructive`).
    pub icon: Prop<Option<SharedString>>,
    /// Optional custom leading element rendered in place of `icon`.
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing Lucide icon name.
    pub trailing_icon: Prop<Option<SharedString>>,
    /// Optional keyboard shortcut hint rendered at the trailing edge.
    pub shortcut: Prop<Option<SharedString>>,
    /// Visual tone (`"default"` or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
}

/// What a menu row shows, for a host that mounts `nsh_base`'s menu item itself. The TSX
/// `DropdownMenuItem` does: its menu is `nsh/base`'s, and an item wrapped in a component of this
/// crate would queue its select event again, after the menu's own close event.
#[component]
pub fn DropdownMenuItemContent(props: DropdownMenuItemContentProps) -> impl IntoElement {
    let variant = props.variant;
    item_content(
        Some(props.leading),
        Some(props.icon),
        Some(props.trailing_icon),
        Some(props.shortcut),
        move || variant.get() == MenuItemVariant::Destructive,
        props.label,
        Some(props.description),
    )
}

/// Props of [`DropdownMenuItemIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemIndicatorProps {
    /// Whether the mark shows.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The mark: `"check"` (checkbox) or `"radio"` (single-choice dot).
    #[prop(default)]
    pub indicator: Prop<MenuCheckIndicator>,
}

/// The mark of a checkable menu row, for the same hosts as [`DropdownMenuItemContent`].
#[component]
pub fn DropdownMenuItemIndicator(props: DropdownMenuItemIndicatorProps) -> impl IntoElement {
    check_indicator(props.checked, props.indicator)
}

/// Props of [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    /// Visible command text (also used to derive the default `accessibility_label`).
    pub label: Prop<SharedString>,
    /// Optional muted second line rendered beneath `label`.
    pub description: Prop<Option<SharedString>>,
    /// Optional leading Lucide icon name (muted, or status danger when `destructive`).
    pub icon: Prop<Option<SharedString>>,
    /// Optional custom leading element rendered in place of `icon`.
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing Lucide icon name (e.g. a check indicator).
    pub trailing_icon: Prop<Option<SharedString>>,
    /// Visual tone (`"default"` or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
    /// Disables activation, skips the item during keyboard arrow navigation, and dims the row.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether activating the item closes the enclosing menu (default `true`).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// Optional keyboard shortcut hint rendered at the trailing edge (`⌘K`, `Ctrl+K`).
    pub shortcut: Prop<Option<SharedString>>,
    /// Optional screen-reader name override; defaults to `label` (or `"{label}, {description}"`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Single command row inside a [`DropdownMenu`], [`ContextMenu`], or [`DropdownMenuSub`],
/// styled with [`popup_item`] (`>= 44 pt` iOS / `>= 48 dp` Android / compact desktop) and
/// single-delivery [`MenuItemEvent::Select`].
#[component]
pub fn DropdownMenuItem(props: DropdownMenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let variant = props.variant;
    let is_destructive = move || variant.get() == MenuItemVariant::Destructive;

    plays_icons(nsh_base::menu_item(), move || props.disabled.get())
        .disabled(props.disabled)
        .destructive(is_destructive)
        .close_on_select(props.close_on_select)
        .accessibility_label(move || {
            if let Some(custom) = props.accessibility_label.get().filter(|s| !s.is_empty()) {
                return Some(custom);
            }
            let title = props.label.get();
            match props.description.get() {
                Some(desc) if !desc.is_empty() => {
                    Some(SharedString::from(format!("{title}, {desc}")))
                }
                _ if !title.is_empty() => Some(title),
                _ => None,
            }
        })
        .app_class(move || Some(SharedString::from(menu_item_classes(is_destructive()))))
        .on_select(move |_: &()| cx.emit(MenuItemEvent::Select))
        .child(item_content(
            Some(props.leading),
            Some(props.icon),
            Some(props.trailing_icon),
            Some(props.shortcut),
            is_destructive,
            props.label,
            Some(props.description),
        ))
}

/// Props of [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
    /// Visible option text (also used as the default `accessibility_label`).
    pub label: Prop<SharedString>,
    /// Whether this checkable or radio menu option is currently checked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disables activation and skips the item during keyboard arrow navigation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether activating the item closes the enclosing menu (default `true`).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// Leading indicator style: `"check"` (checkbox) or `"radio"` (single-choice dot).
    #[prop(default)]
    pub indicator: Prop<MenuCheckIndicator>,
    /// Optional keyboard shortcut hint rendered at the trailing edge.
    pub shortcut: Prop<Option<SharedString>>,
    /// Optional screen-reader name override; defaults to `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Checkable or radio menu row with a leading `w-4` indicator column (`check` icon or `size-2`
/// radio dot), WAI-ARIA `menuitemcheckbox` / `menuitemradio` role, and phone touch row height.
#[component]
pub fn DropdownMenuCheckboxItem(
    props: DropdownMenuCheckboxItemProps,
    cx: Scope<MenuItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    let indicator = props.indicator;

    nsh_base::menu_item()
        .checked(move || Some(checked.get()))
        .disabled(props.disabled)
        .close_on_select(props.close_on_select)
        .role(move || {
            (indicator.get() == MenuCheckIndicator::Radio)
                .then_some(AccessibilityRole::MenuItemRadio)
        })
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    let title = props.label.get();
                    (!title.is_empty()).then_some(title)
                })
        })
        .app_class(move || Some(SharedString::from(popup_item())))
        .indicator_class(MENU_INDICATOR_CLASS)
        .indicator(check_indicator(checked, indicator))
        .on_select(move |_: &()| cx.emit(MenuItemEvent::Select))
        .child(item_content(
            None,
            None,
            None,
            Some(props.shortcut),
            || false,
            props.label,
            None,
        ))
}

/// Props of [`DropdownMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuLabelProps {
    /// Section title text.
    pub children: Prop<Children>,
}

/// Non-interactive section heading inside a menu (`role="header"`, never focused).
#[component]
pub fn DropdownMenuLabel(props: DropdownMenuLabelProps) -> impl IntoElement {
    view().app_class("px-2 py-1.5").child(
        text("")
            .role(AccessibilityRole::Header)
            .app_class("text-sm font-medium text-popover-foreground")
            .child(props.children),
    )
}

/// Props of [`DropdownMenuSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSeparatorProps {}

/// Hairline horizontal divider separating groups of menu items.
#[component]
pub fn DropdownMenuSeparator(_props: DropdownMenuSeparatorProps) -> impl IntoElement {
    nsh_base::menu_separator().app_class(MENU_SEPARATOR_CLASS)
}

/// Props of [`DropdownMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuShortcutProps {
    /// Shortcut label text (e.g. `"⌘K"` or `"Ctrl+K"`).
    pub children: Prop<Children>,
}

/// Trailing muted keyboard shortcut hint (`ml-auto text-xs tracking-widest text-muted-foreground`).
#[component]
pub fn DropdownMenuShortcut(props: DropdownMenuShortcutProps) -> impl IntoElement {
    text("")
        .app_class(MENU_SHORTCUT_CLASS)
        .child(props.children)
}

/// Props of [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubProps {
    /// Visible submenu trigger row text and screen-reader name (`role="menuitem"`).
    pub label: Prop<SharedString>,
    /// Optional muted second line rendered beneath `label`.
    pub description: Prop<Option<SharedString>>,
    /// Optional leading Lucide icon name on the submenu row.
    pub icon: Prop<Option<SharedString>>,
    /// Controlled open state for this submenu (`None` for uncontrolled).
    pub open: Prop<Option<bool>>,
    /// Prevents opening this submenu and skips it during arrow navigation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Gap in points between the parent menu and cascading submenu popup (default `4 pt`).
    #[prop(default = Points(MENU_DEFAULT_OFFSET))]
    pub offset: Prop<Points>,
    /// Test ID placed directly on the trigger row (`role="menuitem"`, Windows UIA AutomationId).
    pub trigger_test_id: Prop<Option<SharedString>>,
    /// Optional custom back row when presented as a phone sheet.
    pub back: Prop<Option<Slot>>,
    /// Nested menu items rendered lazily while the submenu is open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuSubEvent {
    /// Fired when the submenu opens or closes, with the triggering [`OpenChangeReason`].
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// Cascading submenu built on `nsh_base::submenu()`: places `trigger_test_id` and accessible
/// `label` directly on the trigger row (`role="menuitem"`, phone `touch_row` height) with a
/// trailing `chevron-right` icon.
#[component]
pub fn DropdownMenuSub(
    props: DropdownMenuSubProps,
    cx: Scope<DropdownMenuSubEvent>,
) -> impl IntoElement {
    provide_foreground(|| SharedString::from("text-muted-foreground"));

    let trigger_tid = props
        .trigger_test_id
        .get_untracked()
        .filter(|id| !id.is_empty());

    let trigger_row = view()
        .when_some(trigger_tid, |v, id| v.test_id(&id))
        .optional_label(move || Some(props.label.get()))
        .app_class(move || Some(SharedString::from(menu_sub_trigger_classes())))
        .child(item_content(
            None,
            Some(props.icon),
            None,
            None,
            || false,
            props.label,
            Some(props.description),
        ))
        .child(icon().name("chevron-right").icon_class("text-muted-foreground"));

    let has_back = props.back.get_untracked().is_some();

    nsh_base::submenu()
        .open(props.open)
        .disabled(props.disabled)
        .offset(props.offset)
        .trigger(trigger_row)
        .when(has_back, |sub| sub.back(props.back.place(|el| el)))
        .on_open_change(move |event: &nsh_base::SubmenuEvent| {
            let nsh_base::SubmenuEvent::OpenChange(next, reason) = *event;
            cx.emit(DropdownMenuSubEvent::OpenChange(next, reason));
        })
        .child(props.children)
}

// ---------------------------------------------------------------------------
// ContextMenu* Rust aliases matching shadcn/ui naming parity
// ---------------------------------------------------------------------------

/// Alias for [`DropdownMenuItem`] inside a [`ContextMenu`].
pub type ContextMenuItem = DropdownMenuItem;
/// Alias for [`DropdownMenuItemElement`] inside a [`ContextMenu`].
pub type ContextMenuItemElement = DropdownMenuItemElement;
/// Alias for [`DropdownMenuItemProps`] inside a [`ContextMenu`].
pub type ContextMenuItemProps = DropdownMenuItemProps;

/// Alias for [`DropdownMenuCheckboxItem`] inside a [`ContextMenu`].
pub type ContextMenuCheckboxItem = DropdownMenuCheckboxItem;
/// Alias for [`DropdownMenuCheckboxItemElement`] inside a [`ContextMenu`].
pub type ContextMenuCheckboxItemElement = DropdownMenuCheckboxItemElement;
/// Alias for [`DropdownMenuCheckboxItemProps`] inside a [`ContextMenu`].
pub type ContextMenuCheckboxItemProps = DropdownMenuCheckboxItemProps;

/// Alias for [`DropdownMenuLabel`] inside a [`ContextMenu`].
pub type ContextMenuLabel = DropdownMenuLabel;
/// Alias for [`DropdownMenuLabelElement`] inside a [`ContextMenu`].
pub type ContextMenuLabelElement = DropdownMenuLabelElement;
/// Alias for [`DropdownMenuLabelProps`] inside a [`ContextMenu`].
pub type ContextMenuLabelProps = DropdownMenuLabelProps;

/// Alias for [`DropdownMenuSeparator`] inside a [`ContextMenu`].
pub type ContextMenuSeparator = DropdownMenuSeparator;
/// Alias for [`DropdownMenuSeparatorElement`] inside a [`ContextMenu`].
pub type ContextMenuSeparatorElement = DropdownMenuSeparatorElement;

/// Alias for [`DropdownMenuShortcut`] inside a [`ContextMenu`].
pub type ContextMenuShortcut = DropdownMenuShortcut;
/// Alias for [`DropdownMenuShortcutElement`] inside a [`ContextMenu`].
pub type ContextMenuShortcutElement = DropdownMenuShortcutElement;
/// Alias for [`DropdownMenuShortcutProps`] inside a [`ContextMenu`].
pub type ContextMenuShortcutProps = DropdownMenuShortcutProps;

/// Alias for [`DropdownMenuSub`] inside a [`ContextMenu`].
pub type ContextMenuSub = DropdownMenuSub;
/// Alias for [`DropdownMenuSubElement`] inside a [`ContextMenu`].
pub type ContextMenuSubElement = DropdownMenuSubElement;
/// Alias for [`DropdownMenuSubProps`] inside a [`ContextMenu`].
pub type ContextMenuSubProps = DropdownMenuSubProps;
/// Alias for [`DropdownMenuSubEvent`] inside a [`ContextMenu`].
pub type ContextMenuSubEvent = DropdownMenuSubEvent;

/// Alias for [`DropdownMenuEvent`] emitted by [`ContextMenu`].
pub type ContextMenuEvent = DropdownMenuEvent;

/// Creates a [`ContextMenuItem`] (alias of [`dropdown_menu_item`]).
pub fn context_menu_item() -> ContextMenuItemElement {
    dropdown_menu_item()
}

/// Creates a [`ContextMenuCheckboxItem`] (alias of [`dropdown_menu_checkbox_item`]).
pub fn context_menu_checkbox_item() -> ContextMenuCheckboxItemElement {
    dropdown_menu_checkbox_item()
}

/// Creates a [`ContextMenuLabel`] (alias of [`dropdown_menu_label`]).
pub fn context_menu_label() -> ContextMenuLabelElement {
    dropdown_menu_label()
}

/// Creates a [`ContextMenuSeparator`] (alias of [`dropdown_menu_separator`]).
pub fn context_menu_separator() -> ContextMenuSeparatorElement {
    dropdown_menu_separator()
}

/// Creates a [`ContextMenuShortcut`] (alias of [`dropdown_menu_shortcut`]).
pub fn context_menu_shortcut() -> ContextMenuShortcutElement {
    dropdown_menu_shortcut()
}

/// Creates a [`ContextMenuSub`] (alias of [`dropdown_menu_sub`]).
pub fn context_menu_sub() -> ContextMenuSubElement {
    dropdown_menu_sub()
}

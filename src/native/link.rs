//! Native Rust `Link` built on `nsh_base::link()`: styled text that goes somewhere, after
//! gpui-kit's link (the theme's brand text color, underlined under the pointer), with a `muted`
//! variant and an optional external-link glyph. `nsh-base` keeps the behavior: the link role,
//! Return and Space, opening `href`, the hint with the destination.

pub use nsh_base::LinkOpenWith;
use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::native::wrap_string_child;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};
use crate::runtime::control_defaults;

/// Visual tone of a [`Link`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum LinkVariant {
    /// The theme's brand text color (`brand-text`, 4.5:1 on the background).
    #[default]
    Default,
    /// Muted words that turn to the foreground under the pointer (a footer's, a breadcrumb's).
    Muted,
}

impl LinkVariant {
    /// Returns the canonical variant name (`"default"` or `"muted"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
        }
    }
}

/// Classes of a link: its tone, an underline under the pointer (always, with `underline`), a
/// focus ring, dimmed while disabled.
pub fn link_classes(variant: LinkVariant, underline: bool) -> String {
    cn(&[
        "flex-row items-center gap-1 self-start rounded-sm text-sm font-medium underline-offset-4",
        match variant {
            LinkVariant::Default => control_defaults().status_text().accent,
            LinkVariant::Muted => "text-muted-foreground hover:text-foreground",
        },
        if underline {
            "underline"
        } else {
            "hover:underline"
        },
        "disabled:opacity-50 disabled:no-underline",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Props of [`Link`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LinkProps {
    /// Where it goes: a URL (opened by the system) or a path of the app's (only reported).
    pub href: Prop<Option<SharedString>>,
    /// What the destination is called, shown above it in the hint over the link.
    pub title: Prop<Option<SharedString>>,
    /// `system` (default: a URL opens outside the app) or `app` (only `on_open` opens it).
    #[prop(default)]
    pub open_with: Prop<LinkOpenWith>,
    /// `default` (the brand text color) or `muted`.
    #[prop(default)]
    pub variant: Prop<LinkVariant>,
    /// Underlined at rest too, not only under the pointer (a link in running text).
    #[prop(default)]
    pub underline: Prop<bool>,
    /// Ends with Lucide's `external-link` glyph: it leaves the app.
    #[prop(default)]
    pub external: Prop<bool>,
    /// No presses and no focus; dims the link.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers say when the words are not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The words (and any icon).
    pub children: Prop<Children>,
}

/// Events emitted by [`Link`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkEvent {
    /// The link opens its `href` (before `press`).
    #[args(href)]
    Open(SharedString),
    /// The link was pressed.
    Press,
}

/// A text link: `nsh-base`'s link (role, keys, opening `href`, the destination's hint) in the
/// brand text color or muted, underlined under the pointer, optionally marked external.
#[component]
pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
    let (variant, underline, external) = (props.variant, props.underline, props.external);
    nsh_base::link()
        .href(props.href)
        .title(props.title)
        .open_with(props.open_with)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(move || {
            Some(SharedString::from(link_classes(
                variant.get(),
                underline.get(),
            )))
        })
        .on_open(move |href: &SharedString| cx.emit(LinkEvent::Open(href.clone())))
        .on_press(move |_: &()| cx.emit(LinkEvent::Press))
        .children_each(props.children, wrap_string_child)
        .child(when(
            move || external.get(),
            || {
                icon()
                    .name("external-link")
                    .size(12.0)
                    .icon_class(Some(SharedString::from("text-current")))
            },
        ))
}

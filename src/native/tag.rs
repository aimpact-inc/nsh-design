//! Native Rust `Tag`: a small labelled chip, after gpui-kit's tag (a 24 pt box with a 6 pt
//! radius, a tinted fill and a border in its tone), with an optional leading icon and close
//! button. Unlike [`crate::native::Badge`] (a 20 pt pill with no border, a status), a tag is a
//! value the user picked or can remove (a filter, a keyword, a recipient).

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::native::wrap_string_child;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};
use crate::runtime::control_defaults;

/// Visual tone of a [`Tag`] (Badge's palette, as tinted chips).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TagVariant {
    /// A `primary` tint.
    #[default]
    Default,
    /// The `secondary` fill.
    Secondary,
    /// A border only.
    Outline,
    /// A `success` tint, its words in the success text step.
    Success,
    /// A `warning` tint, its words in the warning text step.
    Warning,
    /// A `destructive` tint, its words in the danger text step.
    Danger,
    /// An `info` tint, its words in the info text step.
    Info,
}

impl TagVariant {
    /// Every variant, in order.
    pub const ALL: [Self; 7] = [
        Self::Default,
        Self::Secondary,
        Self::Outline,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
    ];

    /// Returns the canonical variant name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Outline => "outline",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Classes of a tag's box: 24 pt high, a 6 pt radius, a border and a tint in its tone, `text-xs`
/// words in the tone's text color (which its icon and close glyph take too).
pub fn tag_classes(variant: TagVariant) -> String {
    let status = control_defaults().status_text();
    let tone = match variant {
        TagVariant::Default => "border-primary/20 bg-primary/10 text-primary",
        TagVariant::Secondary => "border-transparent bg-secondary text-secondary-foreground",
        TagVariant::Outline => "border-border bg-transparent text-foreground",
        TagVariant::Success => "border-success/30 bg-success/10",
        TagVariant::Warning => "border-warning/30 bg-warning/10",
        TagVariant::Danger => "border-destructive/30 bg-destructive/10",
        TagVariant::Info => "border-info/30 bg-info/10",
    };
    let words = match variant {
        TagVariant::Success => status.success,
        TagVariant::Warning => status.warning,
        TagVariant::Danger => status.danger,
        TagVariant::Info => status.info,
        _ => "",
    };
    cn(&[
        "h-6 shrink-0 flex-row items-center gap-1 self-start rounded-md border px-2",
        "text-xs font-medium leading-none",
        tone,
        words,
    ])
}

/// Classes of the close button: a 16 pt target at the tag's end, the current color, brighter
/// under the pointer.
pub fn tag_close_classes() -> String {
    cn(&[
        "-mr-1 size-4 items-center justify-center rounded-sm opacity-70 hover:opacity-100 hover:bg-foreground/10",
        "disabled:pointer-events-none",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    /// Visual tone (`default`, `secondary`, `outline`, `success`, `warning`, `danger`, `info`).
    #[prop(default)]
    pub variant: Prop<TagVariant>,
    /// A Lucide icon name drawn at 12 pt before the words.
    pub icon: Prop<Option<SharedString>>,
    /// Shows a close button after the words that emits `close`.
    #[prop(default)]
    pub closable: Prop<bool>,
    /// What screen readers say for the close button (default "Remove").
    pub close_label: Prop<Option<SharedString>>,
    /// Test ID of the close button.
    pub close_test_id: Prop<Option<SharedString>>,
    /// The close button takes no press; dims the tag.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The words.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tag`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    /// The close button was pressed.
    Close,
}

/// A small labelled chip in a tone: its words, an optional icon before them and an optional
/// close button after them.
#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let (variant, glyph, disabled) = (props.variant, props.icon, props.disabled);
    let (close_label, close_id) = (props.close_label, props.close_test_id);
    view()
        .app_class(move || {
            Some(SharedString::from(cn(&[
                &tag_classes(variant.get()),
                if disabled.get() { "opacity-50" } else { "" },
            ])))
        })
        .child(when(
            move || glyph.get().is_some_and(|name| !name.is_empty()),
            move || {
                icon()
                    .name(move || glyph.get().unwrap_or_default())
                    .size(12.0)
                    .icon_class(Some(SharedString::from("text-current")))
            },
        ))
        .children_each(props.children, wrap_string_child)
        .child(when(
            move || props.closable.get(),
            move || {
                nsh_base::button()
                    .when_some(close_id.get_untracked(), |b, id| b.test_id(&id))
                    .accessibility_label(move || {
                        Some(
                            close_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Remove")),
                        )
                    })
                    .disabled(disabled)
                    .app_class(tag_close_classes())
                    .on_press(move |_: &()| cx.emit(TagEvent::Close))
                    .child(
                        icon()
                            .name("x")
                            .size(12.0)
                            .icon_class(Some(SharedString::from("text-current"))),
                    )
            },
        ))
}

//! Native Rust `Badge` and `StatusIcon` components.

use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::native::icon::icon;
use crate::recipes::{
    BadgeVariant, StatusTone, badge_box, badge_icon_foreground, badge_text, badge_underlay_box,
    status_icon_classes, status_icon_name,
};
use crate::runtime::{active_destructive_text, control_defaults};

/// Props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Visual tone (`default`, `secondary`, `destructive`, `outline`, `ghost`, `success`,
    /// `warning`, `danger`, `info`).
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Optional screen-reader label read instead of the badge text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Adds an opaque `bg-card` pill underlay (`<id>-underlay`) so the badge maintains contrast
    /// over arbitrary pictures or canvas scenes.
    #[prop(default)]
    pub over_picture: Prop<bool>,
    /// Test ID applied to the inner badge pill (and `<id>-underlay` on the outer underlay when
    /// `over_picture` is true).
    pub badge_test_id: Prop<Option<SharedString>>,
    /// Text, optionally led by an [`crate::native::Icon`] (sized `size-3` via `ForegroundCtx`).
    pub children: Prop<Children>,
}

/// Small accessible status pill supporting all 9 variants, reactive foreground inheritance, and an
/// optional opaque `over_picture` underlay.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let variant = props.variant;
    provide_foreground(move || {
        let defaults = control_defaults();
        let dest_fg = active_destructive_text();
        SharedString::from(badge_icon_foreground(variant.get(), &defaults, &dest_fg))
    });

    let pill = |tid: Option<SharedString>| {
        view()
            .when_some(tid, |v, id| v.test_id(&id))
            .accessible(true)
            .optional_label(props.accessibility_label)
            .app_class(move || Some(SharedString::from(badge_box(variant.get()))))
            .children_each(props.children, move |child, _| {
                if child.is_text() {
                    text("")
                        .app_class(move || {
                            let defaults = control_defaults();
                            let dest_fg = active_destructive_text();
                            Some(SharedString::from(badge_text(
                                variant.get(),
                                &defaults,
                                &dest_fg,
                            )))
                        })
                        .child(child)
                        .into_element()
                } else {
                    child.into_element()
                }
            })
    };

    let tid = props.badge_test_id.get_untracked();
    if !props.over_picture.get_untracked() {
        pill(tid).into_element()
    } else {
        let underlay_id = tid.as_ref().map(|id| format!("{id}-underlay"));
        view()
            .when_some(underlay_id, |v, id| v.test_id(&id))
            .app_class(badge_underlay_box())
            .child(pill(tid))
            .into_element()
    }
}

/// Props of [`StatusIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusIconProps {
    /// Semantic status tone (`success`, `warning`, `destructive`, `info`, `accent`, `muted`,
    /// `unknown`).
    pub tone: Prop<StatusTone>,
    /// Optional screen-reader label; decorative when omitted.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Status glyph (`size-3.5`) rendered in its tone's 4.5:1 status text token.
#[component]
pub fn StatusIcon(props: StatusIconProps) -> impl IntoElement {
    let tone = props.tone;
    view().app_class("shrink-0").child(
        icon()
            .name(move || SharedString::from(status_icon_name(tone.get())))
            .icon_class(move || {
                Some(SharedString::from(status_icon_classes(
                    tone.get(),
                    &control_defaults(),
                )))
            })
            .accessibility_label(props.accessibility_label),
    )
}

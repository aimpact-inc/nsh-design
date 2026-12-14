//! Native Rust `Avatar` component built on `nsh_base::avatar()`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

pub use nsh_base::AvatarStatus;

use crate::recipes::{AVATAR_IMAGE_CLASS, AvatarSize, avatar_box, avatar_fallback_classes};

/// Props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// Person's name; supplies both the fallback initials and the default accessibility label.
    pub name: Prop<SharedString>,
    /// Optional image source (URL, `asset:/`, `data:`, or `ImageAsset`). Shows initials while
    /// loading (after `fallback_delay`), on load error, or when omitted.
    pub src: Prop<Option<ImageSrc>>,
    /// Milliseconds to wait before showing fallback initials while `src` loads (`f64::INFINITY`
    /// skips the flash for bundled assets).
    #[prop(default)]
    pub fallback_delay: Prop<f64>,
    /// `md` (`size-8`) by default; `xs` (`size-5`) scales the box and initials down for compact
    /// rows.
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    /// Optional screen-reader label overriding `name`. An empty string marks the avatar decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom fallback slot rendered in place of initials (pure-Rust extension).
    pub fallback: Prop<Option<Slot>>,
    /// Optional overlay badges or presence dots rendered over the avatar (pure-Rust extension).
    pub children: Prop<Children>,
}

/// Events emitted by [`Avatar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarEvent {
    /// Image loading state changed (`idle`, `loading`, `loaded`, `error`).
    #[args(status)]
    StatusChange(AvatarStatus),
}

/// Rounded avatar on `nsh_base::avatar()` with `bg-muted` initials fallback and `xs`/`md` scales.
#[component]
pub fn Avatar(props: AvatarProps, cx: Scope<AvatarEvent>) -> impl IntoElement {
    let size = props.size;
    nsh_base::avatar()
        .name(move || Some(props.name.get()))
        .src(props.src)
        .fallback_delay(props.fallback_delay)
        .accessibility_label(props.accessibility_label)
        .app_class(move || Some(SharedString::from(avatar_box(size.get()))))
        .fallback_class(move || Some(SharedString::from(avatar_fallback_classes(size.get()))))
        .image_class(AVATAR_IMAGE_CLASS)
        .when(props.fallback.get_untracked().is_some(), |a| {
            a.fallback(props.fallback.place(|content| content))
        })
        .on_status_change(move |status: &AvatarStatus| {
            cx.emit(AvatarEvent::StatusChange(*status));
        })
        .child(props.children)
}

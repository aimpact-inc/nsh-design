//! Native Rust `Kbd` keycap component.

use nsh_core::prelude::*;

use crate::recipes::{kbd_box, kbd_text};

/// Props of [`Kbd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    /// Key or shortcut text (e.g. `"⌘K"`, `"Ctrl+Shift+K"`).
    pub children: Prop<Children>,
}

/// Keyboard key or shortcut rendered in a compact muted keycap.
#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    view()
        .app_class(kbd_box())
        .child(text("").app_class(kbd_text()).child(props.children))
}

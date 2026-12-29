//! Native Rust `CopyButton`: an icon button that puts a value on the clipboard, after gpui-kit's
//! clipboard button (a `copy` glyph that turns into a `check` for a moment), on NSH Design's
//! [`crate::native::IconButton`] (its 44 pt or 36 pt target and its tooltip).

use std::time::Duration;

use nsh_core::prelude::*;

use crate::native::button::icon_button;

/// How long the check shows after a copy.
pub const COPY_BUTTON_COPIED_FOR: Duration = Duration::from_secs(2);

/// The glyph of a [`CopyButton`]: `check` while it shows that it copied, else `copy`.
pub const fn copy_button_icon(copied: bool) -> &'static str {
    if copied { "check" } else { "copy" }
}

/// Props of [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CopyButtonProps {
    /// The text a press puts on the clipboard.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers and the tooltip say before a copy (default "Copy").
    pub label: Prop<Option<SharedString>>,
    /// What they say while the check shows (default "Copied").
    pub copied_label: Prop<Option<SharedString>>,
    /// Takes no press.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A 36 pt target instead of 44 pt.
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Glyph size in points (default 16).
    pub size: Prop<Option<f32>>,
    /// Draws the glyph in the secondary foreground, as [`super::IconButton`]'s `quiet` does.
    #[prop(default)]
    pub quiet: Prop<bool>,
}

/// Events emitted by [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyButtonEvent {
    /// The value was put on the clipboard: the value.
    #[args(value)]
    Copy(SharedString),
}

/// An icon button that copies `value` to the clipboard and shows a check, labelled "Copied",
/// for two seconds (the change is a swap of glyphs, no motion, so it reads the same with reduced
/// motion); screen readers hear "Copied" when it copies.
#[component]
pub fn CopyButton(props: CopyButtonProps, cx: Scope<CopyButtonEvent>) -> impl IntoElement {
    let (label, copied_label, value) = (props.label, props.copied_label, props.value);
    let copied = signal(false);
    let reset = stored(None::<Spawned<()>>);
    let said = move || {
        if copied.get() {
            copied_label
                .get()
                .unwrap_or_else(|| SharedString::from("Copied"))
        } else {
            label.get().unwrap_or_else(|| SharedString::from("Copy"))
        }
    };
    icon_button()
        .icon(move || SharedString::from(copy_button_icon(copied.get())))
        .label(said)
        .disabled(props.disabled)
        .compact(props.compact)
        .quiet(props.quiet)
        .size(move || Some(props.size.get().unwrap_or(16.0)))
        .on_press(move || {
            let text = value.get_untracked();
            drop(set_clipboard_text(text.to_string()));
            copied.set(true);
            announce_for_accessibility(
                copied_label
                    .get_untracked()
                    .unwrap_or_else(|| SharedString::from("Copied"))
                    .to_string(),
            );
            if let Some(task) = reset.replace(None) {
                task.cancel();
            }
            reset.replace(Some(set_timeout(COPY_BUTTON_COPIED_FOR, move || {
                copied.set(false)
            })));
            cx.emit(CopyButtonEvent::Copy(text));
        })
}

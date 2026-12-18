//! Native Rust `ConfirmDialog` (TSX: `AlertDialog`): shadcn/ui's AlertDialog over the kit's
//! [`crate::native::Dialog`] (`nsh_base::dialog()` underneath), after gpui-kit's look: the dialog's
//! panel without its `✕`, a title, a description and a footer with Cancel and one action
//! (`default` or `destructive`). The backdrop does not close it, Escape cancels, and the focus
//! goes to Cancel when it opens.
//!
//! (`AlertDialog` itself is `nsh_base`'s imperative platform alert, re-exported with
//! [`crate::native::show_alert_dialog`].)

use nsh_core::prelude::*;

use crate::native::button::button;
use crate::native::dialog::{
    dialog, dialog_description, dialog_footer, dialog_header, dialog_title,
};
use crate::native::modal::InitialFocus;
use crate::recipes::{ButtonVariant, ModalRole};

/// What a [`ConfirmDialog`]'s action does, and so how its button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ConfirmDialogVariant {
    /// A regular action: the primary button.
    #[default]
    Default,
    /// The action destroys or deletes something: the destructive button.
    Destructive,
}

impl ConfirmDialogVariant {
    pub const ALL: [Self; 2] = [Self::Default, Self::Destructive];

    /// The [`ButtonVariant`] of the action button.
    pub const fn button_variant(self) -> ButtonVariant {
        match self {
            Self::Default => ButtonVariant::Default,
            Self::Destructive => ButtonVariant::Destructive,
        }
    }
}

/// Props of [`ConfirmDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConfirmDialogProps {
    /// Whether it shows (controlled: set it from `on_open_change`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// The question, in the title (also what screen readers call the dialog).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What happens if the user goes on, under the title.
    pub description: Prop<Option<SharedString>>,
    /// The cancel button's label (default "Cancel").
    pub cancel_label: Prop<Option<SharedString>>,
    /// The action button's label (default "Continue").
    pub action_label: Prop<Option<SharedString>>,
    /// How the action button looks: `default` or `destructive`.
    #[prop(default)]
    pub action_variant: Prop<ConfirmDialogVariant>,
    /// Test ID of the presented dialog (with `<id>-cancel` and `<id>-action` on its buttons and
    /// `<id>-backdrop` on its scrim).
    pub dialog_test_id: Prop<Option<SharedString>>,
    /// Classes appended to the panel (`max-w-lg p-6` by default).
    pub panel_class: Prop<Option<SharedString>>,
    /// More content between the description and the buttons, mounted while it shows.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`ConfirmDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConfirmDialogEvent {
    /// The action was pressed (before `OpenChange(false)`).
    Action,
    /// Cancel was pressed or Escape cancelled (before `OpenChange(false)`).
    Cancel,
    /// The dialog asks to close: always `false`, after `Action` or `Cancel`.
    #[args(open)]
    OpenChange(bool),
}

/// A modal question before something happens (deleting, leaving with unsaved edits): its title,
/// description, Cancel and the action; `role="alertdialog"`, no `✕`, a press on the backdrop
/// does nothing, Escape cancels, and the focus starts on Cancel.
#[component]
pub fn ConfirmDialog(props: ConfirmDialogProps, cx: Scope<ConfirmDialogEvent>) -> impl IntoElement {
    let cancel_ref = element_ref();
    let test_id = props.dialog_test_id;
    let part_id = move |part: &str| {
        test_id
            .get_untracked()
            .filter(|id| !id.is_empty())
            .map(|id| format!("{id}-{part}"))
    };
    let cancel = move || {
        cx.emit(ConfirmDialogEvent::Cancel);
        cx.emit(ConfirmDialogEvent::OpenChange(false));
    };
    let title = props.title;
    let description = props.description;
    let cancel_label = props.cancel_label;
    let action_label = props.action_label;
    let action_variant = props.action_variant;

    dialog()
        .open(props.open)
        .role(ModalRole::AlertDialog)
        .show_close_button(false)
        .close_on_backdrop_press(false)
        .dialog_test_id(test_id)
        .panel_class(props.panel_class)
        .accessibility_label(move || Some(title.get()))
        .accessibility_description(move || description.get())
        .initial_focus(InitialFocus::Ref(cancel_ref))
        .on_open_change(move |open: &bool| {
            if !*open {
                cancel();
            }
        })
        .child(
            dialog_header()
                .child(dialog_title().text(move || Some(title.get())))
                .child(when(
                    move || description.with(|d| d.as_ref().is_some_and(|d| !d.is_empty())),
                    move || dialog_description().text(move || description.get()),
                )),
        )
        .child(props.children)
        .child(
            dialog_footer()
                .child(
                    button()
                        .when_some(part_id("cancel"), |b, id| b.test_id(&id))
                        .element_ref(&cancel_ref)
                        .variant(ButtonVariant::Outline)
                        .on_press(move |_: &()| cancel())
                        .child(text(move || {
                            cancel_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Cancel"))
                        })),
                )
                .child(
                    button()
                        .when_some(part_id("action"), |b, id| b.test_id(&id))
                        .variant(move || action_variant.get().button_variant())
                        .on_press(move |_: &()| {
                            cx.emit(ConfirmDialogEvent::Action);
                            cx.emit(ConfirmDialogEvent::OpenChange(false));
                        })
                        .child(text(move || {
                            action_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Continue"))
                        })),
                ),
        )
}

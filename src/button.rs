//! Native `Button` component on `nsh_base::Button` (Phase 2.1 stub; Track C
//! full implementation owned by `@genui-p0`).

use nsh_core::{AccessibilityRole, EdgeInsets, prelude::*};

/// Button visual variant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// Primary filled action.
    #[default]
    Default,
    /// Destructive filled action.
    Destructive,
    /// Hairline bordered action.
    Outline,
    /// Secondary filled action.
    Secondary,
    /// Borderless hover-tinted action.
    Ghost,
    /// Underlined text link action.
    Link,
    /// Transparent hit area over imagery with two-tone hover ring.
    Overlay,
    /// Pill floating surface with native glass, backdrop blur, or solid fallback.
    Floating,
}

/// Button size scale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    /// 36 pt height.
    #[default]
    Default,
    /// 24 pt compact height.
    Xs,
    /// 32 pt small height.
    Sm,
    /// 40 pt large height.
    Lg,
    /// 36 pt square icon button.
    Icon,
    /// 24 pt square icon button.
    #[prop(rename = "icon-xs")]
    IconXs,
    /// 32 pt square icon button.
    #[prop(rename = "icon-sm")]
    IconSm,
    /// 40 pt square icon button.
    #[prop(rename = "icon-lg")]
    IconLg,
}

/// Props for [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual variant.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Size scale.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Disables presses and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows a leading `Spinner` and marks the button busy and disabled.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Marks the button as currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// ARIA expanded state for disclosures and popups.
    pub expanded: Prop<Option<bool>>,
    /// ARIA haspopup state.
    #[prop(default)]
    pub has_popup: Prop<bool>,
    /// Accessibility role (`"button"` or `"link"`).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Accessible name (required for icon-only buttons).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessible hint describing activation behavior.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Optional explicit press hit slop overriding platform defaults.
    pub hit_slop: Prop<Option<EdgeInsets>>,
    /// Optional backdrop decoration slot mounted first inside the button
    /// (used by `nsh-design/liquid` floating lens without coupling the core kit).
    pub backdrop: Prop<Option<Slot>>,
    /// When true on an unselected `floating` button, switches the box to lens finish.
    #[prop(default)]
    pub lens_active: Prop<bool>,
    /// Button label, icon, or mixed content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Triggered when the button is pressed.
    Press,
}

/// Styled button built on `nsh_base::Button`.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    nsh_base::button()
        .disabled(move || props.disabled.get() || props.loading.get())
        .busy(props.loading)
        .selected(props.selected)
        .expanded(props.expanded)
        .has_popup(props.has_popup)
        .role(props.role)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .on_press(move |_: &()| cx.emit(ButtonEvent::Press))
        .child(props.children)
}

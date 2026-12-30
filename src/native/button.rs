//! Native Rust `Button` and `IconButton` components built on `nsh_base::button()`.

use nsh_core::prelude::*;

use crate::material::{GlassMaterial, current_floating_surface, current_glass_material};
use crate::native::foreground::provide_foreground;
use crate::native::icon_motion::plays_icons;
use crate::native::icon::icon;
use crate::native::spinner::spinner;
use crate::recipes::{
    ButtonFinish, ButtonSize, ButtonVariant, MOTION_POPUP, MOTION_POPUP_HIDDEN, button_box,
    button_foreground, button_text_for_finish, cn, icon_button_box,
};
use crate::runtime::{
    active_color_class, active_destructive_text, active_tokens, control_defaults,
};
use crate::tokens::ColorProperty;
use crate::touch::current_button_hit_slop;

/// Props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual variant (`default`, `destructive`, `outline`, `secondary`, `ghost`, `link`,
    /// `overlay`, `floating`).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Size scale (`default`, `xs`, `sm`, `lg`, `icon`, `icon-xs`, `icon-sm`, `icon-lg`).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Disables presses, press feedback, and keyboard activation (`disabled:` styles apply).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Prepends a [`crate::native::Spinner`], sets `busy`, and disables presses while active.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Screen-reader label for the loading spinner when `loading` is true (defaults to
    /// `ui_strings().loading`).
    pub loading_label: Prop<Option<SharedString>>,
    /// Selected state (`selected:` styles and screen-reader selected state).
    #[prop(default)]
    pub selected: Prop<bool>,
    /// ARIA expanded state (`Some(true)` / `Some(false)` for disclosures/popups).
    pub expanded: Prop<Option<bool>>,
    /// Indicates that pressing opens a popup (`aria-haspopup`).
    #[prop(default)]
    pub has_popup: Prop<bool>,
    /// Accessibility role (`button` by default, or `link`).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Screen-reader name (required for icon-only buttons).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessibility hint describing the result of activating the button.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Press hit-slop override in points. Defaults to `4 pt` on non-desktop platforms except for
    /// `variant = "overlay"`, which uses exact bounds (`None`).
    pub hit_slop: Prop<Option<f32>>,
    /// Set `true` while an opt-in floating refraction lens (`nsh-design/liquid`) is actively
    /// rendering so the button switches from its platform surface to the transparent lens finish.
    #[prop(default)]
    pub refraction_active: Prop<bool>,
    /// Optional backdrop/decoration slot rendered behind the button's label (used by the thin TSX
    /// adapter for opt-in `nsh-design/liquid` `<Lens />` without importing `Shader` in default
    /// builds).
    pub backdrop: Prop<Option<Slot>>,
    /// Label text, an [`crate::native::Icon`], or both.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// The button was pressed (never emitted when `disabled` or `loading`).
    Press,
    /// A press went down on the button.
    PressDown,
    /// A press ended (released, moved away, or cancelled).
    PressUp,
}

fn edge_insets_from_opt(slop: Option<f32>) -> EdgeInsets {
    match slop.filter(|v| v.is_finite() && *v > 0.0) {
        Some(v) => EdgeInsets::all(px(v)),
        None => EdgeInsets::default(),
    }
}

/// Action button built on `nsh_base::button()` with all 8 variants, 8 sizes, loading spinner,
/// phone hit-slop policy (`4 pt` default, exact bounds for `overlay`), reactive `ForegroundCtx`,
/// and native floating glass tint.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let size = props.size;
    let selected = props.selected;
    let refraction_active = props.refraction_active;

    let effective_finish =
        move || ButtonFinish::for_button(variant.get(), refraction_active.get() && !selected.get());

    provide_foreground(move || {
        let material = current_glass_material();
        let glass_fg =
            active_color_class(ColorProperty::Text, "glass-foreground", "text-card-foreground");
        let dest_fg = active_destructive_text();
        SharedString::from(button_foreground(
            effective_finish(),
            selected.get(),
            material,
            &glass_fg,
            &dest_fg,
        ))
    });

    plays_icons(nsh_base::button(), move || props.disabled.get())
        .disabled(move || props.disabled.get() || props.loading.get())
        .busy(props.loading)
        .selected(props.selected)
        .expanded(props.expanded)
        .has_popup(props.has_popup)
        .role(props.role)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .hit_slop(move || {
            let effective = props
                .hit_slop
                .get()
                .or_else(|| current_button_hit_slop(variant.get()));
            edge_insets_from_opt(effective)
        })
        .glass_tint_color(move || {
            if variant.get() == ButtonVariant::Floating
                && !refraction_active.get()
                && current_glass_material() == GlassMaterial::Native
            {
                active_tokens().and_then(|t| t.color("glass-native-tint"))
            } else {
                None
            }
        })
        .app_class(move || {
            let defaults = control_defaults();
            let floating = current_floating_surface();
            let material = current_glass_material();
            let glass_fg = active_color_class(
                ColorProperty::Text,
                "glass-foreground",
                "text-card-foreground",
            );
            let dest_fg = active_destructive_text();
            Some(SharedString::from(cn(&[
                &button_box(effective_finish(), size.get(), &defaults, &floating),
                &button_text_for_finish(
                    effective_finish(),
                    size.get(),
                    selected.get(),
                    material,
                    &glass_fg,
                    &dest_fg,
                ),
            ])))
        })
        .on_press(move |_: &()| cx.emit(ButtonEvent::Press))
        .on_press_down(move |_: &()| cx.emit(ButtonEvent::PressDown))
        .on_press_up(move |_: &()| cx.emit(ButtonEvent::PressUp))
        // Wrap the slot in a view so `nsh_base::button()` never sees a `componentSlot` node
        // directly (which would warn `the component has no slot 'backdrop'` and detach it).
        .child(when(
            move || props.backdrop.get().is_some(),
            move || {
                view()
                    .app_class("absolute inset-0 pointer-events-none")
                    .accessibility_elements_hidden(true)
                    .child(props.backdrop.place(|layer| layer))
            },
        ))
        .child(when(move || props.loading.get(), move || {
            spinner().accessibility_label(props.loading_label)
        }))
        .child(props.children)
}

/// Props of [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// Lucide icon name from the bundled catalog.
    pub icon: Prop<SharedString>,
    /// Accessible name and tooltip content for the icon-only button.
    pub label: Prop<SharedString>,
    /// Highlighted active/selected state.
    #[prop(default)]
    pub active: Prop<bool>,
    /// Disables presses and keyboard activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// ARIA expanded state when controlling a disclosure or popup.
    pub expanded: Prop<Option<bool>>,
    /// Optional keyboard shortcut shown inside the tooltip.
    pub shortcut: Prop<Option<SharedString>>,
    /// Glyph size in points (defaults to `18`). The press target remains `44 pt` (`36 pt` when
    /// `compact`).
    pub size: Prop<Option<f32>>,
    /// Uses a compact `36 pt` (`size-9`) target instead of `44 pt` (`size-11`).
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Draws the glyph in the secondary foreground, and in the foreground while `active`, for
    /// buttons that stand beside the content rather than in it.
    #[prop(default)]
    pub quiet: Prop<bool>,
}

/// Events emitted by [`IconButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// The icon button was pressed.
    Press,
}

/// Accessible icon-only button (`44 pt` or `36 pt` compact target) with an attached inverted
/// tooltip showing `label` and optional `shortcut`.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    let tip = nsh_base::tooltip()
        .placement(Placement::Top)
        .offset(px(4.0))
        .app_class(cn(&[
            "flex-row items-center gap-3 rounded-md bg-foreground px-3 py-1.5",
            MOTION_POPUP,
        ]))
        .starting_class(MOTION_POPUP_HIDDEN)
        .ending_class(MOTION_POPUP_HIDDEN)
        .child(text(props.label).app_class("text-xs text-background"))
        .child(when(
            move || props.shortcut.get().is_some_and(|s| !s.is_empty()),
            move || {
                text(move || props.shortcut.get().unwrap_or_default())
                    .app_class("font-mono text-xs text-background")
            },
        ));

    plays_icons(nsh_base::button(), move || props.disabled.get())
        .accessibility_label(move || Some(props.label.get()))
        .disabled(props.disabled)
        .expanded(props.expanded)
        .selected(props.active)
        .app_class(move || Some(SharedString::from(icon_button_box(props.compact.get()))))
        .tooltip(tip)
        .on_press(move |_: &()| cx.emit(IconButtonEvent::Press))
        .child(
            icon()
                .name(props.icon)
                .size(move || Some(props.size.get().unwrap_or(18.0)))
                .icon_class(move || {
                    Some(SharedString::from(
                        match (props.active.get(), props.quiet.get()) {
                            (true, false) => "text-primary",
                            (false, true) => "text-muted-foreground",
                            _ => "text-foreground",
                        },
                    ))
                }),
        )
}

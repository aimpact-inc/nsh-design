//! Native Rust `Switch` component built on `nsh_base::switch()`.

use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::recipes::{FOCUS_RING, MOTION_COLOR, MOTION_THUMB, cn};
use crate::runtime::active_color_class;
use crate::tokens::ColorProperty;

/// Hit slop (in points) added around [`SwitchSize::Lg`] rails.
pub const SWITCH_LG_HIT_SLOP: f32 = 8.0;

/// Rail dimensions and touch-slop preset of [`Switch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SwitchSize {
    /// Standard 32 × 18 pt switch rail.
    #[default]
    Default,
    /// Roomier 44 × 24 pt switch rail with `8 pt` hit slop and `switch-thumb` token fill.
    Lg,
}

impl SwitchSize {
    /// Returns the canonical kebab-case size string (`"default"` or `"lg"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Computes the outer container Tailwind classes for [`Switch`].
pub fn switch_box_classes() -> String {
    cn(&[
        "flex-row items-center gap-2 rounded-full disabled:opacity-50",
        FOCUS_RING,
    ])
}

/// Computes the rail/track Tailwind classes for [`Switch`] at `size`.
pub fn switch_track_classes(size: SwitchSize) -> String {
    let rail = match size {
        SwitchSize::Lg => "h-6 w-11 flex-row items-center rounded-full bg-muted-foreground p-1",
        SwitchSize::Default => {
            "h-[18px] w-8 flex-row items-center rounded-full border border-transparent bg-input shadow-xs dark:bg-input/80"
        }
    };
    cn(&[rail, "checked:bg-primary dark:checked:bg-primary", MOTION_COLOR])
}

/// Computes the sliding thumb Tailwind classes for [`Switch`] at `size`, using `switch_thumb_bg`
/// (resolved from the `switch-thumb` token, fallback `"bg-white"`) for [`SwitchSize::Lg`].
pub fn switch_thumb_classes(size: SwitchSize, switch_thumb_bg: &str) -> String {
    match size {
        SwitchSize::Lg => cn(&[
            "size-4 rounded-full checked:translate-x-5",
            switch_thumb_bg,
            MOTION_THUMB,
        ]),
        SwitchSize::Default => cn(&[
            "size-4 rounded-full bg-background dark:bg-foreground checked:translate-x-3.5 checked:bg-primary-foreground dark:checked:bg-primary-foreground",
            MOTION_THUMB,
        ]),
    }
}

/// Returns the default [`EdgeInsets`] hit slop for [`Switch`] at `size`.
pub fn switch_hit_slop(size: SwitchSize) -> EdgeInsets {
    match size {
        SwitchSize::Lg => EdgeInsets::all(px(SWITCH_LG_HIT_SLOP)),
        SwitchSize::Default => EdgeInsets::default(),
    }
}

/// Composable typed Rust switch recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SwitchStyle {
    /// Rail dimensions and touch-slop preset (`Default` 32×18 pt or `Lg` 44×24 pt with 8 pt slop).
    pub size: SwitchSize,
}

/// Starts a typed [`SwitchStyle`] recipe builder.
pub const fn switch_style() -> SwitchStyle {
    SwitchStyle {
        size: SwitchSize::Default,
    }
}

impl SwitchStyle {
    /// Sets the rail size preset (`SwitchSize::Default` or `SwitchSize::Lg`).
    pub const fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Resolves the outer container classes (`switch_box_classes`).
    pub fn box_class(self) -> String {
        switch_box_classes()
    }

    /// Resolves the rail/track classes (`switch_track_classes`).
    pub fn track_class(self) -> String {
        switch_track_classes(self.size)
    }

    /// Resolves the sliding thumb classes (`switch_thumb_classes`) using the active `switch-thumb` token.
    pub fn thumb_class(self) -> String {
        let thumb_bg = active_color_class(ColorProperty::Bg, "switch-thumb", "bg-white");
        switch_thumb_classes(self.size, &thumb_bg)
    }

    /// Resolves the default touch hit slop (`switch_hit_slop`).
    pub fn hit_slop(self) -> EdgeInsets {
        switch_hit_slop(self.size)
    }

    /// Applies reactive outer, track, thumb classes, and hit slop directly to a host-owned
    /// `nsh_base::switch()` with zero wrapper.
    pub fn apply(self, element: nsh_base::SwitchElement) -> nsh_base::SwitchElement {
        element
            .hit_slop(move || self.hit_slop())
            .app_class(move || Some(SharedString::from(self.box_class())))
            .track_class(move || Some(SharedString::from(self.track_class())))
            .thumb_class(move || Some(SharedString::from(self.thumb_class())))
    }
}

/// Props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Whether the switch is on (`true`) or off (`false`).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Rail size (`default` = 32 × 18 pt, `lg` = 44 × 24 pt with `8 pt` hit slop).
    #[prop(default)]
    pub size: Prop<SwitchSize>,
    /// Disables presses, keyboard activation, and applies `disabled:` styling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional visible label rendered beside the switch rail (part of the press target).
    pub label: Prop<Option<SharedString>>,
    /// Screen-reader name override; defaults to `label` when omitted.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional screen-reader hint describing what toggling the switch does.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Optional element describing the switch (e.g. a field error or help line).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// Emitted once per toggle with the requested next `checked` state (`!checked`).
    #[args(checked)]
    Change(bool),
}

/// On/off toggle switch built on `nsh_base::switch()` supporting `default` (32 × 18 pt) and `lg`
/// (44 × 24 pt, `8 pt` hit slop, `switch-thumb` token) rails, `motion.color` + `motion.thumb`
/// transitions (off under reduced motion), disabled suppression, and single-delivery change events.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let size = props.size;
    let label = props.label;
    let has_label = move || label.get().is_some_and(|text| !text.is_empty());

    nsh_base::switch()
        .checked(props.checked)
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get().filter(|s| !s.is_empty()))
        })
        .accessibility_hint(props.accessibility_hint)
        .accessibility_described_by(props.accessibility_described_by)
        .hit_slop(move || switch_hit_slop(size.get()))
        .app_class(switch_box_classes())
        .track_class(move || Some(SharedString::from(switch_track_classes(size.get()))))
        .thumb_class(move || {
            let thumb_bg = active_color_class(ColorProperty::Bg, "switch-thumb", "bg-white");
            Some(SharedString::from(switch_thumb_classes(
                size.get(),
                &thumb_bg,
            )))
        })
        .on_change(move |&next: &bool| cx.emit(SwitchEvent::Change(next)))
        .child(when(has_label, move || {
            text(move || label.get().unwrap_or_default())
                .app_class("text-sm font-medium leading-snug text-foreground")
        }))
}

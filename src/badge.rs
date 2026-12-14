//! Native `Badge` and `StatusIcon` components (Phase 2.1 stub; full
//! implementation lands in Phase 2.2).

use nsh_core::prelude::*;

/// Badge visual variant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BadgeVariant {
    /// Primary filled pill.
    #[default]
    Default,
    /// Secondary filled pill.
    Secondary,
    /// Filled destructive pill.
    Destructive,
    /// Bordered transparent pill.
    Outline,
    /// Borderless, padding-free muted status pill.
    Ghost,
    /// Translucent success tint pill.
    Success,
    /// Translucent warning tint pill.
    Warning,
    /// Translucent danger tint pill.
    Danger,
    /// Translucent info tint pill.
    Info,
}

/// Status tone for [`StatusIcon`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatusTone {
    /// Positive settled state.
    #[default]
    Success,
    /// Caution state.
    Warning,
    /// Error / failure state.
    Destructive,
    /// Informational state.
    Info,
    /// Brand accent attention state.
    Accent,
    /// Idle / muted state.
    Muted,
    /// Unknown / unread state.
    Unknown,
}

/// Props for [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Visual variant.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Screen reader label overriding badge text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Adds an opaque card underlay pill when drawn over imagery.
    #[prop(default)]
    pub over_picture: Prop<bool>,
    /// Optional base `testID` used to name `<testID>-underlay` when `over_picture` is true.
    pub underlay_test_id: Prop<Option<SharedString>>,
    /// Badge text and optional leading icon.
    pub children: Prop<Children>,
}

/// Small status or label pill.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    view().child(props.children)
}

/// Props for [`StatusIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusIconProps {
    /// Semantic status tone.
    #[prop(default)]
    pub tone: Prop<StatusTone>,
    /// Optional accessible label when read independently.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Status mark pairing a Lucide icon with its status text color step.
#[component]
pub fn StatusIcon(_props: StatusIconProps) -> impl IntoElement {
    view()
}

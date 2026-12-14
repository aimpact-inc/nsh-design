//! Native `Card` surface component and typed style recipe (Phase 2.1 stub; full
//! implementation lands in Phase 2.2).

use nsh_core::prelude::*;

/// Card visual variant (`default`, `muted`, `warning`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardVariant {
    /// Hairline border, card fill, light shadow.
    #[default]
    Default,
    /// Flat muted well without visible border or shadow.
    Muted,
    /// Card surface outlined in translucent `warning`.
    Warning,
}

/// Card density scale (`default`, `sm`, `xs`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardSize {
    /// 24 pt padding and gap.
    #[default]
    Default,
    /// 16 pt padding and gap.
    Sm,
    /// 12 pt padding, 8 pt gap.
    Xs,
}

/// Props for [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Visual variant (`default`, `muted`, `warning`).
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Density scale (`default`, `sm`, `xs`).
    #[prop(default)]
    pub size: Prop<CardSize>,
    /// Card sections and body content.
    pub children: Prop<Children>,
}

/// Card container surface.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    view().child(props.children)
}

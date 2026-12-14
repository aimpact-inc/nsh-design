//! Native Rust `Card` family (`Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`,
//! `CardContent`, `CardFooter`) with inherited `CardSize` context.

use nsh_core::prelude::*;

use crate::recipes::{
    CARD_ACTION_CLASS, CARD_CONTENT_CLASS, CARD_DESCRIPTION_CLASS, CARD_FOOTER_CLASS,
    CARD_HEADER_CLASS, CARD_HEADER_WITH_ACTION_CLASS, CardSize, CardVariant, card_class,
    card_title_classes,
};

/// Reactive [`CardSize`] context provided by [`Card`] and read by [`CardTitle`].
#[derive(Clone, Copy)]
pub struct CardSizeCtx(Memo<CardSize>);

impl CardSizeCtx {
    pub fn get(self) -> CardSize {
        self.0.get()
    }
}

/// Reads the nearest ancestor [`Card`]'s [`CardSize`], defaulting to [`CardSize::Default`].
pub fn use_card_size() -> CardSize {
    use_context::<CardSizeCtx>()
        .map(CardSizeCtx::get)
        .unwrap_or_default()
}

/// Props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Visual surface (`"default"`, `"muted"`, or `"warning"`).
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Padding and heading scale (`"default"`, `"sm"`, or `"xs"`).
    #[prop(default)]
    pub size: Prop<CardSize>,
    /// Card body content.
    pub children: Prop<Children>,
}

/// Hairline-bordered surface container providing inherited [`CardSize`] context to descendants.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let size = computed(move || props.size.get());
    provide_context(CardSizeCtx(size));
    view()
        .app_class(move || Some(SharedString::from(card_class(props.variant.get(), size.get()))))
        .child(props.children)
}

/// Props of [`CardHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardHeaderProps {
    /// Optional trailing action kept at its natural width beside a wrapping heading.
    pub action: Prop<Option<Slot>>,
    /// Heading content (`CardTitle`, `CardDescription`).
    pub children: Prop<Children>,
}

/// Card heading region supporting either a plain stack or a wrapping title beside an `action` slot.
#[component]
pub fn CardHeader(props: CardHeaderProps) -> impl IntoElement {
    if props.action.get_untracked().is_none() {
        return view()
            .app_class(CARD_HEADER_CLASS)
            .child(props.children)
            .into_element();
    }
    view()
        .app_class(CARD_HEADER_WITH_ACTION_CLASS)
        .child(view().app_class("min-w-0 flex-1 gap-1.5").child(props.children))
        .child(view().app_class("shrink-0").child(props.action.place(|slot| slot)))
        .into_element()
}

/// Props of [`CardTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardTitleProps {
    /// Heading accessibility level (defaults to `2`).
    #[prop(default = 2)]
    pub level: Prop<u32>,
    /// Optional explicit card size override (used by thin TSX adapters; defaults to ancestor
    /// `CardSizeCtx`).
    pub size: Prop<Option<CardSize>>,
    /// Title text or inline spans.
    pub children: Prop<Children>,
}

/// Card heading text with `role="header"`, `accessibilityLevel=2`, and inherited `CardSize`.
#[component]
pub fn CardTitle(props: CardTitleProps) -> impl IntoElement {
    text("")
        .role(AccessibilityRole::Header)
        .accessibility_level(props.level)
        .app_class(move || {
            let effective = props.size.get().unwrap_or_else(use_card_size);
            Some(SharedString::from(card_title_classes(effective)))
        })
        .child(props.children)
}

/// Props of [`CardDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardDescriptionProps {
    /// Description text or child elements.
    pub children: Prop<Children>,
}

/// Secondary muted description beneath a [`CardTitle`].
#[component]
pub fn CardDescription(props: CardDescriptionProps) -> impl IntoElement {
    view().children_each(props.children, |child, _| {
        if child.is_text() {
            text("")
                .app_class(CARD_DESCRIPTION_CLASS)
                .child(child)
                .into_element()
        } else {
            child.into_element()
        }
    })
}

/// Props of [`CardAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardActionProps {
    /// Trailing action control placed at the header's top right.
    pub children: Prop<Children>,
}

/// Top-right trailing control inside a [`CardHeader`].
#[component]
pub fn CardAction(props: CardActionProps) -> impl IntoElement {
    view().app_class(CARD_ACTION_CLASS).child(props.children)
}

/// Props of [`CardContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardContentProps {
    /// Main body content of the card.
    pub children: Prop<Children>,
}

/// Vertical content container (`gap-3`) inside a [`Card`].
#[component]
pub fn CardContent(props: CardContentProps) -> impl IntoElement {
    view().app_class(CARD_CONTENT_CLASS).child(props.children)
}

/// Props of [`CardFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardFooterProps {
    /// Footer actions or metadata laid out in a row.
    pub children: Prop<Children>,
}

/// Horizontal footer row (`flex-row items-center gap-2`) inside a [`Card`].
#[component]
pub fn CardFooter(props: CardFooterProps) -> impl IntoElement {
    view().app_class(CARD_FOOTER_CLASS).child(props.children)
}

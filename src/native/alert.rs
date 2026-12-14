//! Native Rust `Alert`, `AlertTitle`, and `AlertDescription` components with inherited
//! `AlertVariant` context, reactive status tones (`statusColors: "separate-text"`), and `live`
//! alert accessibility semantics.

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{
    ALERT_BODY_CLASS, ALERT_DESCRIPTION_WRAPPER_CLASS, AlertVariant, alert_box,
    alert_description_classes, alert_icon_classes, alert_icon_name, alert_title_classes,
};
use crate::runtime::control_defaults;

/// Reactive [`AlertVariant`] context provided by [`Alert`] and read by [`AlertTitle`] and
/// [`AlertDescription`].
#[derive(Clone, Copy)]
pub struct AlertVariantCtx(Memo<AlertVariant>);

impl AlertVariantCtx {
    pub fn get(self) -> AlertVariant {
        self.0.get()
    }
}

/// Reads the nearest ancestor [`Alert`]'s [`AlertVariant`], defaulting to [`AlertVariant::Default`].
pub fn use_alert_variant() -> AlertVariant {
    use_context::<AlertVariantCtx>()
        .map(AlertVariantCtx::get)
        .unwrap_or_default()
}

/// Props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// Semantic tone (`"default"`, `"destructive"`, `"success"`, or `"warning"`).
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
    /// Optional leading Lucide icon override; defaults to the variant's status icon (`info`,
    /// `circle-alert`, `circle-check`, `triangle-alert`).
    pub icon: Prop<Option<SharedString>>,
    /// Announced as it appears (`role="alert"`): for a state that just changed, not a standing note.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Alert content (`AlertTitle` and `AlertDescription`).
    pub children: Prop<Children>,
}

/// Hairline-bordered status box with a tone-matched leading icon and inherited [`AlertVariant`]
/// context for [`AlertTitle`] and [`AlertDescription`].
#[component]
pub fn Alert(props: AlertProps) -> impl IntoElement {
    let variant = computed(move || props.variant.get());
    provide_context(AlertVariantCtx(variant));

    view()
        .role(move || {
            if props.live.get() {
                AccessibilityRole::Alert
            } else {
                AccessibilityRole::None
            }
        })
        .app_class(alert_box())
        .child(
            icon()
                .name(move || {
                    props
                        .icon
                        .get()
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| SharedString::from(alert_icon_name(variant.get())))
                })
                .icon_class(move || {
                    Some(SharedString::from(alert_icon_classes(
                        variant.get(),
                        &control_defaults(),
                    )))
                }),
        )
        .child(view().app_class(ALERT_BODY_CLASS).child(props.children))
}

/// Props of [`AlertTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertTitleProps {
    /// Optional explicit alert tone override (used by thin TSX adapters; defaults to ancestor
    /// `AlertVariantCtx`).
    pub variant: Prop<Option<AlertVariant>>,
    /// Title text.
    pub children: Prop<Children>,
}

/// Alert heading text rendered in the alert's active tone color (respecting host
/// `statusColors: "separate-text"`).
#[component]
pub fn AlertTitle(props: AlertTitleProps) -> impl IntoElement {
    text("")
        .app_class(move || {
            let effective = props.variant.get().unwrap_or_else(use_alert_variant);
            Some(SharedString::from(alert_title_classes(
                effective,
                &control_defaults(),
            )))
        })
        .child(props.children)
}

/// Props of [`AlertDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDescriptionProps {
    /// Optional explicit alert tone override (used by thin TSX adapters; defaults to ancestor
    /// `AlertVariantCtx`).
    pub variant: Prop<Option<AlertVariant>>,
    /// Description text or child elements.
    pub children: Prop<Children>,
}

/// Alert description container whose destructive tone follows alert ink while other tones stay
/// muted.
#[component]
pub fn AlertDescription(props: AlertDescriptionProps) -> impl IntoElement {
    view()
        .app_class(ALERT_DESCRIPTION_WRAPPER_CLASS)
        .children_each(props.children, move |child, _| {
            if child.is_text() {
                text("")
                    .app_class(move || {
                        let effective = props.variant.get().unwrap_or_else(use_alert_variant);
                        Some(SharedString::from(alert_description_classes(
                            effective,
                            &control_defaults(),
                        )))
                    })
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

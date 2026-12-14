//! Native Rust `Label`, `Field*` family (`FieldSet`, `FieldLegend`, `FieldGroup`, `Field`,
//! `FieldContent`, `FieldLabel`, `FieldDescription`, `FieldError`), and `InputGroup` composition
//! wrappers (`InputGroup`, `InputGroupAddon`, `input_group_button`).

use nsh_core::prelude::*;

use crate::native::button::{ButtonElement, button};
use crate::recipes::{
    ButtonSize, ButtonVariant, FIELD_CONTENT_CLASS, FIELD_DESCRIPTION_CLASS, FIELD_GROUP_CLASS,
    FIELD_LEGEND_CLASS, FIELD_SET_CLASS, FieldOrientation, InputGroupAddonAlign, LABEL_TEXT_CLASS,
    field_box, field_error_class, input_group_addon_box, input_group_box, label_box,
    label_required_class,
};
use crate::runtime::control_defaults;

// ---------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------

/// Props of [`Label`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    /// Marks a required field with a `*` hidden from screen readers in the danger status token.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Dims the label to match a disabled control (`opacity-50`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label text content.
    pub children: Prop<Children>,
}

/// Accessible field label (`text-sm font-medium`) with optional decorative required `*` indicator.
#[component]
pub fn Label(props: LabelProps) -> impl IntoElement {
    view()
        .app_class(move || Some(SharedString::from(label_box(props.disabled.get()))))
        .child(text("").app_class(LABEL_TEXT_CLASS).child(props.children))
        .child(when(move || props.required.get(), move || {
            text("*")
                .accessibility_elements_hidden(true)
                .app_class(move || {
                    Some(SharedString::from(label_required_class(&control_defaults())))
                })
        }))
}

// ---------------------------------------------------------------------------
// Field composition family
// ---------------------------------------------------------------------------

/// Props of [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// Related fields and optional [`FieldLegend`].
    pub children: Prop<Children>,
}

/// Vertical container (`gap-4`) grouping related fields under a [`FieldLegend`].
#[component]
pub fn FieldSet(props: FieldSetProps) -> impl IntoElement {
    view().app_class(FIELD_SET_CLASS).child(props.children)
}

/// Props of [`FieldLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLegendProps {
    /// Section heading text for a [`FieldSet`].
    pub children: Prop<Children>,
}

/// Level-3 accessible heading (`role="header"`, `accessibilityLevel=3`) naming a [`FieldSet`].
#[component]
pub fn FieldLegend(props: FieldLegendProps) -> impl IntoElement {
    text("")
        .role(AccessibilityRole::Header)
        .accessibility_level(3)
        .app_class(FIELD_LEGEND_CLASS)
        .child(props.children)
}

/// Props of [`FieldGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldGroupProps {
    /// Stacked [`Field`] items separated with form rhythm (`gap-5`).
    pub children: Prop<Children>,
}

/// Vertical stack (`gap-5`) separating form fields with consistent vertical rhythm.
#[component]
pub fn FieldGroup(props: FieldGroupProps) -> impl IntoElement {
    view().app_class(FIELD_GROUP_CLASS).child(props.children)
}

/// Props of [`Field`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldProps {
    /// `"vertical"` (default): label over control; `"horizontal"`: control beside its text column.
    #[prop(default)]
    pub orientation: Prop<FieldOrientation>,
    /// Marks the field container invalid for caller composition parity.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Label, control, description, and error children.
    pub children: Prop<Children>,
}

/// Form field spine aligning a label, control, description, and error vertically or horizontally.
#[component]
pub fn Field(props: FieldProps) -> impl IntoElement {
    view()
        .app_class(move || Some(SharedString::from(field_box(props.orientation.get()))))
        .child(props.children)
}

/// Props of [`FieldContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldContentProps {
    /// Label and description stacked beside a horizontal field's control.
    pub children: Prop<Children>,
}

/// Flexible text column (`min-w-0 flex-1 gap-1`) for horizontal [`Field`] layouts.
#[component]
pub fn FieldContent(props: FieldContentProps) -> impl IntoElement {
    view().app_class(FIELD_CONTENT_CLASS).child(props.children)
}

/// Props of [`FieldLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLabelProps {
    /// Marks the field required with a decorative `*`.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Dims the label when the paired control is disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label text content.
    pub children: Prop<Children>,
}

/// Field label delegating directly to [`Label`].
#[component]
pub fn FieldLabel(props: FieldLabelProps) -> impl IntoElement {
    label()
        .required(props.required)
        .disabled(props.disabled)
        .child(props.children)
}

/// Props of [`FieldDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldDescriptionProps {
    /// Secondary help text or child elements describing a field control.
    pub children: Prop<Children>,
}

/// Muted helper description beneath a field control. Attach an [`ElementRef`] (or `ref` in TSX) and
/// pass it to `accessibility_described_by` on the paired control for screen-reader announcements.
#[component]
pub fn FieldDescription(props: FieldDescriptionProps) -> impl IntoElement {
    view().children_each(props.children, |child, _| {
        if child.is_text() {
            text("")
                .app_class(FIELD_DESCRIPTION_CLASS)
                .child(child)
                .into_element()
        } else {
            child.into_element()
        }
    })
}

/// Props of [`FieldError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldErrorProps {
    /// Error text announced with `role="alert"`.
    pub children: Prop<Children>,
}

/// Alert-role error message (`role="alert"`) styled in the active `status_text().danger` token.
/// Attach an [`ElementRef`] (or `ref` in TSX) and pass it to `accessibility_described_by` on an
/// invalid field control.
#[component]
pub fn FieldError(props: FieldErrorProps) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Alert)
        .children_each(props.children, |child, _| {
            if child.is_text() {
                text("")
                    .app_class(move || {
                        Some(SharedString::from(field_error_class(&control_defaults())))
                    })
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

// ---------------------------------------------------------------------------
// InputGroup composition
// ---------------------------------------------------------------------------

/// Props of [`InputGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// Marks the composite field frame invalid (destructive border and ring).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Dims the composite field frame (`opacity-50`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Borderless [`crate::native::InputGroupInput`] / [`crate::native::InputGroupTextarea`] and
    /// [`InputGroupAddon`] children.
    pub children: Prop<Children>,
}

/// Composite field frame around a borderless input/textarea and its addons, ringed while any
/// descendant holds focus (`focus-within`).
#[component]
pub fn InputGroup(props: InputGroupProps) -> impl IntoElement {
    view()
        .app_class(move || {
            Some(SharedString::from(input_group_box(
                props.invalid.get(),
                props.disabled.get(),
            )))
        })
        .child(props.children)
}

/// Props of [`InputGroupAddon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupAddonProps {
    /// Placement: `"block-end"` (default, below a composer), `"inline-start"`, or `"inline-end"`.
    #[prop(default)]
    pub align: Prop<InputGroupAddonAlign>,
    /// Addon icons, shortcuts, status chips, or buttons.
    pub children: Prop<Children>,
}

/// Aligned addon row placed before, after, or below an input inside an [`InputGroup`].
#[component]
pub fn InputGroupAddon(props: InputGroupAddonProps) -> impl IntoElement {
    view()
        .app_class(move || Some(SharedString::from(input_group_addon_box(props.align.get()))))
        .child(props.children)
}

/// Creates a compact ghost `icon-xs` [`crate::native::Button`] pre-configured for use inside an
/// [`InputGroupAddon`].
pub fn input_group_button() -> ButtonElement {
    button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconXs)
}

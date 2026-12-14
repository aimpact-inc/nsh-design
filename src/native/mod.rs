//! Native Rust controls for `nsh-design` (D1 vertical slice).

pub mod badge;
pub mod button;
pub mod card;
pub mod field;
pub mod foreground;
pub mod icon;
pub mod input;
pub mod spinner;
pub mod textarea;
pub mod typography;

pub use badge::{
    Badge, BadgeElement, BadgeProps, StatusIcon, StatusIconElement, StatusIconProps, badge,
    status_icon,
};
pub use button::{
    Button, ButtonElement, ButtonEvent, ButtonProps, IconButton, IconButtonElement,
    IconButtonEvent, IconButtonProps, button, icon_button,
};
pub use card::{
    Card, CardAction, CardActionElement, CardActionProps, CardContent, CardContentElement,
    CardContentProps, CardDescription, CardDescriptionElement, CardDescriptionProps, CardElement,
    CardFooter, CardFooterElement, CardFooterProps, CardHeader, CardHeaderElement,
    CardHeaderProps, CardProps, CardSizeCtx, CardTitle, CardTitleElement, CardTitleProps, card,
    card_action, card_content, card_description, card_footer, card_header, card_title,
    use_card_size,
};
pub use field::{
    Field, FieldContent, FieldContentElement, FieldContentProps, FieldDescription,
    FieldDescriptionElement, FieldDescriptionProps, FieldElement, FieldError, FieldErrorElement,
    FieldErrorProps, FieldGroup, FieldGroupElement, FieldGroupProps, FieldLabel,
    FieldLabelElement, FieldLabelProps, FieldLegend, FieldLegendElement, FieldLegendProps,
    FieldProps, FieldSet, FieldSetElement, FieldSetProps, InputGroup, InputGroupAddon,
    InputGroupAddonElement, InputGroupAddonProps, InputGroupElement, InputGroupProps, Label,
    LabelElement, LabelProps, field, field_content, field_description, field_error, field_group,
    field_label, field_legend, field_set, input_group, input_group_addon, input_group_button,
    label,
};
pub use foreground::{ForegroundCtx, provide_foreground, use_foreground};
pub use icon::{Icon, IconElement, IconProps, icon};
pub use input::{
    Input, InputElement, InputEvent, InputGroupInput, InputGroupInputElement,
    InputGroupInputProps, InputProps, SelectedRange, TypographyInput, TypographyInputElement,
    TypographyInputProps, input, input_group_input, typography_input,
};
pub use spinner::{Spinner, SpinnerElement, SpinnerProps, spinner};
pub use textarea::{
    InputGroupTextarea, InputGroupTextareaElement, Textarea, TextareaBase, TextareaBaseElement,
    TextareaBaseProps, TextareaElement, TextareaProps, input_group_textarea, textarea,
    textarea_base,
};
pub use typography::{Text, TextElement, TextProps, resolve_text_base_style, text};

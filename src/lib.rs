#![doc = include_str!("../README.md")]

mod generated;

pub mod assets;
pub mod controls;
pub mod families;
pub mod material;
pub mod native;
pub mod recipes;
pub mod runtime;
pub mod themes;
pub mod tokens;
pub mod touch;

use nsh_core::prelude::{Registry, native_module};

pub use assets::{
    FONTS, FontAsset, ICON_CATALOG, IconCatalogInfo, font_by_family, font_by_id, icon_body,
    icon_names, icon_svg, icon_svg_current_color,
};
pub use controls::{
    CardRadius, ControlDefaults, DarkSelection, FontStacks, ProgressColor, RadioIndicator,
    RuntimeSettings, StatusColors, StatusTextClasses,
};
pub use families::{FontKind, primary_family, resolve_font_family};
pub use material::{
    GlassMaterial, current_floating_surface, current_glass_material, floating_surface_class,
    glass_material_for, is_positive_blur, parse_major_version,
};
pub use native::{
    Badge, BadgeElement, BadgeProps, Button, ButtonElement, ButtonEvent, ButtonProps, Card,
    CardAction, CardActionElement, CardActionProps, CardContent, CardContentElement,
    CardContentProps, CardDescription, CardDescriptionElement, CardDescriptionProps, CardElement,
    CardFooter, CardFooterElement, CardFooterProps, CardHeader, CardHeaderElement,
    CardHeaderProps, CardProps, CardSizeCtx, CardTitle, CardTitleElement, CardTitleProps, Field,
    FieldContent, FieldContentElement, FieldContentProps, FieldDescription,
    FieldDescriptionElement, FieldDescriptionProps, FieldElement, FieldError, FieldErrorElement,
    FieldErrorProps, FieldGroup, FieldGroupElement, FieldGroupProps, FieldLabel,
    FieldLabelElement, FieldLabelProps, FieldLegend, FieldLegendElement, FieldLegendProps,
    FieldProps, FieldSet, FieldSetElement, FieldSetProps, ForegroundCtx, Icon, IconButton,
    IconButtonElement, IconButtonEvent, IconButtonProps, IconElement, IconProps, Input,
    InputElement, InputEvent, InputGroup, InputGroupAddon, InputGroupAddonElement,
    InputGroupAddonProps, InputGroupElement, InputGroupInput, InputGroupInputElement,
    InputGroupInputProps, InputGroupProps, InputGroupTextarea, InputGroupTextareaElement,
    InputProps, Label, LabelElement, LabelProps, SelectedRange, Spinner, SpinnerElement,
    SpinnerProps, StatusIcon, StatusIconElement, StatusIconProps, Text, TextElement, TextProps,
    Textarea, TextareaBase, TextareaBaseElement, TextareaBaseProps, TextareaElement,
    TextareaProps, TypographyInput, TypographyInputElement, TypographyInputProps, badge, button,
    card, card_action, card_content, card_description, card_footer, card_header, card_title,
    field, field_content, field_description, field_error, field_group, field_label, field_legend,
    field_set, icon, icon_button, input, input_group, input_group_addon, input_group_button,
    input_group_input, input_group_textarea, label, provide_foreground, resolve_text_base_style,
    spinner, status_icon, text, textarea, textarea_base, typography_input, use_card_size,
    use_foreground,
};
pub use recipes::{
    BadgeStyle, BadgeVariant, ButtonFinish, ButtonSize, ButtonStyle, ButtonVariant, CardSize,
    CardStyle, CardVariant, FIELD_CONTENT_CLASS, FIELD_DESCRIPTION_CLASS, FIELD_GROUP_CLASS,
    FIELD_LEGEND_CLASS, FIELD_SET_CLASS, FOCUS_RING, FOCUS_WITHIN_RING, FieldOrientation,
    INPUT_GROUP_INPUT_FRAME, INPUT_GROUP_TEXTAREA_FRAME, InputGroupAddonAlign, InputSize,
    InputStyle, InputType, LABEL_TEXT_CLASS, MOTION_COLOR, MOTION_POPUP, MOTION_POPUP_HIDDEN,
    MOTION_PRESS, Recipes, StatusTone, TextareaStyle, badge_box, badge_foreground,
    badge_icon_foreground, badge_style, badge_text, badge_underlay_box, button_box,
    button_foreground, button_style, button_text, button_text_for_finish, button_variants,
    card_class, card_style, card_title_classes, card_variants, cn, field_box, field_error_class,
    field_frame, field_text, field_text_with, icon_button_box, icon_classes, input_box,
    input_group_addon_box, input_group_box, input_style, label_box, label_required_class,
    status_icon_classes, status_icon_name, textarea_box, textarea_style,
};
pub use runtime::{
    DesignRuntime, UiStrings, active_color_class, active_color_hex, active_color_token,
    active_destructive_text, active_font_family, active_glass_blur, active_tokens,
    active_tracking_body, apply_design_theme, apply_theme, cached_icon_count, cached_icon_src,
    control_defaults, ensure_fonts, font_registration_count, is_dark_runtime, load_fonts,
    reset_control_defaults, reset_theme, reset_ui_strings, set_control_defaults,
    set_manifest_tokens, set_ui_strings, theme_to_tokens, ui_strings,
};
pub use themes::{
    ColorScheme, DesignStyle, DesignTokens, Theme, design_theme, glass_tokens, merge_tokens,
    preset_tokens,
};
pub use tokens::{
    ColorProperty, DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS, DESTRUCTIVE_FOREGROUND_TOKEN, TokenMap,
    TokenValue, color_class, color_token, destructive_text, resolve_var,
};
pub use touch::{
    BUTTON_HIT_SLOP_MOBILE, button_hit_slop_for, current_button_hit_slop, current_touch_row,
    current_touch_slop, is_desktop_runtime, touch_row_for, touch_slop_for, touch_target_for,
};

#[native_module("nsh-design/native")]
fn native(registry: &mut Registry) {
    registry.module::<DesignRuntime>();
    registry.module::<Recipes>();
    registry.register::<Card>();
    registry.register::<CardHeader>();
    registry.register::<CardTitle>();
    registry.register::<CardDescription>();
    registry.register::<CardAction>();
    registry.register::<CardContent>();
    registry.register::<CardFooter>();
    registry.register::<Badge>();
    registry.register::<StatusIcon>();
    registry.register::<Button>();
    registry.register::<IconButton>();
    registry.register::<Icon>();
    registry.register::<Spinner>();
    registry.register::<Text>();
    registry.register::<Input>();
    registry.register::<InputGroupInput>();
    registry.register::<TypographyInput>();
    registry.register::<TextareaBase>();
    registry.register::<Textarea>();
    registry.register::<InputGroupTextarea>();
    registry.register::<Label>();
    registry.register::<FieldSet>();
    registry.register::<FieldLegend>();
    registry.register::<FieldGroup>();
    registry.register::<Field>();
    registry.register::<FieldContent>();
    registry.register::<FieldLabel>();
    registry.register::<FieldDescription>();
    registry.register::<FieldError>();
    registry.register::<InputGroup>();
    registry.register::<InputGroupAddon>();
}

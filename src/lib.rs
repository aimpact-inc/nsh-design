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
    Badge, BadgeElement, BadgeProps, Button, ButtonElement, ButtonEvent, ButtonProps,
    CHECKBOX_INDICATOR_SIZE, Card, CardAction, CardActionElement, CardActionProps, CardContent,
    CardContentElement, CardContentProps, CardDescription, CardDescriptionElement,
    CardDescriptionProps, CardElement, CardFooter, CardFooterElement, CardFooterProps, CardHeader,
    CardHeaderElement, CardHeaderProps, CardProps, CardSizeCtx, CardTitle, CardTitleElement,
    CardTitleProps, Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps, ForegroundCtx, Icon,
    IconButton, IconButtonElement, IconButtonEvent, IconButtonProps, IconElement, IconProps,
    METER_INDICATOR_CLASS, METER_TRACK_CLASS, Meter, MeterElement, MeterProps,
    PROGRESS_SEGMENTS_RAIL_CLASS, Progress, ProgressElement, ProgressProps, ProgressSegment,
    ProgressSegmentVariant, ProgressSegments, ProgressSegmentsElement, ProgressSegmentsProps,
    ProgressSize, ProgressTone, RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupItem,
    RadioGroupItemElement, RadioGroupItemProps, RadioGroupProps, RadioGroupValue,
    ResolvedProgressSegment, SWITCH_LG_HIT_SLOP, Spinner, SpinnerElement, SpinnerProps, StatusIcon,
    StatusIconElement, StatusIconProps, Switch, SwitchElement, SwitchEvent, SwitchProps,
    SwitchSize, Text, TextElement, TextProps, badge, button, card, card_action, card_content,
    card_description, card_footer, card_header, card_title, checkbox, checkbox_box_classes,
    checkbox_hit_slop_for, checkbox_indicator_classes, clamp_progress, icon, icon_button, meter,
    progress, progress_indicator_classes, progress_segments, progress_track_classes,
    provide_foreground, radio_disc_classes, radio_dot_classes, radio_group, radio_group_classes,
    radio_group_item, radio_item_classes, resolve_progress_segments, resolve_text_base_style,
    spinner, status_icon, switch, switch_box_classes, switch_hit_slop, switch_thumb_classes,
    switch_track_classes, text, use_card_size, use_foreground,
};
pub use recipes::{
    BadgeStyle, BadgeVariant, ButtonFinish, ButtonSize, ButtonStyle, ButtonVariant, CardSize,
    CardStyle, CardVariant, FOCUS_RING, FOCUS_WITHIN_RING, MOTION_COLOR, MOTION_POPUP,
    MOTION_POPUP_HIDDEN, MOTION_PRESS, MOTION_THUMB, Recipes, StatusTone, badge_box,
    badge_foreground, badge_icon_foreground, badge_style, badge_text, badge_underlay_box,
    button_box, button_foreground, button_style, button_text, button_text_for_finish,
    button_variants, card_class, card_style, card_title_classes, card_variants, cn,
    icon_button_box, icon_classes, status_icon_classes, status_icon_name,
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
    registry.register::<Checkbox>();
    registry.register::<RadioGroup>();
    registry.register::<RadioGroupItem>();
    registry.register::<Switch>();
    registry.register::<Progress>();
    registry.register::<ProgressSegments>();
    registry.register::<Meter>();
}

//! Native Rust controls for `nsh-design` (D1 vertical slice).

pub mod badge;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod foreground;
pub mod icon;
pub mod progress;
pub mod radio;
pub mod spinner;
pub mod switch;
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
pub use checkbox::{
    CHECKBOX_INDICATOR_SIZE, Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps, checkbox,
    checkbox_box_classes, checkbox_hit_slop_for, checkbox_indicator_classes,
};
pub use foreground::{ForegroundCtx, provide_foreground, use_foreground};
pub use icon::{Icon, IconElement, IconProps, icon};
pub use progress::{
    METER_INDICATOR_CLASS, METER_TRACK_CLASS, Meter, MeterElement, MeterProps,
    PROGRESS_SEGMENTS_RAIL_CLASS, Progress, ProgressElement, ProgressProps, ProgressSegment,
    ProgressSegmentVariant, ProgressSegments, ProgressSegmentsElement, ProgressSegmentsProps,
    ProgressSize, ProgressTone, ResolvedProgressSegment, clamp_progress, meter, progress,
    progress_indicator_classes, progress_segments, progress_track_classes,
    resolve_progress_segments,
};
pub use radio::{
    RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupItem, RadioGroupItemElement,
    RadioGroupItemProps, RadioGroupProps, RadioGroupValue, radio_disc_classes, radio_dot_classes,
    radio_group, radio_group_classes, radio_group_item, radio_item_classes,
};
pub use spinner::{Spinner, SpinnerElement, SpinnerProps, spinner};
pub use switch::{
    SWITCH_LG_HIT_SLOP, Switch, SwitchElement, SwitchEvent, SwitchProps, SwitchSize, switch,
    switch_box_classes, switch_hit_slop, switch_thumb_classes, switch_track_classes,
};
pub use typography::{Text, TextElement, TextProps, resolve_text_base_style, text};

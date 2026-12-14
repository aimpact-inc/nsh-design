//! Native Rust controls for `nsh-design` (D1 vertical slice).

pub mod badge;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod field;
pub mod foreground;
pub mod icon;
pub mod input;
pub mod overlay;
pub mod popup;
pub mod progress;
pub mod radio;
pub mod spinner;
pub mod switch;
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
pub use checkbox::{
    CHECKBOX_INDICATOR_SIZE, Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps,
    CheckboxStyle, checkbox, checkbox_box_classes, checkbox_hit_slop_for,
    checkbox_indicator_classes, checkbox_style,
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
    InputGroupInputProps, InputProps, PastePayload, ScrollbarProp, SelectedRange, TypographyInput,
    TypographyInputElement, TypographyInputProps, input, input_group_input, typography_input,
};
pub use overlay::{
    OverlayGuard, OverlayTracker, acquire_overlay, overlay_count, overlay_open,
    rust_overlay_count, track_overlay,
};
pub use popup::{
    POPUP_ITEM_BASE, POPUP_ITEM_DESKTOP_MIN_HEIGHT, POPUP_SURFACE_BASE, popup_item, popup_item_for,
    popup_item_with_touch_row, popup_surface,
};
pub use progress::{
    METER_INDICATOR_CLASS, METER_TRACK_CLASS, Meter, MeterElement, MeterProps, MeterStyle,
    PROGRESS_SEGMENTS_RAIL_CLASS, Progress, ProgressElement, ProgressProps, ProgressSegment,
    ProgressSegmentVariant, ProgressSegments, ProgressSegmentsElement, ProgressSegmentsProps,
    ProgressSize, ProgressStyle, ProgressTone, ResolvedProgressSegment, clamp_progress, meter,
    meter_style, progress, progress_indicator_classes, progress_segments, progress_style,
    progress_track_classes, resolve_progress_segments,
};
pub use radio::{
    RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupItem, RadioGroupItemElement,
    RadioGroupItemProps, RadioGroupProps, RadioGroupStyle, RadioGroupValue, RadioItemStyle,
    radio_disc_classes, radio_dot_classes, radio_group, radio_group_classes, radio_group_item,
    radio_group_style, radio_item_classes, radio_item_style,
};
pub use spinner::{Spinner, SpinnerElement, SpinnerProps, spinner};
pub use switch::{
    SWITCH_LG_HIT_SLOP, Switch, SwitchElement, SwitchEvent, SwitchProps, SwitchSize, SwitchStyle,
    switch, switch_box_classes, switch_hit_slop, switch_style, switch_thumb_classes,
    switch_track_classes,
};
pub use textarea::{
    InputGroupTextarea, InputGroupTextareaElement, Textarea, TextareaBase, TextareaBaseElement,
    TextareaBaseProps, TextareaElement, TextareaProps, input_group_textarea, textarea,
    textarea_base,
};
pub use typography::{Text, TextElement, TextProps, resolve_text_base_style, text};

// D2 display atoms
pub mod alert;
pub mod avatar;
pub mod kbd;
pub mod skeleton;

pub use alert::{
    Alert, AlertDescription, AlertDescriptionElement, AlertDescriptionProps, AlertElement,
    AlertProps, AlertTitle, AlertTitleElement, AlertTitleProps, AlertVariantCtx, alert,
    alert_description, alert_title, use_alert_variant,
};
pub use avatar::{
    Avatar, AvatarElement, AvatarEvent, AvatarProps, AvatarStatus, avatar,
};
pub use kbd::{Kbd, KbdElement, KbdProps, kbd};
pub use skeleton::{Skeleton, SkeletonElement, SkeletonProps, skeleton};

// --- d4-popups-toast ---
pub mod hover_card;
pub mod menu;
pub mod popover;
pub mod toast;

pub use hover_card::{
    HOVER_CARD_CONTENT_BASE, HOVER_CARD_DEFAULT_CLOSE_DELAY_MS, HOVER_CARD_DEFAULT_OFFSET,
    HOVER_CARD_DEFAULT_OPEN_DELAY_MS, HoverCard, HoverCardElement, HoverCardEvent, HoverCardProps,
    HoverCardStyle, hover_card, hover_card_popup_classes, hover_card_style,
};
pub use menu::{
    ContextMenu, ContextMenuCheckboxItem, ContextMenuCheckboxItemElement,
    ContextMenuCheckboxItemProps, ContextMenuElement, ContextMenuEvent, ContextMenuItem,
    ContextMenuItemElement, ContextMenuItemProps, ContextMenuLabel, ContextMenuLabelElement,
    ContextMenuLabelProps, ContextMenuProps, ContextMenuSeparator, ContextMenuSeparatorElement,
    ContextMenuShortcut, ContextMenuShortcutElement, ContextMenuShortcutProps, ContextMenuSub,
    ContextMenuSubElement, ContextMenuSubEvent, ContextMenuSubProps, DropdownMenu,
    DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement, DropdownMenuCheckboxItemProps,
    DropdownMenuElement, DropdownMenuEvent, DropdownMenuItem, DropdownMenuItemElement,
    DropdownMenuItemProps, DropdownMenuLabel, DropdownMenuLabelElement, DropdownMenuLabelProps,
    DropdownMenuProps, DropdownMenuSeparator, DropdownMenuSeparatorElement,
    DropdownMenuSeparatorProps, DropdownMenuShortcut, DropdownMenuShortcutElement,
    DropdownMenuShortcutProps, DropdownMenuSub, DropdownMenuSubElement, DropdownMenuSubEvent,
    DropdownMenuSubProps, MENU_DEFAULT_OFFSET, MENU_INDICATOR_CLASS, MENU_ITEM_DESTRUCTIVE_CLASS,
    MENU_POPUP_BASE, MENU_SEPARATOR_CLASS, MENU_SHORTCUT_CLASS, MenuCheckIndicator, MenuItemEvent,
    MenuItemVariant, MenuStyle, context_menu, context_menu_checkbox_item, context_menu_item,
    context_menu_label, context_menu_separator, context_menu_shortcut, context_menu_sub,
    dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_label,
    dropdown_menu_separator, dropdown_menu_shortcut, dropdown_menu_sub, menu_item_classes,
    menu_popup_classes, menu_style, menu_sub_trigger_classes,
};
pub use popover::{
    POPOVER_CONTENT_BASE, POPOVER_DEFAULT_OFFSET, Popover, PopoverElement, PopoverEvent,
    PopoverProps, PopoverStyle, popover, popover_popup_classes, popover_style,
};
pub use toast::{
    TOAST_BOX_BASE, TOAST_CLOSE_BUTTON_SIZE, TOAST_DEFAULT_DURATION_MS, TOAST_STACK_CLASS, Toast,
    ToastButton, ToastElement, ToastEvent, ToastKind, ToastProps, ToastRecord, ToastSpec,
    ToastStore, ToastStyle, ToastText, Toaster, ToasterElement, ToasterEvent, ToasterProps,
    active_toast_count, active_toasts, effective_toast_motion, toast, toast_box_classes,
    toast_clear, toast_dismiss, toast_error, toast_icon_classes, toast_icon_color, toast_info,
    toast_loading, toast_show, toast_style, toast_success, toast_warning, toaster,
    toaster_overlay_classes, visible_toasts,
};

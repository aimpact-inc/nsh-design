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
    CardTitleProps, Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps, CheckboxStyle, Field,
    FieldContent, FieldContentElement, FieldContentProps, FieldDescription,
    FieldDescriptionElement, FieldDescriptionProps, FieldElement, FieldError, FieldErrorElement,
    FieldErrorProps, FieldGroup, FieldGroupElement, FieldGroupProps, FieldLabel, FieldLabelElement,
    FieldLabelProps, FieldLegend, FieldLegendElement, FieldLegendProps, FieldProps, FieldSet,
    FieldSetElement, FieldSetProps, ForegroundCtx, Icon, IconButton, IconButtonElement,
    IconButtonEvent, IconButtonProps, IconElement, IconProps, Input, InputElement, InputEvent,
    InputGroup, InputGroupAddon, InputGroupAddonElement, InputGroupAddonProps, InputGroupElement,
    InputGroupInput, InputGroupInputElement, InputGroupInputProps, InputGroupProps,
    InputGroupTextarea, InputGroupTextareaElement, InputProps, Label, LabelElement, LabelProps,
    METER_INDICATOR_CLASS, METER_TRACK_CLASS, Meter, MeterElement, MeterProps, MeterStyle,
    OverlayGuard, OverlayTracker, POPUP_ITEM_BASE, POPUP_ITEM_DESKTOP_MIN_HEIGHT,
    POPUP_SURFACE_BASE, PROGRESS_SEGMENTS_RAIL_CLASS, PastePayload, Progress, ProgressElement,
    ProgressProps, ProgressSegment, ProgressSegmentVariant, ProgressSegments,
    ProgressSegmentsElement, ProgressSegmentsProps, ProgressSize, ProgressStyle, ProgressTone,
    RadioGroup, RadioGroupElement, RadioGroupEvent, RadioGroupItem, RadioGroupItemElement,
    RadioGroupItemProps, RadioGroupProps, RadioGroupStyle, RadioGroupValue, RadioItemStyle,
    ResolvedProgressSegment, SWITCH_LG_HIT_SLOP, ScrollbarProp, SelectedRange, Spinner,
    SpinnerElement, SpinnerProps, StatusIcon, StatusIconElement, StatusIconProps, Switch,
    SwitchElement, SwitchEvent, SwitchProps, SwitchSize, SwitchStyle, Text, TextElement, TextProps,
    Textarea, TextareaBase, TextareaBaseElement, TextareaBaseProps, TextareaElement, TextareaProps,
    TypographyInput, TypographyInputElement, TypographyInputProps, acquire_overlay, badge, button,
    card, card_action, card_content, card_description, card_footer, card_header, card_title,
    checkbox, checkbox_box_classes, checkbox_hit_slop_for, checkbox_indicator_classes,
    checkbox_style, clamp_progress, field, field_content, field_description, field_error,
    field_group, field_label, field_legend, field_set, icon, icon_button, input, input_group,
    input_group_addon, input_group_button, input_group_input, input_group_textarea, label, meter,
    meter_style, overlay_count, overlay_open, popup_item, popup_item_for,
    popup_item_with_touch_row, popup_surface, progress, progress_indicator_classes,
    progress_segments, progress_style, progress_track_classes, provide_foreground,
    radio_disc_classes, radio_dot_classes, radio_group, radio_group_classes, radio_group_item,
    radio_group_style, radio_item_classes, radio_item_style, resolve_progress_segments,
    resolve_text_base_style, rust_overlay_count, spinner, status_icon, switch, switch_box_classes,
    switch_hit_slop, switch_style, switch_thumb_classes, switch_track_classes, text, textarea,
    textarea_base, track_overlay, typography_input, use_card_size, use_foreground,
};
pub use recipes::{
    BadgeStyle, BadgeVariant, ButtonFinish, ButtonSize, ButtonStyle, ButtonVariant, CardSize,
    CardStyle, CardVariant, FIELD_CONTENT_CLASS, FIELD_DESCRIPTION_CLASS, FIELD_GROUP_CLASS,
    FIELD_LEGEND_CLASS, FIELD_SET_CLASS, FOCUS_RING, FOCUS_WITHIN_RING, FieldOrientation,
    INPUT_GROUP_INPUT_FRAME, INPUT_GROUP_TEXTAREA_FRAME, InputGroupAddonAlign, InputSize,
    InputStyle, InputType, LABEL_TEXT_CLASS, MOTION_COLOR, MOTION_POPUP, MOTION_POPUP_HIDDEN,
    MOTION_PRESS, MOTION_THUMB, Recipes, StatusTone, TextareaStyle, badge_box, badge_foreground,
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
    provide_control_defaults, provide_ui_strings, reset_control_defaults, reset_theme,
    reset_ui_strings, set_control_defaults, set_manifest_tokens, set_ui_strings, theme_to_tokens,
    ui_strings,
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

// D2 display atoms
pub use native::{
    Alert, AlertDescription, AlertDescriptionElement, AlertDescriptionProps, AlertElement,
    AlertProps, AlertTitle, AlertTitleElement, AlertTitleProps, AlertVariantCtx, Avatar,
    AvatarElement, AvatarEvent, AvatarProps, AvatarStatus, Kbd, KbdElement, KbdProps, Skeleton,
    SkeletonElement, SkeletonProps, alert, alert_description, alert_title, avatar, kbd, skeleton,
    use_alert_variant,
};
pub use recipes::{
    ALERT_BODY_CLASS, ALERT_BOX_CLASS, ALERT_DESCRIPTION_WRAPPER_CLASS, AVATAR_IMAGE_CLASS,
    AlertStyle, AlertVariant, AvatarSize, AvatarStyle, KBD_BOX_CLASS, KBD_TEXT_CLASS, KbdStyle,
    SKELETON_BASE_CLASS, SKELETON_PULSE_CLASS, SkeletonStyle, alert_box, alert_description_classes,
    alert_description_color, alert_icon_classes, alert_icon_name, alert_style, alert_title_classes,
    alert_tone_color, avatar_box, avatar_fallback_classes, avatar_style, kbd_box, kbd_style,
    kbd_text, skeleton_class, skeleton_classes, skeleton_style,
};

// --- composite layout rows ---
pub use native::{
    Empty, EmptyContent, EmptyContentElement, EmptyContentProps, EmptyDescription,
    EmptyDescriptionElement, EmptyDescriptionProps, EmptyElement, EmptyHeader, EmptyHeaderElement,
    EmptyHeaderProps, EmptyMedia, EmptyMediaElement, EmptyMediaProps, EmptyProps, EmptyTitle,
    EmptyTitleElement, EmptyTitleProps, Item, ItemActions, ItemActionsElement, ItemActionsProps,
    ItemContent, ItemContentElement, ItemContentProps, ItemDescription, ItemDescriptionElement,
    ItemDescriptionProps, ItemElement, ItemEvent, ItemGroup, ItemGroupElement, ItemGroupProps,
    ItemHeader, ItemHeaderElement, ItemHeaderProps, ItemMedia, ItemMediaElement, ItemMediaProps,
    ItemProps, ItemSeparator, ItemSeparatorElement, ItemSeparatorProps, ItemTitle,
    ItemTitleElement, ItemTitleProps, Sidebar, SidebarContent, SidebarContentElement,
    SidebarContentProps, SidebarElement, SidebarFooter, SidebarFooterElement, SidebarFooterProps,
    SidebarGroup, SidebarGroupElement, SidebarGroupLabel, SidebarGroupLabelElement,
    SidebarGroupLabelProps, SidebarGroupProps, SidebarHeader, SidebarHeaderElement,
    SidebarHeaderProps, SidebarMenu, SidebarMenuBadge, SidebarMenuBadgeElement,
    SidebarMenuBadgeProps, SidebarMenuButton, SidebarMenuButtonElement, SidebarMenuButtonEvent,
    SidebarMenuButtonProps, SidebarMenuElement, SidebarMenuProps, SidebarProps, SidebarSeparator,
    SidebarSeparatorElement, SidebarSeparatorProps, empty, empty_content, empty_description,
    empty_header, empty_media, empty_title, item, item_actions, item_content, item_description,
    item_group, item_header, item_media, item_separator, item_title, sidebar, sidebar_content,
    sidebar_footer, sidebar_group, sidebar_group_label, sidebar_header, sidebar_menu,
    sidebar_menu_badge, sidebar_menu_button, sidebar_separator,
};

// --- d3-layout-controls ---
pub use native::{
    Collapsible, CollapsibleElement, CollapsibleEvent, CollapsibleOpen, CollapsibleProps,
    CollapsibleTrigger, CollapsibleTriggerElement, CollapsibleTriggerEvent,
    CollapsibleTriggerProps, RESIZABLE_DEFAULT_STEP, ResizableHandle, ResizableHandleElement,
    ResizableHandleEvent, ResizableHandleProps, ResizablePanel, ResizablePanelElement,
    ResizablePanelEvent, ResizablePanelGroup, ResizablePanelGroupElement, ResizablePanelGroupEvent,
    ResizablePanelGroupProps, ResizablePanelProps, ScrollArea, ScrollAreaElement, ScrollAreaEvent,
    ScrollAreaProps, Separator, SeparatorElement, SeparatorProps, Toggle, ToggleElement,
    ToggleEvent, ToggleGroup, ToggleGroupElement, ToggleGroupEvent, ToggleGroupProps,
    ToggleGroupValue, TogglePressed, ToggleProps, Tooltip, TooltipElement, TooltipEvent,
    TooltipProps, collapsible, collapsible_trigger, resizable_handle, resizable_panel,
    resizable_panel_group, scroll_area, scrollbar_theme, separator, toggle, toggle_group, tooltip,
    tooltip_bubble,
};
pub use recipes::{
    COLLAPSIBLE_BUTTON_TRIGGER_CLASS, COLLAPSIBLE_HEADING_TEXT_CLASS, CollapsibleTriggerLook,
    CollapsibleTriggerStyle, EMPTY_BOX_CLASS, ItemSize, ItemVariant, RESIZABLE_GROUP_CLASS,
    ResizableDirection, ResizableStyle, SCROLL_AREA_CLASS, SCROLLBAR_HORIZONTAL_CLASS,
    SCROLLBAR_THUMB_CLASS, SCROLLBAR_VERTICAL_CLASS, SEPARATOR_HORIZONTAL_CLASS,
    SEPARATOR_VERTICAL_CLASS, ScrollAreaStyle, SeparatorOrientation, SeparatorStyle,
    SidebarMenuButtonSize, TOOLTIP_BOX_BASE, TOOLTIP_SHORTCUT_CLASS, TOOLTIP_TEXT_CLASS,
    ToggleGroupMode, ToggleGroupStyle, ToggleSize, ToggleStyle, ToggleVariant,
    collapsible_chevron_classes, collapsible_heading_trigger_classes, collapsible_trigger_style,
    empty_box, empty_media_box, item_box, item_media_box, resizable_handle_classes,
    resizable_handle_grip_classes, resizable_quiet_handle_classes, resizable_style,
    scroll_area_style, separator_classes, separator_style, sidebar_menu_button_box,
    sidebar_menu_button_text, toggle_box_classes, toggle_foreground, toggle_group_classes,
    toggle_group_style, toggle_style, toggle_text_classes, tooltip_box, tooltip_shortcut,
    tooltip_style, tooltip_text,
};

// --- d4-modals ---
pub use native::{
    AlertDialog, AlertDialogAction, AlertDialogAnswer, AlertDialogInput, AlertDialogOptions,
    AlertDialogPresentation, AlertDialogResult, AlertDialogRole, Dialog, DialogApi, DialogBody,
    DialogBodyElement, DialogBodyProps, DialogCtx, DialogDescription, DialogDescriptionElement,
    DialogDescriptionProps, DialogElement, DialogEvent, DialogFooter, DialogFooterElement,
    DialogFooterProps, DialogHeader, DialogHeaderElement, DialogHeaderProps, DialogProps,
    DialogTitle, DialogTitleElement, DialogTitleProps, InitialFocus, ModalLayer, ModalLayerElement,
    ModalLayerEvent, ModalLayerProps, ReturnFocus, Sheet, SheetApi, SheetContent,
    SheetContentElement, SheetContentProps, SheetCtx, SheetDescription, SheetDescriptionElement,
    SheetDescriptionProps, SheetElement, SheetEvent, SheetFooter, SheetFooterElement,
    SheetFooterProps, SheetHeader, SheetHeaderElement, SheetHeaderProps, SheetProps, SheetTitle,
    SheetTitleElement, SheetTitleProps, alert_dialog, dialog, dialog_body, dialog_description,
    dialog_footer, dialog_header, dialog_title, modal_layer, sheet, sheet_content,
    sheet_description, sheet_footer, sheet_header, sheet_title, show_alert_dialog, use_dialog_ctx,
    use_sheet_ctx,
};
pub use recipes::{
    DIALOG_BODY_CLASS, DIALOG_BODY_TEXT_CLASS, DIALOG_CLOSE_ICON_SIZE, DIALOG_CLOSE_WRAPPER_CLASS,
    DIALOG_DESCRIPTION_CLASS, DIALOG_FOOTER_CLASS, DIALOG_HEADER_CLASS, DIALOG_LAYER_BASE_CLASS,
    DIALOG_LAYER_MOBILE_SAFE_AREA, DIALOG_PANEL_CLASS, DIALOG_TITLE_BASE_CLASS, DialogStyle,
    MODAL_LAYER_BASE_CLASS, MODAL_SCRIM_BASE_CLASS, MODAL_SCRIM_FALLBACK_CLASS, MODAL_SCRIM_TOKEN,
    ModalRole, SHEET_CLOSE_ICON_SIZE, SHEET_CLOSE_WRAPPER_BASE_CLASS, SHEET_CONTENT_CLASS,
    SHEET_DESCRIPTION_CLASS, SHEET_FOOTER_CLASS, SHEET_HEADER_CLASS, SHEET_PANEL_BASE_CLASS,
    SHEET_TITLE_BASE_CLASS, SheetSide, SheetStyle, active_modal_scrim_classes, dialog_animation,
    dialog_animation_for, dialog_layer_classes, dialog_panel_classes, dialog_style,
    dialog_title_classes, modal_layer_classes, modal_scrim_classes, sheet_close_safe_area_classes,
    sheet_close_wrapper_classes, sheet_layer_classes, sheet_panel_classes, sheet_safe_area_classes,
    sheet_side_panel_classes, sheet_style, sheet_title_classes,
};

#[native_module("nsh-design/native")]
fn native(registry: &mut Registry) {
    registry.module::<DesignRuntime>();
    registry.module::<Recipes>();
    registry.module::<OverlayTracker>();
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
    registry.register::<Checkbox>();
    registry.register::<RadioGroup>();
    registry.register::<RadioGroupItem>();
    registry.register::<Switch>();
    registry.register::<Progress>();
    registry.register::<ProgressSegments>();
    registry.register::<Meter>();
    // D2 display atoms
    registry.register::<Alert>();
    registry.register::<AlertTitle>();
    registry.register::<AlertDescription>();
    registry.register::<Avatar>();
    registry.register::<Kbd>();
    registry.register::<Skeleton>();
    // --- d3-select-tabs ---
    registry.register::<Select>();
    registry.register::<Tabs>();
    registry.register::<TabsList>();
    registry.register::<TabsTrigger>();
    registry.register::<TabsContent>();
    // --- d3-layout-controls ---
    registry.register::<Tooltip>();
    registry.register::<Separator>();
    registry.register::<Toggle>();
    registry.register::<ToggleGroup>();
    registry.register::<Collapsible>();
    registry.register::<CollapsibleTrigger>();
    registry.register::<ResizablePanelGroup>();
    registry.register::<ResizablePanel>();
    registry.register::<ResizableHandle>();
    registry.register::<ScrollArea>();
    // --- d4-modals ---
    registry.register::<ModalLayer>();
    registry.register::<Dialog>();
    registry.register::<DialogHeader>();
    registry.register::<DialogTitle>();
    registry.register::<DialogDescription>();
    registry.register::<DialogFooter>();
    registry.register::<DialogBody>();
    registry.register::<Sheet>();
    registry.register::<SheetHeader>();
    registry.register::<SheetTitle>();
    registry.register::<SheetDescription>();
    registry.register::<SheetContent>();
    registry.register::<SheetFooter>();
    // --- d4-popups-toast ---
    registry.module::<ToastStore>();
    registry.register::<Popover>();
    registry.register::<DropdownMenu>();
    registry.register::<ContextMenu>();
    registry.register::<DropdownMenuItem>();
    registry.register::<DropdownMenuCheckboxItem>();
    registry.register::<DropdownMenuItemContent>();
    registry.register::<DropdownMenuItemIndicator>();
    registry.register::<DropdownMenuLabel>();
    registry.register::<DropdownMenuSeparator>();
    registry.register::<DropdownMenuShortcut>();
    registry.register::<DropdownMenuSub>();
    registry.register::<HoverCard>();
    registry.register::<Toast>();
    registry.register::<Toaster>();
    // --- d6-inputs ---
    registry.register::<Slider>();
    registry.register::<NumberInput>();
    // --- d6-navigation ---
    registry.register::<Accordion>();
    registry.register::<AccordionItem>();
    registry.register::<Pagination>();
    registry.register::<Breadcrumb>();
    // --- d7-display ---
    registry.register::<Rating>();
    registry.register::<ProgressCircle>();
    registry.register::<Stepper>();
    registry.register::<Tag>();
    registry.register::<DescriptionList>();
    registry.register::<Link>();
    registry.register::<CopyButton>();
    // --- d7-overlays ---
    registry.register::<ConfirmDialog>();
    registry.register::<OtpInput>();
    registry.register::<Toolbar>();
    registry.register::<ToolbarGroup>();
    registry.register::<ToolbarSeparator>();
    registry.register::<ToolbarButton>();
    registry.register::<ToolbarToggle>();
    registry.register::<Carousel>();
    registry.register::<CarouselItem>();
    // --- d7-pickers ---
    registry.register::<Calendar>();
    registry.register::<DatePicker>();
    registry.register::<TimeField>();
    registry.register::<Combobox>();
    registry.register::<Command>();
    registry.register::<CommandDialog>();
    registry.register::<Tree>();
    registry.register::<ColorPicker>();
}

// --- d3-select-tabs ---
pub use native::{
    OpenChangeReason, SELECT_GROUP_CLASS, SELECT_LIST_CLASS, Select,
    SelectElement, SelectEntry,
    SelectEvent, SelectGroup, SelectItem, SelectOption, SelectProps, SelectSize, SelectStyle,
    SelectValue, TABS_CONTENT_CLASS, TABS_ROOT_CLASS, TabStyle, Tabs, TabsContent,
    TabsContentElement, TabsContentProps, TabsElement, TabsEvent, TabsList, TabsListElement,
    TabsListProps, TabsListVariant, TabsListVariantCtx, TabsProps, TabsStyle, TabsTrigger,
    TabsTriggerElement, TabsTriggerEvent, TabsTriggerProps, TabsValue, format_select_title, select,
    select_item_classes, select_popup_classes, select_style, select_trigger_classes,
    select_trigger_text_classes, select_trigger_title, tab_style, tabs, tabs_content,
    tabs_indicator_classes, tabs_list, tabs_list_classes, tabs_style, tabs_trigger,
    tabs_trigger_classes, tabs_trigger_foreground, tabs_trigger_text_classes,
    use_tabs_list_variant,
};

// --- d4-popups-toast ---
pub use native::{
    ContextMenu, ContextMenuCheckboxItem, ContextMenuCheckboxItemElement,
    ContextMenuCheckboxItemProps, ContextMenuElement, ContextMenuEvent, ContextMenuItem,
    ContextMenuItemElement, ContextMenuItemProps, ContextMenuLabel, ContextMenuLabelElement,
    ContextMenuLabelProps, ContextMenuProps, ContextMenuSeparator, ContextMenuSeparatorElement,
    ContextMenuShortcut, ContextMenuShortcutElement, ContextMenuShortcutProps, ContextMenuSub,
    ContextMenuSubElement, ContextMenuSubEvent, ContextMenuSubProps, DropdownMenu,
    DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement, DropdownMenuCheckboxItemProps,
    DropdownMenuElement, DropdownMenuEvent, DropdownMenuItem, DropdownMenuItemContent,
    DropdownMenuItemContentElement, DropdownMenuItemContentProps, DropdownMenuItemElement,
    DropdownMenuItemIndicator, DropdownMenuItemIndicatorElement, DropdownMenuItemIndicatorProps,
    DropdownMenuItemProps, DropdownMenuLabel, DropdownMenuLabelElement, DropdownMenuLabelProps,
    DropdownMenuProps, DropdownMenuSeparator, DropdownMenuSeparatorElement,
    DropdownMenuSeparatorProps, DropdownMenuShortcut, DropdownMenuShortcutElement,
    DropdownMenuShortcutProps, DropdownMenuSub, DropdownMenuSubElement, DropdownMenuSubEvent,
    DropdownMenuSubProps, HOVER_CARD_CONTENT_BASE, HOVER_CARD_DEFAULT_CLOSE_DELAY_MS,
    HOVER_CARD_DEFAULT_OFFSET, HOVER_CARD_DEFAULT_OPEN_DELAY_MS, HoverCard, HoverCardElement,
    HoverCardEvent, HoverCardProps, HoverCardStyle, MENU_DEFAULT_OFFSET, MENU_INDICATOR_CLASS,
    MENU_ITEM_DESTRUCTIVE_CLASS, MENU_POPUP_BASE, MENU_SEPARATOR_CLASS, MENU_SHORTCUT_CLASS,
    MenuCheckIndicator, MenuItemEvent, MenuItemVariant, MenuStyle, POPOVER_CONTENT_BASE,
    POPOVER_DEFAULT_OFFSET, Popover, PopoverElement, PopoverEvent, PopoverProps, PopoverStyle,
    TOAST_BOX_BASE, TOAST_CLOSE_BUTTON_SIZE, TOAST_DEFAULT_DURATION_MS, TOAST_STACK_CLASS, Toast,
    ToastButton, ToastElement, ToastEvent, ToastKind, ToastProps, ToastRecord, ToastSpec,
    ToastStore, ToastStyle, ToastText, Toaster, ToasterElement, ToasterEvent, ToasterProps,
    active_toast_count, active_toasts, context_menu, context_menu_checkbox_item, context_menu_item,
    context_menu_label, context_menu_separator, context_menu_shortcut, context_menu_sub,
    dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_label,
    dropdown_menu_separator, dropdown_menu_shortcut, dropdown_menu_sub, effective_toast_motion,
    hover_card, hover_card_popup_classes, hover_card_style, menu_item_classes, menu_popup_classes,
    menu_style, menu_sub_trigger_classes, popover, popover_popup_classes, popover_style, toast,
    toast_box_classes, toast_clear, toast_dismiss, toast_error, toast_icon_classes,
    toast_icon_color, toast_info, toast_loading, toast_show, toast_style, toast_success,
    toast_warning, toaster, toaster_overlay_classes, visible_toasts,
};

// --- d6-inputs ---
pub use native::{
    NUMBER_INPUT_AFFIX_CLASS, NUMBER_INPUT_CONTROLS_CLASS, NumberInput, NumberInputElement,
    NumberInputEvent, NumberInputProps, SLIDER_RANGE_CLASS, Slider, SliderElement, SliderEvent,
    SliderProps, SliderStyle, SliderValue, number_input, number_input_box,
    number_input_button_classes, number_input_text_classes, slider, slider_indicator_classes,
    slider_style, slider_thumb_classes, slider_track_classes,
};

// --- d6-navigation ---
pub use native::{
    ACCORDION_CONTENT_CLASS, ACCORDION_ITEM_CLASS, ACCORDION_TITLE_CLASS, Accordion,
    AccordionElement, AccordionEvent, AccordionItem, AccordionItemElement, AccordionItemProps,
    AccordionProps, BREADCRUMB_PAGE_CLASS, BREADCRUMB_SEPARATOR_CLASS, Breadcrumb,
    BreadcrumbElement, BreadcrumbEvent, BreadcrumbProps, Pagination, PaginationElement,
    PaginationEvent, PaginationProps, accordion, accordion_chevron_classes, accordion_item,
    accordion_trigger_classes, breadcrumb, breadcrumb_link_classes, pagination,
    pagination_item_classes,
};

// --- d7-display ---
pub use native::{
    COPY_BUTTON_COPIED_FOR, CopyButton, CopyButtonElement, CopyButtonEvent, CopyButtonProps,
    DESCRIPTION_LIST_LABEL_CLASS, DESCRIPTION_LIST_VALUE_CLASS, DescriptionList,
    DescriptionListElement, DescriptionListItem, DescriptionListLayout, DescriptionListProps,
    Link, LinkElement, LinkEvent, LinkOpenWith, LinkProps, LinkVariant,
    PROGRESS_CIRCLE_ARC_CLASS, PROGRESS_CIRCLE_TRACK_CLASS, ProgressCircle,
    ProgressCircleElement, ProgressCircleProps, ProgressCircleSize, Rating, RatingElement,
    RatingEvent, RatingProps, RatingSize, STEPPER_DESCRIPTION_CLASS, StepState, Stepper,
    StepperElement, StepperEvent, StepperItem, StepperProps, Tag, TagElement, TagEvent, TagProps,
    TagVariant, copy_button, copy_button_icon, description_list, description_list_classes,
    description_list_columns, description_list_item_classes, description_list_label_classes,
    link, link_classes, progress_circle, progress_circle_arc, progress_circle_spin_classes,
    rating, rating_classes, rating_press_value, rating_star_classes, rating_value_text, stepper,
    stepper_marker_classes, stepper_separator_classes, stepper_step_classes, stepper_step_label,
    stepper_title_classes, tag, tag_classes, tag_close_classes,
};

// --- d7-overlays ---
pub use native::{
    CAROUSEL_CONTENT_CLASS, CAROUSEL_DOT_MARK_CLASS, CAROUSEL_DOTS_CLASS, CAROUSEL_ITEM_CLASS,
    Carousel, CarouselElement, CarouselEvent, CarouselItem, CarouselItemElement,
    CarouselItemProps, CarouselProps, ConfirmDialog, ConfirmDialogElement, ConfirmDialogEvent,
    ConfirmDialogProps, ConfirmDialogVariant, OTP_CARET_CLASS, OTP_CELL_GAP, OTP_CELL_SIZE,
    OTP_GROUP_CLASS, OTP_GROUP_GAP, OTP_SEPARATOR_CLASS, OtpInput, OtpInputElement,
    OtpInputEvent, OtpInputProps, OtpInputValidationType, Toolbar, ToolbarButton,
    ToolbarButtonElement, ToolbarButtonEvent, ToolbarButtonProps, ToolbarElement, ToolbarGroup,
    ToolbarGroupElement, ToolbarGroupProps, ToolbarProps, ToolbarSeparator,
    ToolbarSeparatorElement, ToolbarSeparatorProps, ToolbarToggle, ToolbarToggleElement,
    ToolbarToggleEvent, ToolbarToggleProps, carousel, carousel_control_classes,
    carousel_dot_classes, carousel_item, confirm_dialog, otp_cell_classes, otp_input,
    otp_root_classes, otp_separator_offset, toolbar, toolbar_button, toolbar_classes,
    toolbar_group, toolbar_item_classes, toolbar_separator, toolbar_separator_classes,
    toolbar_toggle,
};

// --- d7-pickers ---
pub use native::{
    CALENDAR_BODY_CLASS, CALENDAR_CLASS, CALENDAR_HEADER_CLASS, CALENDAR_MONTH_CLASS,
    CALENDAR_MONTH_NAMES, CALENDAR_WEEKDAY_CLASS, CALENDAR_WEEKDAY_NAMES,
    COLOR_PICKER_AREA_CLASS, COLOR_PICKER_CLASS, COLOR_PICKER_PANEL_CLASS,
    COLOR_PICKER_PREVIEW_CLASS, COLOR_PICKER_THUMB_CLASS, COLOR_PICKER_TRACK_CLASS,
    COMBOBOX_EMPTY_CLASS, COMBOBOX_LIST_CLASS, COMMAND_CLASS, COMMAND_EMPTY_CLASS,
    COMMAND_GROUP_CLASS, COMMAND_LIST_CLASS, COMMAND_SEARCH_BAR_CLASS, COMMAND_SEPARATOR_CLASS,
    Calendar, CalendarElement, CalendarEntry, CalendarEvent, CalendarItemKind, CalendarMonth,
    CalendarProps, CalendarValue, ColorChannel, ColorFormat, ColorPicker, ColorPickerElement,
    ColorPickerEvent, ColorPickerProps, ColorSpace, Combobox, ComboboxElement, ComboboxEvent,
    ComboboxProps, Command, CommandDialog, CommandDialogElement, CommandDialogEvent,
    CommandDialogProps, CommandElement, CommandEntry, CommandEvent, CommandGroup, CommandItem,
    CommandProps, DATE_PICKER_DEFAULT_FORMAT, DATE_PICKER_TRIGGER_CLASS, Date, DatePicker,
    DatePickerElement, DatePickerEvent, DatePickerProps, DatePickerValue, DateRangePreset,
    DateTime, HourCycle, Matcher, PickedDate, TIME_FIELD_SEGMENT_CLASS,
    TIME_FIELD_SEPARATOR_CLASS, TREE_GUIDE_CLASS, TREE_GUIDE_LINE_CLASS, TREE_INDENT,
    TREE_LIST_CLASS, TimeField, TimeFieldElement, TimeFieldEvent, TimeFieldProps, TimeOfDay,
    TimePrecision, Tree, TreeElement, TreeEntry, TreeEvent, TreeItem, TreeProps, calendar,
    calendar_caption_classes, calendar_day_classes, calendar_item_classes, calendar_item_content,
    calendar_matcher, calendar_nav_classes, calendar_picker_item_classes, color_picker,
    color_picker_field_classes, color_picker_swatch_classes, combobox, combobox_box,
    combobox_button_classes, combobox_input_classes, combobox_popup_classes, command,
    command_dialog, command_item_classes, command_item_content, command_search_classes,
    date_picker, date_picker_box, date_picker_clear_classes, date_picker_popup_classes,
    date_picker_preset_classes, date_picker_text_classes, format_picked_date, time_field,
    time_field_box, tree, tree_chevron_classes, tree_item_classes, tree_item_content,
};

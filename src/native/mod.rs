//! Native Rust controls for `nsh-design` (D1 vertical slice).

use nsh_core::prelude::*;

/// Wraps only raw JS text runs (such as `<Button>Save</Button>`) in a bare `text("")` so they
/// render inside a container view and inherit its text classes. Explicit `Text` elements and all
/// other child views pass through unwrapped so `testID`, `role`, and custom classes stay intact.
pub(crate) fn wrap_string_child(child: Child, _at: Position) -> AnyElement {
    if child.__is_string() {
        nsh_core::prelude::text("").child(child).into_element()
    } else {
        child.into_element()
    }
}

pub mod badge;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod field;
pub mod foreground;
pub mod icon;
mod icon_motion;
pub mod input;
#[cfg(feature = "kubai")]
mod kubai;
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

// --- d3-select-tabs ---
pub mod select;
pub mod tabs;

pub use select::{
    OpenChangeReason, SELECT_GROUP_CLASS, SELECT_LIST_CLASS, Select,
    SelectElement, SelectEntry,
    SelectEvent, SelectGroup, SelectItem, SelectOption, SelectProps, SelectSize, SelectStyle,
    SelectValue, format_select_title, select, select_item_classes, select_popup_classes,
    select_style, select_trigger_classes, select_trigger_text_classes, select_trigger_title,
};
pub use tabs::{
    TABS_CONTENT_CLASS, TABS_ROOT_CLASS, TabStyle, Tabs, TabsContent, TabsContentElement,
    TabsContentProps, TabsElement, TabsEvent, TabsList, TabsListElement, TabsListProps,
    TabsListVariant, TabsListVariantCtx, TabsProps, TabsStyle, TabsTrigger, TabsTriggerElement,
    TabsTriggerEvent, TabsTriggerProps, TabsValue, tab_style, tabs, tabs_content,
    tabs_indicator_classes, tabs_list, tabs_list_classes, tabs_style, tabs_trigger,
    tabs_trigger_classes, tabs_trigger_foreground, tabs_trigger_text_classes,
    use_tabs_list_variant,
};

// --- d3-layout-controls ---
pub mod collapsible;
pub mod resizable;
pub mod scroll_area;
pub mod separator;
pub mod toggle;
pub mod tooltip;

pub use collapsible::{
    Collapsible, CollapsibleElement, CollapsibleEvent, CollapsibleOpen, CollapsibleProps,
    CollapsibleTrigger, CollapsibleTriggerElement, CollapsibleTriggerEvent,
    CollapsibleTriggerProps, collapsible, collapsible_trigger,
};
pub use resizable::{
    RESIZABLE_DEFAULT_STEP, ResizableHandle, ResizableHandleElement, ResizableHandleEvent,
    ResizableHandleProps, ResizablePanel, ResizablePanelElement, ResizablePanelEvent,
    ResizablePanelGroup, ResizablePanelGroupElement, ResizablePanelGroupEvent,
    ResizablePanelGroupProps, ResizablePanelProps, resizable_handle, resizable_panel,
    resizable_panel_group,
};
pub use scroll_area::{
    ScrollArea, ScrollAreaElement, ScrollAreaEvent, ScrollAreaProps, scroll_area, scrollbar_theme,
};
pub use separator::{Separator, SeparatorElement, SeparatorProps, separator};
pub use toggle::{
    Toggle, ToggleElement, ToggleEvent, ToggleGroup, ToggleGroupElement, ToggleGroupEvent,
    ToggleGroupProps, ToggleGroupValue, TogglePressed, ToggleProps, toggle, toggle_group,
};
pub use tooltip::{Tooltip, TooltipElement, TooltipEvent, TooltipProps, tooltip, tooltip_bubble};

// --- d4-modals ---
pub mod dialog;
pub mod modal;
pub mod sheet;

pub use dialog::{
    AlertDialog, AlertDialogAction, AlertDialogAnswer, AlertDialogInput, AlertDialogOptions,
    AlertDialogPresentation, AlertDialogResult, AlertDialogRole, Dialog, DialogApi, DialogBody,
    DialogBodyElement, DialogBodyProps, DialogCtx, DialogDescription, DialogDescriptionElement,
    DialogDescriptionProps, DialogElement, DialogEvent, DialogFooter, DialogFooterElement,
    DialogFooterProps, DialogHeader, DialogHeaderElement, DialogHeaderProps, DialogProps,
    DialogTitle, DialogTitleElement, DialogTitleProps, alert_dialog, dialog, dialog_body,
    dialog_description, dialog_footer, dialog_header, dialog_title, show_alert_dialog,
    use_dialog_ctx,
};
pub use modal::{
    InitialFocus, ModalLayer, ModalLayerElement, ModalLayerEvent, ModalLayerProps, ReturnFocus,
    modal_layer,
};
pub use sheet::{
    Sheet, SheetApi, SheetContent, SheetContentElement, SheetContentProps, SheetCtx,
    SheetDescription, SheetDescriptionElement, SheetDescriptionProps, SheetElement, SheetEvent,
    SheetFooter, SheetFooterElement, SheetFooterProps, SheetHeader, SheetHeaderElement,
    SheetHeaderProps, SheetProps, SheetTitle, SheetTitleElement, SheetTitleProps, sheet,
    sheet_content, sheet_description, sheet_footer, sheet_header, sheet_title, use_sheet_ctx,
};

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
    DropdownMenuElement, DropdownMenuEvent, DropdownMenuItem, DropdownMenuItemContent,
    DropdownMenuItemContentElement, DropdownMenuItemContentProps, DropdownMenuItemElement,
    DropdownMenuItemIndicator, DropdownMenuItemIndicatorElement, DropdownMenuItemIndicatorProps,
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

// --- d6-inputs ---
pub mod number_input;
pub mod slider;

pub use number_input::{
    NUMBER_INPUT_AFFIX_CLASS, NUMBER_INPUT_CONTROLS_CLASS, NumberInput, NumberInputElement,
    NumberInputEvent, NumberInputProps, number_input, number_input_box,
    number_input_button_classes, number_input_text_classes,
};
pub use slider::{
    SLIDER_RANGE_CLASS, Slider, SliderElement, SliderEvent, SliderProps, SliderStyle, SliderValue,
    slider, slider_indicator_classes, slider_style, slider_thumb_classes, slider_track_classes,
};

// --- d6-navigation ---
pub mod accordion;
pub mod breadcrumb;
pub mod pagination;

pub use accordion::{
    ACCORDION_CONTENT_CLASS, ACCORDION_ITEM_CLASS, ACCORDION_TITLE_CLASS, Accordion,
    AccordionElement, AccordionEvent, AccordionItem, AccordionItemElement, AccordionItemProps,
    AccordionProps, accordion, accordion_chevron_classes, accordion_item,
    accordion_trigger_classes,
};
pub use breadcrumb::{
    BREADCRUMB_PAGE_CLASS, BREADCRUMB_SEPARATOR_CLASS, Breadcrumb, BreadcrumbElement,
    BreadcrumbEvent, BreadcrumbProps, breadcrumb, breadcrumb_link_classes,
};
pub use pagination::{
    Pagination, PaginationElement, PaginationEvent, PaginationProps, pagination,
    pagination_item_classes,
};

// --- d7-display ---
pub mod copy_button;
pub mod description_list;
pub mod link;
pub mod progress_circle;
pub mod rating;
pub mod stepper;
pub mod tag;

pub use copy_button::{
    COPY_BUTTON_COPIED_FOR, CopyButton, CopyButtonElement, CopyButtonEvent, CopyButtonProps,
    copy_button, copy_button_icon,
};
pub use description_list::{
    DESCRIPTION_LIST_LABEL_CLASS, DESCRIPTION_LIST_VALUE_CLASS, DescriptionList,
    DescriptionListElement, DescriptionListItem, DescriptionListLayout, DescriptionListProps,
    description_list, description_list_classes, description_list_columns,
    description_list_item_classes, description_list_label_classes,
};
pub use link::{
    Link, LinkElement, LinkEvent, LinkOpenWith, LinkProps, LinkVariant, link, link_classes,
};
pub use progress_circle::{
    PROGRESS_CIRCLE_ARC_CLASS, PROGRESS_CIRCLE_TRACK_CLASS, ProgressCircle,
    ProgressCircleElement, ProgressCircleProps, ProgressCircleSize, progress_circle,
    progress_circle_arc, progress_circle_spin_classes,
};
pub use rating::{
    Rating, RatingElement, RatingEvent, RatingProps, RatingSize, rating, rating_classes,
    rating_press_value, rating_star_classes, rating_value_text,
};
pub use stepper::{
    STEPPER_DESCRIPTION_CLASS, StepState, Stepper, StepperElement, StepperEvent, StepperItem,
    StepperProps, stepper, stepper_marker_classes, stepper_separator_classes,
    stepper_step_classes, stepper_step_label, stepper_title_classes,
};
pub use tag::{
    Tag, TagElement, TagEvent, TagProps, TagVariant, tag, tag_classes, tag_close_classes,
};

// --- d7-overlays ---
pub mod carousel;
pub mod confirm_dialog;
pub mod otp_input;
pub mod toolbar;

pub use carousel::{
    CAROUSEL_CONTENT_CLASS, CAROUSEL_DOT_MARK_CLASS, CAROUSEL_DOTS_CLASS, CAROUSEL_ITEM_CLASS,
    Carousel, CarouselElement, CarouselEvent, CarouselItem, CarouselItemElement,
    CarouselItemProps, CarouselProps, carousel, carousel_control_classes, carousel_dot_classes,
    carousel_item,
};
pub use confirm_dialog::{
    ConfirmDialog, ConfirmDialogElement, ConfirmDialogEvent, ConfirmDialogProps,
    ConfirmDialogVariant, confirm_dialog,
};
pub use otp_input::{
    OTP_CARET_CLASS, OTP_CELL_GAP, OTP_CELL_SIZE, OTP_GROUP_CLASS, OTP_GROUP_GAP,
    OTP_SEPARATOR_CLASS, OtpInput, OtpInputElement, OtpInputEvent, OtpInputProps,
    OtpInputValidationType, otp_cell_classes, otp_input, otp_root_classes, otp_separator_offset,
};
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarButtonElement, ToolbarButtonEvent, ToolbarButtonProps,
    ToolbarElement, ToolbarGroup, ToolbarGroupElement, ToolbarGroupProps, ToolbarProps,
    ToolbarSeparator, ToolbarSeparatorElement, ToolbarSeparatorProps, ToolbarToggle,
    ToolbarToggleElement, ToolbarToggleEvent, ToolbarToggleProps, toolbar, toolbar_button,
    toolbar_classes, toolbar_group, toolbar_item_classes, toolbar_separator,
    toolbar_separator_classes, toolbar_toggle,
};

// --- d7-pickers ---
pub mod calendar;
pub mod color_picker;
pub mod combobox;
pub mod command;
pub mod date_picker;
pub mod time_field;
pub mod tree;

pub use calendar::{
    CALENDAR_BODY_CLASS, CALENDAR_CLASS, CALENDAR_HEADER_CLASS, CALENDAR_MONTH_CLASS,
    CALENDAR_MONTH_NAMES, CALENDAR_WEEKDAY_CLASS, CALENDAR_WEEKDAY_NAMES, Calendar,
    CalendarElement, CalendarEntry, CalendarEvent, CalendarItemKind, CalendarMonth, CalendarProps,
    CalendarValue, Date, Matcher, calendar, calendar_caption_classes, calendar_day_classes,
    calendar_item_classes, calendar_item_content, calendar_matcher, calendar_nav_classes,
    calendar_picker_item_classes,
};
pub use color_picker::{
    COLOR_PICKER_AREA_CLASS, COLOR_PICKER_CLASS, COLOR_PICKER_PANEL_CLASS,
    COLOR_PICKER_PREVIEW_CLASS, COLOR_PICKER_THUMB_CLASS, COLOR_PICKER_TRACK_CLASS, ColorChannel,
    ColorFormat, ColorPicker, ColorPickerElement, ColorPickerEvent, ColorPickerProps, ColorSpace,
    color_picker, color_picker_field_classes, color_picker_swatch_classes,
};
pub use combobox::{
    COMBOBOX_EMPTY_CLASS, COMBOBOX_LIST_CLASS, Combobox, ComboboxElement, ComboboxEvent,
    ComboboxProps, combobox, combobox_box, combobox_button_classes, combobox_input_classes,
    combobox_popup_classes,
};
pub use command::{
    COMMAND_CLASS, COMMAND_EMPTY_CLASS, COMMAND_GROUP_CLASS, COMMAND_LIST_CLASS,
    COMMAND_SEARCH_BAR_CLASS, COMMAND_SEPARATOR_CLASS, Command, CommandDialog,
    CommandDialogElement, CommandDialogEvent, CommandDialogProps, CommandElement, CommandEntry,
    CommandEvent, CommandGroup, CommandItem, CommandProps, command, command_dialog,
    command_item_classes, command_item_content, command_search_classes,
};
pub use date_picker::{
    DATE_PICKER_DEFAULT_FORMAT, DATE_PICKER_TRIGGER_CLASS, DatePicker, DatePickerElement,
    DatePickerEvent, DatePickerProps, DatePickerValue, DateRangePreset, DateTime, HourCycle,
    PickedDate, TimePrecision, date_picker, date_picker_box, date_picker_clear_classes,
    date_picker_popup_classes, date_picker_preset_classes, date_picker_text_classes,
    format_picked_date,
};
pub use time_field::{
    TIME_FIELD_SEGMENT_CLASS, TIME_FIELD_SEPARATOR_CLASS, TimeField, TimeFieldElement,
    TimeFieldEvent, TimeFieldProps, TimeOfDay, time_field, time_field_box,
};
pub use tree::{
    TREE_GUIDE_CLASS, TREE_GUIDE_LINE_CLASS, TREE_INDENT, TREE_LIST_CLASS, Tree, TreeElement,
    TreeEntry, TreeEvent, TreeItem, TreeProps, tree, tree_chevron_classes, tree_item_classes,
    tree_item_content,
};

// --- composite layout rows (Rust twins of the TSX `Item*`, `Empty*`, `Sidebar*` parts) ---
pub mod empty;
pub mod item;
pub mod sidebar;

pub use empty::{
    Empty, EmptyContent, EmptyContentElement, EmptyContentProps, EmptyDescription,
    EmptyDescriptionElement, EmptyDescriptionProps, EmptyElement, EmptyHeader, EmptyHeaderElement,
    EmptyHeaderProps, EmptyMedia, EmptyMediaElement, EmptyMediaProps, EmptyProps, EmptyTitle,
    EmptyTitleElement, EmptyTitleProps, empty, empty_content, empty_description, empty_header,
    empty_media, empty_title,
};
pub use item::{
    Item, ItemActions, ItemActionsElement, ItemActionsProps, ItemContent, ItemContentElement,
    ItemContentProps, ItemDescription, ItemDescriptionElement, ItemDescriptionProps, ItemElement,
    ItemEvent, ItemGroup, ItemGroupElement, ItemGroupProps, ItemHeader, ItemHeaderElement,
    ItemHeaderProps, ItemMedia, ItemMediaElement, ItemMediaProps, ItemProps, ItemSeparator,
    ItemSeparatorElement, ItemSeparatorProps, ItemTitle, ItemTitleElement, ItemTitleProps, item,
    item_actions, item_content, item_description, item_group, item_header, item_media,
    item_separator, item_title,
};
pub use sidebar::{
    Sidebar, SidebarContent, SidebarContentElement, SidebarContentProps, SidebarElement,
    SidebarFooter, SidebarFooterElement, SidebarFooterProps, SidebarGroup, SidebarGroupElement,
    SidebarGroupLabel, SidebarGroupLabelElement, SidebarGroupLabelProps, SidebarGroupProps,
    SidebarHeader, SidebarHeaderElement, SidebarHeaderProps, SidebarMenu, SidebarMenuBadge,
    SidebarMenuBadgeElement, SidebarMenuBadgeProps, SidebarMenuButton, SidebarMenuButtonElement,
    SidebarMenuButtonEvent, SidebarMenuButtonProps, SidebarMenuElement, SidebarMenuProps,
    SidebarProps, SidebarSeparator, SidebarSeparatorElement, SidebarSeparatorProps, sidebar,
    sidebar_content, sidebar_footer, sidebar_group, sidebar_group_label, sidebar_header,
    sidebar_menu, sidebar_menu_badge, sidebar_menu_button, sidebar_separator,
};

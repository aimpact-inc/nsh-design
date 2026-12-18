//! Native Rust `ColorPicker` built on `nsh_base`'s color picker parts: a saturation and brightness
//! area, a hue slider (and an alpha slider), a preview swatch beside a hex field, and preset
//! swatches, after gpui-kit's look, over NSH's behavior (drags, arrow keys, typed colors, screen
//! readers).

use nsh_core::prelude::*;

pub use nsh_base::{ColorChannel, ColorFormat, ColorSpace};

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, InputSize, MOTION_COLOR, cn, field_text, input_box};

/// Classes of the whole picker: its parts stacked.
pub const COLOR_PICKER_CLASS: &str = "w-full gap-3";

/// Classes of the saturation and brightness area.
pub const COLOR_PICKER_AREA_CLASS: &str = "h-36 w-full";

/// Classes of the area's panel, clipped to its corners.
pub const COLOR_PICKER_PANEL_CLASS: &str = "rounded-md";

/// Classes of the area's and the sliders' thumbs: white-ringed circles, the keyboard's ring.
pub const COLOR_PICKER_THUMB_CLASS: &str = "size-4 rounded-full border-2 border-white shadow-md focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// Classes of a slider's track.
pub const COLOR_PICKER_TRACK_CLASS: &str = "h-3 w-full rounded-full";

/// Classes of the preview swatch beside the field.
pub const COLOR_PICKER_PREVIEW_CLASS: &str = "size-8 shrink-0 rounded-md border border-border";

/// Classes of the hex (or other format's) field: `Input`'s 32 pt frame, monospaced.
pub fn color_picker_field_classes() -> String {
    cn(&[
        "min-w-0 flex-1",
        &input_box(InputSize::Sm, false),
        &field_text(true),
    ])
}

/// Classes of a preset swatch: a 24 pt rounded square, ringed while it is the color.
pub fn color_picker_swatch_classes() -> String {
    cn(&[
        "group size-6 items-center justify-center rounded-md border border-border",
        "selected:ring-2 selected:ring-ring disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// The checkerboard's color under translucent colors (the alpha slider, the preview).
fn checkerboard() -> Option<Hsla> {
    "#d4d4d8".parse().ok()
}

/// Props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled color. Omit it to let the picker keep its own from `default_value`.
    pub value: Prop<Option<Hsla>>,
    /// The color at first while `value` is omitted (default opaque black).
    #[prop(default = black())]
    pub default_value: Prop<Hsla>,
    /// How the field and the events write the color: `hex` (default), `rgb`, `hsl`, `hsb`,
    /// `oklch`.
    #[prop(default)]
    pub format: Prop<ColorFormat>,
    /// An alpha slider under the hue's.
    #[prop(default)]
    pub alpha: Prop<bool>,
    /// The field that takes the color as text (default on).
    #[prop(default = true)]
    pub show_field: Prop<bool>,
    /// Preset colors as swatches under the field; a press picks one.
    #[prop(default)]
    pub presets: Prop<Vec<Hsla>>,
    /// No changes from any part; dims them.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call the picker's parts (default "Color").
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// The color changed (as often as it does during a drag), and the color as `format` writes it.
    #[args(value, formatted)]
    Change(Hsla, SharedString),
    /// A change ended (the pointer lifted, a key, the field left, a swatch pressed), once.
    #[args(value, formatted)]
    ChangeEnd(Hsla, SharedString),
}

/// A color picked on a saturation and brightness area and a hue slider (an alpha slider with
/// `alpha`), typed in a hex field beside a preview, or chosen from preset swatches, after
/// gpui-kit's look. Put it in a `Popover` to open it from a trigger.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let label = props.accessibility_label;
    let named = move |part: &'static str| {
        move || {
            let base = label.get().unwrap_or_else(|| "Color".into());
            Some(SharedString::from(if part.is_empty() {
                base.to_string()
            } else {
                format!("{base} {part}")
            }))
        }
    };
    let (alpha, show_field, presets, format) =
        (props.alpha, props.show_field, props.presets, props.format);
    let slider = move |channel: ColorChannel, part: &'static str| {
        nsh_base::color_slider()
            .channel(channel)
            .accessibility_label(named(part))
            .app_class("w-full")
            .track_class(Some(SharedString::from(COLOR_PICKER_TRACK_CLASS)))
            .thumb_class(Some(SharedString::from(COLOR_PICKER_THUMB_CLASS)))
            .checkerboard_color(checkerboard())
    };
    nsh_base::color_picker()
        .value(props.value)
        .default_value(props.default_value)
        .format(format)
        .disabled(props.disabled)
        .app_class(COLOR_PICKER_CLASS)
        .on_change(move |event: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::Change(value, formatted) = event {
                cx.emit(ColorPickerEvent::Change(*value, formatted.clone()));
            }
        })
        .on_change_end(move |event: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::ChangeEnd(value, formatted) = event {
                cx.emit(ColorPickerEvent::ChangeEnd(*value, formatted.clone()));
            }
        })
        .child(
            nsh_base::color_area()
                .accessibility_label(named(""))
                .app_class(COLOR_PICKER_AREA_CLASS)
                .panel_class(Some(SharedString::from(COLOR_PICKER_PANEL_CLASS)))
                .thumb_class(Some(SharedString::from(COLOR_PICKER_THUMB_CLASS)))
                .fill_thumb(true),
        )
        .child(
            view()
                .app_class("flex-row items-center gap-3")
                .child(
                    view()
                        .app_class("min-w-0 flex-1 gap-2")
                        .child(slider(ColorChannel::Hue, "hue"))
                        .child(when(
                            move || alpha.get(),
                            move || slider(ColorChannel::Alpha, "alpha").fill_thumb(true),
                        )),
                )
                .child(
                    nsh_base::color_swatch()
                        .accessibility_label(named("preview"))
                        .checkerboard_color(checkerboard())
                        .app_class(COLOR_PICKER_PREVIEW_CLASS),
                ),
        )
        .child(when(
            move || show_field.get(),
            move || {
                nsh_base::color_field()
                    .format(format)
                    .accessibility_label(named("value"))
                    .app_class(color_picker_field_classes())
            },
        ))
        .child(when(
            move || presets.with(|p| !p.is_empty()),
            move || {
                view()
                    .app_class("flex-row flex-wrap gap-1.5")
                    .child(dynamic(move || {
                        presets
                            .get()
                            .into_iter()
                            .map(|color| {
                                nsh_base::color_swatch()
                                    .color(Some(color))
                                    .checkerboard_color(checkerboard())
                                    .app_class(color_picker_swatch_classes())
                                    .child(icon().name("check").size(12.0).icon_class(Some(
                                        SharedString::from(
                                            "text-white opacity-0 group-selected:opacity-100",
                                        ),
                                    )))
                                    .into_element()
                            })
                            .collect::<Vec<_>>()
                    }))
            },
        ))
}

//! Native Rust `Carousel` and `CarouselItem` built on `nsh_base`'s carousel parts: after
//! gpui-kit's and shadcn/ui's look, full-width slides in a rounded viewport, round outline
//! previous / next buttons over its edges and a row of dots under it. Swipes snap to a slide,
//! the buttons, the dots and the arrow keys scroll to one (animated, at once under reduced
//! motion); each slide tells screen readers "Slide i of n".

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::prelude::*;

use crate::native::icon::icon;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Classes of the viewport the slides scroll in.
pub const CAROUSEL_CONTENT_CLASS: &str = "w-full rounded-lg";
/// Classes of a slide: the viewport's full width.
pub const CAROUSEL_ITEM_CLASS: &str = "w-full shrink-0";
/// Classes of the row of dots.
pub const CAROUSEL_DOTS_CLASS: &str = "flex-row items-center justify-center gap-1";

/// Classes of the previous / next buttons: 32 pt round outline buttons over the viewport.
pub fn carousel_control_classes() -> String {
    cn(&[
        "size-8 items-center justify-center rounded-full border border-border bg-background shadow-xs",
        "text-foreground hover:bg-accent dark:border-input dark:bg-input/30 dark:hover:bg-input/50",
        "disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Classes of a dot's press target (24 pt), which holds the dot.
pub fn carousel_dot_classes() -> String {
    cn(&[
        "group size-6 items-center justify-center rounded-full",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Classes of the dot itself: muted, the foreground while its slide shows.
pub const CAROUSEL_DOT_MARK_CLASS: &str = "size-2 rounded-full bg-foreground/20 group-selected:bg-foreground transition-colors duration-200 motion-reduce:transition-none";

/// The slides of a [`Carousel`], in the order they were made, for their "Slide i of n".
#[derive(Clone)]
struct Slides {
    keys: Rc<RefCell<Vec<u64>>>,
    next_key: Rc<Cell<u64>>,
    changed: Signal<u64>,
}

impl Slides {
    fn count(&self) -> usize {
        self.changed.get();
        self.keys.borrow().len()
    }

    fn position(&self, key: u64) -> Option<usize> {
        self.changed.get();
        self.keys.borrow().iter().position(|k| *k == key)
    }
}

/// Props of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// The slide shown, from 0 (controlled: set it from `on_change`). Omit it to let the
    /// carousel keep its own from `default_index`.
    pub index: Prop<Option<u32>>,
    /// The slide shown at first while `index` is omitted.
    #[prop(default)]
    pub default_index: Prop<u32>,
    /// Past the last slide comes the first, and before the first the last. Read when it is made.
    #[prop(default)]
    pub looping: Prop<bool>,
    /// Previous / next buttons over the viewport's edges (default `true`).
    #[prop(default = true)]
    pub show_controls: Prop<bool>,
    /// The dots under the viewport (default `true`).
    #[prop(default = true)]
    pub show_indicators: Prop<bool>,
    /// What screen readers call the carousel, what its slides are (default "Carousel").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The [`CarouselItem`]s.
    pub children: Prop<Children>,
}

/// Events emitted by [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// The user moved to another slide (a swipe came to rest, a button, a dot, a key).
    #[args(index)]
    Change(u32),
}

/// Slides shown one at a time (a product's photos, an onboarding's steps): a region for screen
/// readers, a stop of the keyboard focus whose Left / Right, Home and End change the slide.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let slides = Slides {
        keys: Rc::new(RefCell::new(Vec::new())),
        next_key: Rc::new(Cell::new(1)),
        changed: signal(0),
    };
    provide_context(slides.clone());
    let label = props.accessibility_label;
    let show_controls = props.show_controls;
    let show_indicators = props.show_indicators;
    let count = {
        let slides = slides.clone();
        computed(move || slides.count())
    };
    let control = |forward: bool| {
        let (side, name, said) = if forward {
            ("right-2", "chevron-right", "Next slide")
        } else {
            ("left-2", "chevron-left", "Previous slide")
        };
        let glyph = icon()
            .name(name)
            .size(16.0)
            .icon_class(Some(SharedString::from("text-current")));
        let button = if forward {
            nsh_base::carousel_next()
                .accessibility_label(Some(SharedString::from(said)))
                .app_class(carousel_control_classes())
                .child(glyph)
                .into_element()
        } else {
            nsh_base::carousel_previous()
                .accessibility_label(Some(SharedString::from(said)))
                .app_class(carousel_control_classes())
                .child(glyph)
                .into_element()
        };
        view()
            .app_class(format!("absolute inset-y-0 {side} justify-center"))
            .pointer_events(PointerEvents::BoxNone)
            .child(button)
    };

    nsh_base::carousel()
        .index(props.index)
        .default_index(props.default_index)
        .looping(props.looping)
        .accessibility_label(move || {
            Some(
                label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Carousel")),
            )
        })
        .app_class(cn(&["w-full gap-3 rounded-lg", FOCUS_RING]))
        .on_change(move |index: &u32| cx.emit(CarouselEvent::Change(*index)))
        .child(
            view()
                .app_class("w-full")
                .child(
                    nsh_base::carousel_content()
                        .app_class(CAROUSEL_CONTENT_CLASS)
                        .child(props.children),
                )
                .child(when(move || show_controls.get(), move || control(false)))
                .child(when(move || show_controls.get(), move || control(true))),
        )
        .child(when(
            move || show_indicators.get(),
            move || {
                nsh_base::carousel_pagination()
                    .accessibility_label(Some(SharedString::from("Choose a slide")))
                    .app_class(CAROUSEL_DOTS_CLASS)
                    .child(dynamic(move || {
                        let n = count.get();
                        (0..n)
                            .map(|i| {
                                nsh_base::carousel_pagination_item()
                                    .index(i as u32)
                                    .accessibility_label(Some(SharedString::from(format!(
                                        "Slide {} of {n}",
                                        i + 1
                                    ))))
                                    .app_class(carousel_dot_classes())
                                    .child(view().app_class(CAROUSEL_DOT_MARK_CLASS))
                                    .into_element()
                            })
                            .collect::<Vec<_>>()
                    }))
            },
        ))
}

/// Props of [`CarouselItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    /// What the slide shows, after "Slide i of n" for screen readers ("Ocean view").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The slide's content.
    pub children: Prop<Children>,
}

/// One slide of a [`Carousel`]: the viewport's full width, a group screen readers hear as
/// "Slide i of n" (and its `accessibility_label`).
#[component]
pub fn CarouselItem(props: CarouselItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let slides = use_context::<Slides>();
    let key = slides.as_ref().map(|slides| {
        let key = slides.next_key.get();
        slides.next_key.set(key + 1);
        slides.keys.borrow_mut().push(key);
        let Slides { keys, changed, .. } = slides.clone();
        // The count and the places change once the slide is in, not in its component body.
        effect(move || {
            untracked(|| changed.update(|n| *n += 1));
        });
        cleanup(move || {
            keys.borrow_mut().retain(|k| *k != key);
            if let Some(n) = changed.try_get() {
                changed.try_set(n + 1);
            }
        });
        key
    });
    let extra = props.accessibility_label;
    nsh_base::carousel_item()
        .accessibility_label(move || {
            let place = match (&slides, key) {
                (Some(slides), Some(key)) => slides
                    .position(key)
                    .map(|i| format!("Slide {} of {}", i + 1, slides.count())),
                _ => None,
            };
            let extra = extra.get().filter(|e| !e.is_empty());
            match (place, extra) {
                (Some(place), Some(extra)) => Some(SharedString::from(format!("{place}: {extra}"))),
                (Some(place), None) => Some(SharedString::from(place)),
                (None, extra) => extra,
            }
        })
        .app_class(CAROUSEL_ITEM_CLASS)
        .child(props.children)
}

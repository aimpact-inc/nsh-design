//! Native Rust `DescriptionList`: label / value pairs in one to three columns, after gpui-kit's
//! description list (muted labels, values in the foreground), each label beside its value or
//! above it, optionally in a bordered box with rules between the pairs.

use nsh_core::prelude::*;

use crate::recipes::cn;

/// One pair of a [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct DescriptionListItem {
    /// What the value is ("Plan").
    pub label: String,
    /// The value ("Pro, billed yearly").
    pub value: String,
}

impl DescriptionListItem {
    /// A pair.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// How a [`DescriptionList`] lays out each pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum DescriptionListLayout {
    /// The label left of its value, a third of the pair's width.
    #[default]
    Horizontal,
    /// The label above its value.
    Vertical,
}

impl DescriptionListLayout {
    /// Returns the canonical layout name (`"horizontal"` or `"vertical"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Classes of the label.
pub const DESCRIPTION_LIST_LABEL_CLASS: &str = "text-sm text-muted-foreground";
/// Classes of the value.
pub const DESCRIPTION_LIST_VALUE_CLASS: &str = "text-sm text-foreground";

/// The number of columns actually used: `columns` held to 1–3.
pub const fn description_list_columns(columns: u32) -> u32 {
    if columns < 1 {
        1
    } else if columns > 3 {
        3
    } else {
        columns
    }
}

/// Classes of the list: a bordered box when `bordered`.
pub fn description_list_classes(bordered: bool) -> &'static str {
    if bordered {
        "w-full flex-row flex-wrap overflow-hidden rounded-lg border border-border"
    } else {
        "w-full flex-row flex-wrap gap-y-3"
    }
}

/// Classes of the pair at `index` of `count` in `columns` columns: its share of the row, its
/// layout, and, when `bordered`, rules under it (not on the last row) and after it (not in the
/// last column).
pub fn description_list_item_classes(
    layout: DescriptionListLayout,
    columns: u32,
    bordered: bool,
    index: u32,
    count: u32,
) -> String {
    let columns = description_list_columns(columns);
    let width = match columns {
        1 => "w-full",
        2 => "w-1/2",
        _ => "w-1/3",
    };
    let layout = match layout {
        DescriptionListLayout::Horizontal => "flex-row items-start gap-3",
        DescriptionListLayout::Vertical => "gap-1",
    };
    let rows = count.div_ceil(columns);
    let last_row = index / columns + 1 >= rows;
    let last_column = (index + 1).is_multiple_of(columns) || index + 1 == count;
    cn(&[
        width,
        layout,
        if bordered {
            "border-border px-4 py-3"
        } else {
            "pr-4"
        },
        if bordered && !last_row {
            "border-b"
        } else {
            ""
        },
        if bordered && !last_column {
            "border-r"
        } else {
            ""
        },
    ])
}

/// Classes of the label in its layout (beside the value it keeps a third of the pair).
pub fn description_list_label_classes(layout: DescriptionListLayout) -> String {
    cn(&[
        DESCRIPTION_LIST_LABEL_CLASS,
        match layout {
            DescriptionListLayout::Horizontal => "w-1/3 shrink-0",
            DescriptionListLayout::Vertical => "",
        },
    ])
}

/// Props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// The pairs, in reading order (left to right, then down).
    #[prop(default)]
    pub items: Prop<Vec<DescriptionListItem>>,
    /// How many pairs side by side, 1 to 3 (default `1`).
    #[prop(default = 1)]
    pub columns: Prop<u32>,
    /// `horizontal` (default, the label left of its value) or `vertical` (the label above).
    #[prop(default)]
    pub layout: Prop<DescriptionListLayout>,
    /// A rounded border around the list and rules between its pairs.
    #[prop(default)]
    pub bordered: Prop<bool>,
}

/// Label / value pairs: muted labels, values in the foreground, each pair read by screen readers
/// as "Label: value".
#[component]
pub fn DescriptionList(props: DescriptionListProps) -> impl IntoElement {
    let (items, columns, layout, bordered) =
        (props.items, props.columns, props.layout, props.bordered);
    let count = computed(move || items.with(|v| v.len() as u32));
    view()
        .app_class(move || Some(SharedString::from(description_list_classes(bordered.get()))))
        .child(each(
            move || items.get().into_iter().enumerate().collect::<Vec<_>>(),
            |(i, item): &(usize, DescriptionListItem)| (*i, item.label.clone()),
            move |entry, _| {
                let index = entry.get_untracked().0 as u32;
                let item = move || entry.get().1;
                view()
                    .accessible(true)
                    .label(move || {
                        let item = item();
                        SharedString::from(format!("{}: {}", item.label, item.value))
                    })
                    .app_class(move || {
                        Some(SharedString::from(description_list_item_classes(
                            layout.get(),
                            columns.get(),
                            bordered.get(),
                            index,
                            count.get(),
                        )))
                    })
                    .child(text(move || item().label).app_class(move || {
                        Some(SharedString::from(description_list_label_classes(
                            layout.get(),
                        )))
                    }))
                    .child(
                        text(move || item().value)
                            .app_class(cn(&[DESCRIPTION_LIST_VALUE_CLASS, "min-w-0 flex-1"])),
                    )
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(class: &str, token: &str) -> bool {
        class.split_whitespace().any(|t| t == token)
    }

    #[test]
    fn rules_leave_out_the_last_row_and_the_last_column() {
        let h = DescriptionListLayout::Horizontal;
        // 5 pairs in 2 columns: rows [0 1] [2 3] [4].
        let c = |i| description_list_item_classes(h, 2, true, i, 5);
        assert!(has(&c(0), "border-b") && has(&c(0), "border-r"));
        assert!(has(&c(1), "border-b") && !has(&c(1), "border-r"));
        assert!(has(&c(3), "border-b"), "{}", c(3));
        assert!(!has(&c(4), "border-b") && !has(&c(4), "border-r"));
        assert!(!has(
            &description_list_item_classes(h, 2, false, 0, 5),
            "border-b"
        ));
        assert_eq!(description_list_columns(0), 1);
        assert_eq!(description_list_columns(7), 3);
    }
}

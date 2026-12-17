//! Headless Rust D6 navigation controls (`nsh-testing` with `default-features = false`, ZERO
//! QuickJS): `Accordion` / `AccordionItem` (one open or several, controlled and not, disabled),
//! `Pagination` (pages, Previous / Next, ellipses, current page) and `Breadcrumb` (links, the
//! current page), styled by NSH Design over `nsh-base`'s behavior.

use std::time::Duration;

use nsh_core::AccessibilityCurrent;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    ACCORDION_ITEM_CLASS, BREADCRUMB_PAGE_CLASS, DesignStyle, DesignTokens, accordion,
    accordion_chevron_classes, accordion_item, accordion_trigger_classes, apply_design_theme,
    breadcrumb, breadcrumb_link_classes, pagination, pagination_item_classes,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(600.0), px(800.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config
}

fn expanded(app: &Headless, title: &str) -> Option<bool> {
    app.screen()
        .accessibility(Some(&format!("role:button[{title}]")))
        .unwrap()
        .unwrap_or_else(|| panic!("no trigger {title}"))
        .expanded
}

#[test]
fn native_module_web_split_includes_the_navigation_controls() {
    let split = nsh_design::__nsh_native_module_split()
        .expect("flat #[native_module] body must preserve per-component web splitting");
    let parts: Vec<&str> = split.1.iter().map(|(name, _)| *name).collect();
    for expected in ["Accordion", "AccordionItem", "Pagination", "Breadcrumb"] {
        assert!(
            parts.contains(&expected),
            "missing `{expected}` in {parts:?}"
        );
    }
}

#[test]
fn navigation_recipes_match_their_contracts() {
    assert!(ACCORDION_ITEM_CLASS.contains("border-b"));
    assert!(accordion_trigger_classes().contains("group"));
    assert!(accordion_trigger_classes().contains("py-4"));
    assert!(accordion_chevron_classes().contains("group-aria-expanded:rotate-180"));
    assert!(accordion_chevron_classes().contains("motion-reduce:transition-none"));
    let item = pagination_item_classes();
    for part in [
        "size-8",
        "selected:border-border",
        "hover:bg-accent",
        "disabled:opacity-50",
    ] {
        assert!(item.contains(part), "{part} missing from {item}");
    }
    assert!(breadcrumb_link_classes().contains("text-muted-foreground"));
    assert!(breadcrumb_link_classes().contains("hover:text-foreground"));
    assert!(BREADCRUMB_PAGE_CLASS.contains("text-foreground"));
}

// ---------------------------------------------------------------------------
// Accordion
// ---------------------------------------------------------------------------

#[component]
fn AccordionFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let faq = signal(vec![SharedString::from("ship")]);
    view()
        .app_class("gap-6 p-4")
        .child(
            accordion()
                .test_id("faq")
                .value(move || Some(faq.get()))
                .on_change(move |next: &Vec<SharedString>| faq.set(next.clone()))
                .child(
                    accordion_item()
                        .value("ship")
                        .title("Shipping")
                        .child(text("Ships in two days.")),
                )
                .child(
                    accordion_item()
                        .value("returns")
                        .title("Returns")
                        .child(text("Thirty days to return.")),
                )
                .child(
                    accordion_item()
                        .value("locked")
                        .title("Locked")
                        .disabled(true)
                        .child(text("Never shown.")),
                ),
        )
        .child(
            accordion()
                .test_id("many")
                .multiple(true)
                .default_value(vec![SharedString::from("a")])
                .child(
                    accordion_item()
                        .value("a")
                        .title("Alpha")
                        .child(text("Alpha body")),
                )
                .child(
                    accordion_item()
                        .value("b")
                        .title("Beta")
                        .child(text("Beta body")),
                ),
        )
        .child(text(move || {
            format!(
                "Open {}",
                faq.get()
                    .iter()
                    .map(|s| s.as_ref())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }))
}

#[test]
fn accordion_opens_one_item_at_a_time_or_several_and_skips_a_disabled_one() {
    let mut app = Headless::start(config::<AccordionFixture>()).expect("start accordion");
    app.wait_for("text:Open ship").unwrap();
    assert!(app.shows("Ships in two days."));
    assert!(!app.shows("Thirty days to return."));
    assert_eq!(expanded(&app, "Shipping"), Some(true));
    assert_eq!(expanded(&app, "Returns"), Some(false));

    // One at a time: opening Returns closes Shipping.
    app.press("role:button[Returns]").unwrap();
    app.wait_for("text:Open returns").unwrap();
    app.wait_for("text:Thirty days to return.").unwrap();
    app.wait_for_gone("text:Ships in two days.", Duration::from_secs(5))
        .unwrap();
    assert_eq!(expanded(&app, "Returns"), Some(true));

    // Pressing the open item closes it.
    app.press("role:button[Returns]").unwrap();
    app.wait_for("text:Open ").unwrap();
    app.wait_for_gone("text:Thirty days to return.", Duration::from_secs(5))
        .unwrap();

    // Disabled: no press.
    assert!(app.press("role:button[Locked]").is_err());
    app.idle(Duration::from_millis(30)).unwrap();
    assert!(!app.shows("Never shown."));

    // Uncontrolled, several at once.
    assert!(app.shows("Alpha body"));
    app.press("role:button[Beta]").unwrap();
    app.wait_for("text:Beta body").unwrap();
    assert!(app.shows("Alpha body"));
    app.press("role:button[Alpha]").unwrap();
    app.wait_for_gone("text:Alpha body", Duration::from_secs(5))
        .unwrap();
    assert!(app.shows("Beta body"));
}

// ---------------------------------------------------------------------------
// Pagination
// ---------------------------------------------------------------------------

#[component]
fn PaginationFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let page = signal(1_u32);
    view()
        .app_class("gap-6 p-4")
        .child(
            pagination()
                .test_id("pages")
                .page(move || page.get())
                .total_pages(20)
                .accessibility_label("Results")
                .on_change(move |p: &u32| page.set(*p)),
        )
        .child(text(move || format!("Page {}", page.get())))
}

#[test]
fn pagination_moves_by_pages_and_arrows_marks_the_current_page_and_leaves_out_the_rest() {
    let mut app = Headless::start(config::<PaginationFixture>()).expect("start pagination");
    app.wait_for("text:Page 1").unwrap();

    // Seven visible on page 1: 1-4, an ellipsis, 20; Previous is disabled on the first page.
    for shown in ["1", "2", "4", "20"] {
        assert!(
            app.screen()
                .count(&format!("role:button[{shown}]"))
                .unwrap()
                == 1,
            "{shown}"
        );
    }
    assert_eq!(app.screen().count("role:button[5]").unwrap(), 0);
    assert!(app.press("role:button[Previous]").is_err());
    let one = app
        .screen()
        .accessibility(Some("role:button[1]"))
        .unwrap()
        .unwrap();
    assert!(one.selected);
    assert_eq!(one.current, Some(AccessibilityCurrent::Page));

    // Items are 32 pt squares.
    let l = app.screen().layout("role:button[2]").unwrap().unwrap();
    assert_eq!(
        (l.bounds.size.width.0, l.bounds.size.height.0),
        (32.0, 32.0)
    );

    app.press("role:button[Next]").unwrap();
    app.wait_for("text:Page 2").unwrap();
    app.press("role:button[20]").unwrap();
    app.wait_for("text:Page 20").unwrap();
    assert!(app.press("role:button[Next]").is_err());
    app.press("role:button[Previous]").unwrap();
    app.wait_for("text:Page 19").unwrap();
    let nineteen = app
        .screen()
        .accessibility(Some("role:button[19]"))
        .unwrap()
        .unwrap();
    assert!(nineteen.selected);
}

// ---------------------------------------------------------------------------
// Breadcrumb
// ---------------------------------------------------------------------------

#[component]
fn BreadcrumbFixture() -> impl IntoElement {
    let _ = apply_design_theme(DesignStyle::Soft, std::iter::empty::<DesignTokens>());
    let path = signal(vec![
        SharedString::from("Home"),
        SharedString::from("Markets"),
        SharedString::from("AAPL"),
    ]);
    view()
        .app_class("gap-6 p-4")
        .child(
            breadcrumb()
                .test_id("crumbs")
                .items(move || path.get())
                .on_select(move |i: &u32| {
                    path.update(|p| p.truncate(*i as usize + 1));
                }),
        )
        .child(text(move || {
            format!("At {}", path.get().last().cloned().unwrap_or_default())
        }))
}

#[test]
fn breadcrumb_links_report_their_index_and_the_last_item_is_the_current_page() {
    let mut app = Headless::start(config::<BreadcrumbFixture>()).expect("start breadcrumb");
    app.wait_for("text:At AAPL").unwrap();
    let nav = app
        .screen()
        .accessibility(Some("id:crumbs"))
        .unwrap()
        .unwrap();
    assert_eq!(nav.label.as_deref(), Some("Breadcrumb"));
    assert_eq!(app.screen().count("role:link").unwrap(), 3);
    let current = app
        .screen()
        .accessibility(Some("role:link[AAPL]"))
        .unwrap()
        .unwrap();
    assert_eq!(current.current, Some(AccessibilityCurrent::Page));
    assert!(
        app.press("role:link[AAPL]").is_err(),
        "the current page takes no press"
    );

    app.press("role:link[Markets]").unwrap();
    app.wait_for("text:At Markets").unwrap();
    assert_eq!(app.screen().count("role:link").unwrap(), 2);
    let markets = app
        .screen()
        .accessibility(Some("role:link[Markets]"))
        .unwrap()
        .unwrap();
    assert_eq!(markets.current, Some(AccessibilityCurrent::Page));

    app.press("role:link[Home]").unwrap();
    app.wait_for("text:At Home").unwrap();
}

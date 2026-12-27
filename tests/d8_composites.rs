//! Headless verification of the pure-Rust `Item*`, `Empty*` and `Sidebar*` parts: the geometry the
//! shared recipes promise, activation by pointer and keyboard, disabled and selected states.

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    ItemSize, ItemVariant, SidebarMenuButtonSize, badge, button, empty, empty_content,
    empty_description, empty_header, empty_media, empty_title, icon, item, item_actions,
    item_content, item_description, item_group, item_header, item_media, item_separator,
    item_title, sidebar, sidebar_content, sidebar_footer, sidebar_group, sidebar_group_label,
    sidebar_header, sidebar_menu, sidebar_menu_badge, sidebar_menu_button, sidebar_separator,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn start<C: Component>() -> Headless
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(900.0), px(900.0));
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).expect("start fixture")
}

fn frame(app: &Headless, id: &str) -> (f32, f32, f32, f32) {
    let bounds = app
        .screen()
        .layout(id)
        .expect("selector")
        .expect("on screen")
        .bounds;
    (
        bounds.origin.x.0,
        bounds.origin.y.0,
        bounds.size.width.0,
        bounds.size.height.0,
    )
}

fn box_of(app: &Headless, id: &str) -> (f32, f32) {
    let (_, _, width, height) = frame(app, id);
    (width.round(), height.round())
}

#[component]
fn Items() -> impl IntoElement {
    let presses = signal(0u32);
    let selected = signal(false);
    view()
        .app_class("w-[400px] gap-2")
        .child(item_header().text("Accounts"))
        .child(
            item_group()
                .child(
                    item()
                        .test_id("plain")
                        .variant(ItemVariant::Outline)
                        .size(ItemSize::Sm)
                        .child(
                            item_media()
                                .test_id("media")
                                .icon(true)
                                .child(icon().name("bot")),
                        )
                        .child(
                            item_content()
                                .child(
                                    item_title()
                                        .text("Work")
                                        .child(badge().badge_test_id("default").child("In use")),
                                )
                                .child(item_description().text("42% used").lines(1)),
                        )
                        .child(
                            item_actions().child(
                                button()
                                    .test_id("inner")
                                    .on_press(move |_: &()| presses.update(|n| *n += 10))
                                    .child("Edit"),
                            ),
                        ),
                )
                .child(item_separator().test_id("line"))
                .child(
                    item()
                        .test_id("row")
                        .pressable(true)
                        .selected(selected)
                        .accessibility_label("Open")
                        .on_press(move |_: &()| {
                            presses.update(|n| *n += 1);
                            selected.set(true);
                        })
                        .child(item_content().child(item_title().text("Pressable"))),
                )
                .child(
                    item()
                        .test_id("off")
                        .pressable(true)
                        .disabled(true)
                        .on_press(move |_: &()| presses.update(|n| *n += 100))
                        .child(item_content().child(item_title().text("Disabled"))),
                ),
        )
        .child(text(move || format!("presses {}", presses.get())))
}

#[test]
fn item_rows_lay_out_and_press() {
    let mut app = start::<Items>();
    app.wait_for("Accounts").unwrap();
    assert_eq!(box_of(&app, "id:media"), (32.0, 32.0));
    assert_eq!(box_of(&app, "id:line"), (400.0, 1.0));
    app.wait_for("42% used").unwrap();
    app.wait_for("In use").unwrap();

    app.press("id:inner").unwrap();
    app.wait_for("text:presses 10").unwrap();
    app.press("id:row").unwrap();
    app.wait_for("text:presses 11").unwrap();
    // The row is one stop: the first Tab takes the button inside the plain row, the second this one.
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:presses 12").unwrap();
    assert!(app.screen().enabled("id:row").unwrap());
    assert!(!app.screen().enabled("id:off").unwrap());
    let _ = app.press("id:off");
    app.wait_for("text:presses 12").unwrap();
}

#[component]
fn EmptyState() -> impl IntoElement {
    let added = signal(false);
    view()
        .app_class("w-[600px]")
        .child(
            empty()
                .test_id("empty")
                .child(
                    empty_header()
                        .child(
                            empty_media()
                                .test_id("media")
                                .icon(true)
                                .child(icon().name("sparkles")),
                        )
                        .child(empty_title().text("No skills"))
                        .child(empty_description().text("Teach it something")),
                )
                .child(
                    empty_content().child(
                        button()
                            .test_id("add")
                            .on_press(move |_: &()| added.set(true))
                            .child("Add"),
                    ),
                ),
        )
        .child(text(move || format!("added {}", added.get())))
}

#[test]
fn empty_state_centers_its_media_and_keeps_its_action() {
    let mut app = start::<EmptyState>();
    app.wait_for("No skills").unwrap();
    app.wait_for("Teach it something").unwrap();
    let (outer_x, _, outer_width, _) = frame(&app, "id:empty");
    let (x, _, width, height) = frame(&app, "id:media");
    assert_eq!((width, height), (40.0, 40.0));
    assert!((x + width / 2.0 - (outer_x + outer_width / 2.0)).abs() < 0.6);
    app.press("id:add").unwrap();
    app.wait_for("text:added true").unwrap();
}

#[component]
fn SidebarFixture() -> impl IntoElement {
    let page = signal("home");
    let row = move |id: &'static str, size: SidebarMenuButtonSize| {
        sidebar_menu_button()
            .test_id(id)
            .label(id)
            .icon("folder")
            .size(size)
            .active(move || page.get() == id)
            .on_press(move |_: &()| page.set(id))
    };
    view().app_class("h-[600px] w-60 flex-row").child(
        sidebar()
            .test_id("sidebar")
            .child(sidebar_header().child(text("Boxes")))
            .child(
                sidebar_content().test_id("middle").child(
                    sidebar_group()
                        .child(
                            sidebar_group_label()
                                .text("Pages")
                                .child(button().test_id("new").child("New")),
                        )
                        .child(
                            sidebar_menu()
                                .child(row("home", SidebarMenuButtonSize::Default))
                                .child(
                                    row("inbox", SidebarMenuButtonSize::Lg)
                                        .child(sidebar_menu_badge().text("3")),
                                )
                                .child(row("small", SidebarMenuButtonSize::Sm).disabled(true)),
                        ),
                ),
            )
            .child(sidebar_separator().test_id("line"))
            .child(
                sidebar_footer()
                    .test_id("foot")
                    .child(text(move || format!("page {}", page.get()))),
            ),
    )
}

#[test]
fn sidebar_rows_keep_their_heights_and_switch_pages() {
    let mut app = start::<SidebarFixture>();
    app.wait_for("Pages").unwrap();
    assert_eq!(box_of(&app, "id:sidebar"), (240.0, 600.0));
    assert_eq!(box_of(&app, "id:home").1, 32.0);
    assert_eq!(box_of(&app, "id:inbox").1, 48.0);
    assert_eq!(box_of(&app, "id:small").1, 28.0);
    // 240 less the sidebar's 1 pt edge and the separator's 8 pt margins.
    assert_eq!(box_of(&app, "id:line"), (223.0, 1.0));
    // The middle takes what the header and the foot leave.
    let (_, y, _, height) = frame(&app, "id:foot");
    assert!((y + height - 600.0).abs() < 0.6);

    app.press("id:inbox").unwrap();
    app.wait_for("text:page inbox").unwrap();
    assert!(!app.screen().enabled("id:small").unwrap());
    let _ = app.press("id:small");
    app.wait_for("text:page inbox").unwrap();
}

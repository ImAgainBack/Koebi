//! What the document's module offers over a viewport (ADR 0033): the modes Tab and Shift+Tab
//! reach, the palette's tools and their keys, the Add menu, the pages' names and their menu.

use koebi_core::Vec2;
use koebi_core::input::{Key, Modifiers, MouseButton};
use koebi_doc::Mode;

use super::edit_mode::{edited, tab};
use super::line_marks::shift_tab;
use super::{Harness, click_at, with_two_pages};
use crate::modules::Capabilities;
use crate::tools::{self, Tool, palette};

#[test]
fn tab_and_shift_tab_reach_only_the_modes_the_module_offers() {
    let (mut harness, _) = edited(Vec2::new(480.0, 320.0));
    harness.capabilities = Capabilities {
        hidden_modes: &[Mode::Edit, Mode::LineMark],
        ..Capabilities::CORE
    };
    tab(&mut harness);
    assert_eq!(harness.session.mode(), Mode::Object);
    shift_tab(&mut harness);
    assert_eq!(harness.session.mode(), Mode::Object);
    // Edit mode offered: Tab enters it and leaves it; Shift+Tab, to Line Mark mode, stays.
    harness.capabilities.hidden_modes = &[Mode::LineMark];
    tab(&mut harness);
    assert_eq!(harness.session.mode(), Mode::Edit);
    shift_tab(&mut harness);
    assert_eq!(harness.session.mode(), Mode::Edit);
    tab(&mut harness);
    assert_eq!(harness.session.mode(), Mode::Object);
    assert_eq!(
        harness.session.document().undo_labels().collect::<Vec<_>>(),
        ["Mode", "Mode"]
    );
}

#[test]
fn a_tool_the_module_leaves_out_has_no_button_and_its_key_chooses_nothing() {
    let mut harness = Harness::new();
    harness.capabilities = Capabilities {
        hidden_tools: &["curve"],
        ..Capabilities::CORE
    };
    harness.frame();
    let style = harness.style().palette;
    let offered = (Mode::Object, harness.capabilities);
    let ids: Vec<&str> = palette::buttons(harness.area(), offered, style)
        .map(|(tool, _)| tool.id())
        .collect();
    assert_eq!(ids, ["select", "cursor", "shape"]);
    // C, the Curve tool's key, over the canvas.
    let current = |harness: &Harness| tools::current(&harness.session, harness.capabilities);
    harness.move_to(harness.area().center());
    harness.frame();
    harness.press(Key::C);
    harness.frame();
    assert_eq!(current(&harness).map(Tool::id), Some("select"));
    // Offered, the key chooses it.
    harness.capabilities = Capabilities::CORE;
    harness.press(Key::C);
    harness.frame();
    assert_eq!(current(&harness).map(Tool::id), Some("curve"));
}

#[test]
fn without_the_core_s_items_shift_a_opens_nothing_and_add_is_dimmed() {
    let mut harness = Harness::new();
    harness.capabilities = Capabilities {
        has_core_add_items: false,
        ..Capabilities::CORE
    };
    let at = Vec2::new(300.0, 200.0);
    harness.move_to(at);
    harness.frame();
    harness.hold(Modifiers::LEFT_SHIFT);
    harness.press(Key::A);
    harness.frame();
    harness.hold(Modifiers::NONE);
    assert!(!harness.view.adding.is_open());
    // The Viewport menu's keys pass *Add ▸* (its item 1) by.
    click_at(&mut harness, at, MouseButton::Right);
    assert!(harness.view.context.is_open());
    let mut reached = Vec::new();
    for _ in 0..12 {
        harness.press(Key::Down);
        harness.frame();
        reached.extend(harness.view.context.highlighted());
    }
    // The items that run are reached: *Define Preview ▸*, the last, among them.
    assert!(!reached.contains(&1) && reached.contains(&9), "{reached:?}");
    harness.press(Key::Escape);
    harness.frame();
    assert!(!harness.view.context.is_open());
}

#[test]
fn pages_the_module_manages_show_no_name_and_open_no_page_menu() {
    let (mut harness, [first, _]) = with_two_pages();
    let name = harness.view.pages.name(first).expect("a name");
    harness.capabilities = Capabilities {
        has_pages: false,
        ..Capabilities::CORE
    };
    harness.frame();
    assert_eq!(harness.view.pages.name(first), None);
    // A right click where its name was opens the canvas's menu.
    click_at(&mut harness, name.center(), MouseButton::Right);
    assert!(!harness.view.pages.is_menu_open());
    assert!(harness.view.context.is_open());
    harness.press(Key::Escape);
    harness.frame();
    // A double click there renames nothing.
    let double_click = |harness: &mut Harness| {
        for _ in 0..2 {
            click_at(harness, name.center(), MouseButton::Left);
        }
    };
    double_click(&mut harness);
    assert_eq!(harness.view.pages.renamed(), None);
    // Managed by the person again, the name is back, and a double click renames it.
    harness.capabilities = Capabilities::CORE;
    harness.frame();
    assert_eq!(harness.view.pages.name(first), Some(name));
    double_click(&mut harness);
    assert_eq!(harness.view.pages.renamed(), Some(first));
    harness.press(Key::Escape);
    harness.frame();
}

#[test]
fn a_page_menu_open_closes_when_the_module_takes_the_pages() {
    let (mut harness, [first, _]) = with_two_pages();
    let name = harness.view.pages.name(first).expect("a name");
    click_at(&mut harness, name.center(), MouseButton::Right);
    assert!(harness.view.pages.is_menu_open());
    harness.capabilities = Capabilities {
        has_pages: false,
        ..Capabilities::CORE
    };
    harness.frame();
    assert!(!harness.view.pages.is_menu_open());
    // Given back, the pages show their names again, their menu closed.
    harness.capabilities = Capabilities::CORE;
    harness.frame();
    assert!(!harness.view.pages.is_menu_open());
    assert_eq!(harness.view.pages.name(first), Some(name));
}

#[test]
fn the_status_bar_leaves_out_the_keys_of_what_the_module_does_not_offer() {
    use super::super::{TOGGLE_EDIT_MODE, TOGGLE_LINE_MARK_MODE, add, is_offered};
    let core = Capabilities::CORE;
    let none = Capabilities {
        has_core_add_items: false,
        hidden_modes: &[Mode::Edit, Mode::LineMark],
        hidden_tools: &["curve"],
        ..core
    };
    let curve = tools::curve::CURVE_TOOL.action();
    for action in [&TOGGLE_EDIT_MODE, &TOGGLE_LINE_MARK_MODE, &add::ADD, curve] {
        assert!(is_offered(action, core), "{}", action.id);
        assert!(!is_offered(action, none), "{}", action.id);
    }
    // What it keeps stays: another tool's key, the sidebar's.
    assert!(is_offered(tools::shape::SHAPE_TOOL.action(), none));
    assert!(is_offered(&super::super::sidebar::TOGGLE_SIDEBAR, none));
}

#[test]
fn the_padlocks_a_module_keeps_are_read_only_and_what_they_lock_holds() {
    use koebi_doc::transforms::{self, Locks};

    use super::sidebar::{item_tab, padlocks};
    let (mut harness, rectangle) = item_tab();
    harness.capabilities = Capabilities {
        pinned_locks: Locks {
            location: false,
            rotation: true,
            scale: true,
        },
        ..Capabilities::CORE
    };
    harness.frame();
    let locks =
        |harness: &Harness| transforms::locks(harness.session.document().graph(), rectangle);
    // The rotation's padlock, the module's, does not toggle: no step.
    let steps = harness.session.document().undo_labels().count();
    let [location, rotation, _] = padlocks(&harness).map(|padlock| padlock.center());
    click_at(&mut harness, rotation, MouseButton::Left);
    harness.frame();
    assert_eq!(locks(&harness), Locks::default());
    assert_eq!(harness.session.document().undo_labels().count(), steps);
    // The location's, the person's, still does.
    click_at(&mut harness, location, MouseButton::Left);
    harness.frame();
    let location_only = Locks {
        location: true,
        ..Locks::default()
    };
    assert_eq!(locks(&harness), location_only);
    assert_eq!(harness.session.document().undo_labels().count(), steps + 1);
    // What the module locks holds against R.
    let rotation_too = Locks {
        rotation: true,
        ..location_only
    };
    harness
        .session
        .run("Lock", |document| {
            koebi_doc::ops::set_locks(document, rectangle, rotation_too)
        })
        .unwrap();
    let before = super::local_of(&harness, rectangle).rotation;
    harness.move_to(harness.area().min + Vec2::splat(120.0));
    harness.frame();
    harness.press(Key::R);
    harness.frame();
    harness.input.typed("90");
    harness.frame();
    harness.press(Key::Enter);
    harness.frame();
    assert!(harness.view.last.is_some(), "the turn ran");
    assert_eq!(super::local_of(&harness, rectangle).rotation, before);
    // Kept by the person, the rotation's padlock unlocks it.
    harness.capabilities = Capabilities::CORE;
    harness.frame();
    click_at(&mut harness, rotation, MouseButton::Left);
    harness.frame();
    assert_eq!(locks(&harness), location_only);
}

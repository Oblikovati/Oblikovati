// SPDX-License-Identifier: GPL-2.0-only
//! The application bar is the top of the window, and its Close button asks for unsaved changes.

use super::frame::{BAR, ROUNDING, bounds, corner_button, expect_corner_inside, restore_with_room};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{await_control, eventually, nodes},
            live_window::{double_click_bar, expect_maximized},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CORNER: [&str; 3] = ["Minimize", "Maximize", "Close"];
const QUICK_ACCESS: [&str; 3] = ["New", "Open", "Save"];

fn place_of(world: &BddWorld, role: &str, name: &str) -> [i16; 4] {
    let place = await_control(world, role, name).bounds;
    place.unwrap_or_else(|| panic!("{role} {name:?}: expected a place on the screen"))
}

#[given("Home is active with no model, drawing or presentation document open")]
fn home_is_empty(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let open = ops::list_documents(world);
    assert!(open.is_empty(), "documents: expected none, got {open:?}");
}

#[given(regex = r"^the MCAD Software is open in a restored window showing (Home|an active part)$")]
fn window_shows(world: &mut BddWorld, context: String) {
    restore_with_room(world);
    let has_part = !ops::list_documents(world).is_empty();
    assert_eq!(has_part, context != "Home", "a part in the window");
}

#[when(regex = r"^the user double-clicks an empty region of the application bar(?: again)?$")]
fn double_click(world: &mut BddWorld) {
    double_click_bar(world);
}

#[then("the main window is maximized")]
#[then("the window controls show Restore")]
fn shows_restore(world: &mut BddWorld) {
    expect_maximized(world, true);
}

#[then("the window controls show Maximize")]
fn shows_maximize(world: &mut BddWorld) {
    expect_maximized(world, false);
}

/// The window has no other caption, thus the buttons of the bar are at its top.
#[then("the application bar forms the top of the window with no separate system title bar")]
fn bar_is_at_top(world: &mut BddWorld) {
    let [_, top, ..] = bounds(world);
    for name in CORNER {
        let [_, y, ..] = corner_button(world, name);
        assert!(
            (top..top + BAR / 2).contains(&y),
            "{name}: expected it at the top {top}, got {y}"
        );
    }
}

#[then("quick access command icons sit at the leading side of the application bar")]
fn quick_access_leads(world: &mut BddWorld) {
    let [left, top, width, _] = bounds(world);
    let is_leading = |[x, y, ..]: [i16; 4]| x < left + width / 2 && y < top + BAR;
    for name in QUICK_ACCESS {
        // The Home page has buttons with the same names below the bar.
        eventually("quick access button", || {
            let nodes = nodes(world);
            let same = nodes
                .iter()
                .filter(|it| it.role.contains("button") && it.name == name);
            let places: Vec<_> = same.filter_map(|it| it.bounds).collect();
            let found = places.iter().any(|place| is_leading(*place));
            let message = || format!("{name}: expected it at the left of the bar, got {places:?}");
            found.then_some(()).ok_or_else(message)
        });
    }
}

/// The window system gives the title; the bar must show the same words.
#[then("the application or active document title occupies the same bar")]
fn title_is_in_bar(world: &mut BddWorld) {
    let [_, top, ..] = bounds(world);
    let documents = ops::list_documents(world);
    let active = documents.iter().find(|it| it.active);
    let title = active.map_or("Oblikovati", |it| {
        it.name.split('.').next().unwrap_or(&it.name)
    });
    eventually("title in the bar", || {
        let shown = nodes(world);
        let in_bar = |it: &&crate::a11y::A11yNode| it.bounds.is_some_and(|at| at[1] < top + BAR);
        let mut bar = shown.iter().filter(in_bar);
        let found = bar.any(|it| it.name.contains(title));
        found
            .then_some(())
            .ok_or_else(|| format!("expected {title:?} in the bar"))
    });
}

#[then("Minimize, Maximize and Close sit at the trailing edge in that order")]
fn corner_is_ordered(world: &mut BddWorld) {
    let [left, _, width, _] = bounds(world);
    let places = CORNER.map(|name| corner_button(world, name));
    for pair in places.windows(2) {
        let end = pair[0][0] + pair[0][2];
        assert!(
            end <= pair[1][0] + 1,
            "expected Minimize, Maximize, and Close in a row, got {places:?}"
        );
    }
    let end = places[2][0] + places[2][2];
    assert!(
        (left + width - end).abs() <= 2 * ROUNDING,
        "Close: expected it at the right end {}, got {end}",
        left + width
    );
}

/// The three pictures are different, and a screen reader has a name for each.
#[then("the controls are distinguishable by their icons and accessible names")]
fn corner_is_distinct(world: &mut BddWorld) {
    let places = CORNER.map(|name| corner_button(world, name));
    let pictures = crate::steps::drawing::frame_probe::pictures_at(world, &places, 24);
    for (at, picture) in pictures.iter().enumerate() {
        let same = pictures[at + 1..].iter().any(|other| other == picture);
        assert!(!same, "{}: expected its own icon", CORNER[at]);
    }
}

#[then("File and the ribbon tabs appear on a separate row beneath the application bar")]
fn tabs_are_below_bar(world: &mut BddWorld) {
    let [_, y, _, height] = corner_button(world, "Close");
    let file = place_of(world, "", "File");
    let tab = place_of(world, "tab", "3D Model");
    assert!(
        file[1] >= y + height - ROUNDING && (file[1] - tab[1]).abs() <= 2 * ROUNDING,
        "expected one row below {}, got File at {file:?} and a tab at {tab:?}",
        y + height
    );
}

#[then("the active tab's command panels are below the ribbon tab row")]
fn panels_are_below_tabs(world: &mut BddWorld) {
    let tab = place_of(world, "tab", "3D Model");
    let command = place_of(world, "button", "Extrude");
    assert!(
        command[1] >= tab[1] + tab[3] - ROUNDING,
        "expected the command below {tab:?}, got {command:?}"
    );
}

#[then("the window controls remain in the application bar")]
fn corner_stays_in_bar(world: &mut BddWorld) {
    bar_is_at_top(world);
    expect_corner_inside(world);
}

#[when("the user invokes the desktop window Close shortcut")]
#[when("the user presses Alt+F4")]
fn close_from_desktop(world: &mut BddWorld) {
    ops::press_live_combo(world, "Alt", "F4");
}

#[then("the main window remains open and the part retains its unsaved changes")]
fn part_stays_unsaved(world: &mut BddWorld) {
    let _ = bounds(world);
    let documents = ops::list_documents(world);
    let unsaved = documents.iter().any(|it| it.active && it.dirty);
    assert!(
        unsaved,
        "documents: expected an active unsaved part, got {documents:?}"
    );
    expect::active_document(world, "part");
}

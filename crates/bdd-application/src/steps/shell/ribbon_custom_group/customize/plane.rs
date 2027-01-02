// SPDX-License-Identifier: GPL-2.0-only
//! The Plane command of the Work Features panel: its list, its groups, and its prompts.

use super::drive::show_ribbon_tab;
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::{
            live_controls::{await_absent, center, click, click_node, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const PLANE: &str = "Plane";
const CHOICES: [&str; 3] = ["Plane", "Offset from Plane", "Three Points"];
const PANEL: &str = "Work Plane";
const GROUP: &str = "Group Commands into Drop-Down Menu";
const UNGROUP: &str = "Ungroup Commands from Drop-Down Menu";

/// The arrow fills the right end of the cell of the command.
fn arrow(world: &BddWorld) -> Result<A11yNode, String> {
    let [x, y, width, height] = control(world, "button", PLANE)?
        .bounds
        .ok_or("Plane: no area")?;
    let nodes = world.query_widgets()?;
    let beside = |node: &&A11yNode| {
        let Some([left, top, ..]) = node.bounds else {
            return false;
        };
        node.role == "button" && (left - x - width).abs() <= 4 && top >= y - 2 && top < y + height
    };
    let found = nodes.iter().find(|node| beside(node) && node.name != PLANE);
    let is_arrow = |node: &&A11yNode| node.bounds.is_some_and(|it| it[2] < 24);
    found
        .filter(is_arrow)
        .cloned()
        .ok_or_else(|| "Plane: expected an arrow beside it".into())
}

fn expect_grouped(world: &BddWorld) {
    let _ = eventually("arrow of Plane", || arrow(world));
    await_absent(world, "button", CHOICES[1]);
}

/// The panel shows its commands, or a title button that opens them when the window is narrow.
fn show_panel(world: &mut BddWorld) {
    if control(world, "button", PLANE).is_err() {
        click(world, "button", "Work Features panel");
    }
    let _ = eventually("Plane command", || control(world, "button", PLANE));
}

#[given("the 3D Model Work Features panel contains a grouped \"Plane\" command")]
#[given("the 3D Model Work Features panel shows the grouped Plane control")]
#[given("the grouped \"Plane\" control is in the 3D Model Work Features main panel")]
fn plane_is_grouped(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    show_ribbon_tab(world, "3D Model");
    show_panel(world);
    expect_grouped(world);
}

#[when(
    regex = r#"^the user right-clicks "Plane" and selects "(?:Ung|G)roup Commands (?:from|into) Drop-Down Menu"$"#
)]
fn change_group(world: &mut BddWorld, step: &Step) {
    let row = if step.value.contains(UNGROUP) {
        UNGROUP
    } else {
        GROUP
    };
    choose_grouping(world, row);
}

/// Take the plane commands apart and put them together again.
pub(super) fn regroup(world: &mut BddWorld) {
    choose_grouping(world, UNGROUP);
    choose_grouping(world, GROUP);
    show_panel(world);
    expect_grouped(world);
    ops::tap_live_key(world, "Escape");
}

fn choose_grouping(world: &mut BddWorld, row: &str) {
    show_panel(world);
    let node = eventually("Plane command", || control(world, "button", PLANE));
    world
        .right_click_at(center(&node))
        .expect("open the shortcut menu");
    click(world, "list item", row);
}

#[when("the user opens the compact Work Features panel")]
#[when("the user opens the Work Features panel again")]
fn open_work_features(world: &mut BddWorld) {
    show_panel(world);
}

#[then(regex = r"^separate plane command buttons are visible including .*$")]
fn plane_is_ungrouped(world: &mut BddWorld) {
    for name in CHOICES {
        let _ = eventually("plane command", || control(world, "button", name));
    }
}

#[then("the plane choices are represented by a grouped \"Plane\" control")]
#[then("the Plane choices remain grouped")]
fn choices_are_grouped(world: &mut BddWorld) {
    show_panel(world);
    expect_grouped(world);
}

#[when("the user clicks the Plane drop-down arrow")]
#[when("the user opens the Plane drop-down")]
fn open_choices(world: &mut BddWorld) {
    let arrow = eventually("arrow of Plane", || arrow(world));
    click_node(world, &arrow);
    let _ = eventually("plane choices", || control(world, "button", CHOICES[2]));
}

/// The choices in the open list, from the top to the bottom.
fn choice_places(world: &BddWorld) -> Vec<[i16; 4]> {
    let place = |name: &str| control(world, "button", name).ok()?.bounds;
    CHOICES.iter().filter_map(|name| place(name)).collect()
}

#[then("a vertical menu opens beneath the control")]
fn list_is_below(world: &mut BddWorld) {
    let arrow = eventually("arrow of Plane", || control(world, "button", CHOICES[2]));
    let tab = control(world, "tab", "3D Model").expect("ribbon tab");
    let places = choice_places(world);
    let vertical = places
        .windows(2)
        .all(|two| two[0][0] == two[1][0] && two[0][1] < two[1][1]);
    assert!(
        vertical && places.len() == 3,
        "expected one column, got {places:?}"
    );
    assert!(
        center(&arrow)[1] > center(&tab)[1],
        "expected the list below the ribbon tabs"
    );
}

#[then("the menu contains \"Plane\", \"Offset from Plane\", and \"Three Points\"")]
fn list_has_choices(world: &mut BddWorld) {
    for name in CHOICES {
        let _ = eventually("plane choice", || control(world, "button", name));
    }
}

/// Rows of one group touch; a divider makes a larger gap before the next group.
#[then("the menu presents icons and dividers between groups of choices")]
fn list_has_groups(world: &mut BddWorld) {
    let [_, offset, three] = choice_places(world)[..] else {
        panic!("expected three choices in the open list");
    };
    let midplane = control(world, "button", "Midplane between Two Planes").expect("choice");
    let next = midplane.bounds.expect("a choice with an area");
    let inside = three[1] - next[1] - next[3];
    let between = next[1] - offset[1] - offset[3];
    assert!(
        between > inside,
        "expected a divider, got gaps {inside} and {between}"
    );
}

#[when("the user selects \"Three Points\"")]
fn choose_three_points(world: &mut BddWorld) {
    click(world, "button", CHOICES[2]);
}

#[when("the user opens the Plane drop-down and selects \"Offset from Plane\"")]
fn choose_offset(world: &mut BddWorld) {
    open_choices(world);
    click(world, "button", CHOICES[1]);
}

#[when("the user clicks the main Plane button")]
fn click_plane(world: &mut BddWorld) {
    // The panel of a narrow window closes when its command starts.
    show_panel(world);
    click(world, "button", PLANE);
}

#[then("the drop-down closes")]
fn list_is_closed(world: &mut BddWorld) {
    eventually("closed list of Plane", || {
        // The Work Plane panel has a checked mode button or value row with the same name.
        let nodes = world.query_widgets()?;
        let choice = |it: &&A11yNode| it.name == CHOICES[2] && it.value.is_empty() && !it.checked;
        let open = nodes.iter().find(choice);
        open.map_or(Ok(()), |it| {
            Err(format!("expected it to be gone, got {it:?}"))
        })
    });
}

#[then("the software prompts the user to select a planar face")]
fn asks_for_face(world: &mut BddWorld) {
    expect::status(world, &["Select", "face"]);
}

#[then("the status area prompts the user to select a point")]
fn asks_for_point(world: &mut BddWorld) {
    expect::status(world, &["Select", "points"]);
}

#[then("the status area prompts the user to define a work plane by selecting geometry")]
fn asks_for_geometry(world: &mut BddWorld) {
    expect::status(world, &["Select", "plane"]);
}

#[when(regex = r"^the user presses Escape without selecting (?:a face|a point|geometry)$")]
fn cancel_plane(world: &mut BddWorld) {
    ops::tap_live_key(world, "Escape");
}

fn planes(world: &BddWorld) -> usize {
    let nodes = world.query_widgets().expect("accessible widgets");
    let row = |node: &&A11yNode| node.role == "tree item" && node.name.starts_with(PANEL);
    nodes.iter().filter(row).count()
}

#[then("the part remains visible without a plane command being started")]
#[then("the software returns to the ready state")]
#[then("the status area shows Ready")]
#[then("the part remains visible and the status area shows Ready")]
fn is_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::panel_open(world, &[PANEL], false);
    expect::active_document(world, "part");
}

#[then("the grouped Plane control and the part remain visible")]
fn plane_stays(world: &mut BddWorld) {
    show_panel(world);
    expect_grouped(world);
    expect::active_document(world, "part");
}

#[then("no new work plane is created")]
#[then("the part remains visible without a new work plane")]
fn no_new_plane(world: &mut BddWorld) {
    expect::active_document(world, "part");
    assert_eq!(planes(world), 0, "work planes in the browser");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the ribbon panels that speak about a different part of the window.

use super::{checks::check, claims::Claim, drive, view::RibbonView};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::{
            live_controls::{
                await_absent, await_control, center, click, control, eventually, nodes,
            },
            live_shell::capture_and_verify_vulkan_frame,
            shared as ops,
            tabs_docking_frame_group::{assert_sketch_environment, edit_sketch},
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_bdd_core::steps::sketch3d::shared_live::list_sketches3d;
use std::collections::BTreeMap;

#[then("the ribbon context menu is displayed")]
fn context_menu_is_open(world: &mut BddWorld) {
    check(world, &[Claim::Menu(true)]);
}

const POINTER: &str = "pointer on a face";
const DISPLAY_MENU: &str = "Ribbon Display Options";
/// The smallest side of a large command icon, in pixels.
const LARGE: i16 = 48;

fn ribbon(world: &BddWorld) -> RibbonView {
    RibbonView::read(world).expect("accessible widgets")
}

fn focused_row(world: &BddWorld, name: &str) -> A11yNode {
    eventually("focused row", || {
        let view = RibbonView::read(world)?;
        let row = view.row(name)?;
        let found = row.focused.then(|| row.clone());
        found.ok_or_else(|| format!("expected the keyboard focus on {name:?}, got {row:?}"))
    })
}

fn expect_focused_row(world: &BddWorld, name: &str, checked: bool) {
    let row = focused_row(world, name);
    assert_eq!(row.checked, checked, "mark of the row {name:?}");
}

/// The first Down puts the focus on the first row, and each other Down on the next row.
#[given("the direct panel selector is open with Create focused and checked")]
fn focus_create(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    drive::show_tab(world, "3D Model");
    drive::open_selector(world);
    let view = ribbon(world);
    let rows = view.list().expect("an open panel list");
    let place = rows.iter().position(|it| it.name == "Create");
    for _ in 0..=place.expect("the row Create") {
        ops::tap_live_key(world, "Down");
    }
    expect_focused_row(world, "Create", true);
}

#[then("Create remains focused and checked")]
fn create_has_focus(world: &mut BddWorld) {
    expect_focused_row(world, "Create", true);
}

#[then("the Primitives row has keyboard focus and is unchecked")]
fn primitives_has_focus(world: &mut BddWorld) {
    expect_focused_row(world, "Primitives", false);
}

#[given("the Sketch row is the first row and 3D Print is the last row")]
fn rows_have_ends(world: &mut BddWorld) {
    let view = ribbon(world);
    let rows = view.list().expect("an open panel list");
    let ends = [rows.first(), rows.last()].map(|it| it.map(|row| &*row.name));
    assert_eq!(ends, [Some("Sketch"), Some("3D Print")], "ends of the list");
    let marks = rows.iter().map(|it| (it.name.clone(), it.checked));
    world.shell.marks_before = marks.collect();
}

#[when("the user presses Down twice")]
fn press_down_twice(world: &mut BddWorld) {
    ops::tap_live_key(world, "Down");
    ops::tap_live_key(world, "Down");
}

#[when("the user presses Down to focus the Sketch row")]
fn focus_sketch(world: &mut BddWorld) {
    ops::tap_live_key(world, "Down");
    let _ = focused_row(world, "Sketch");
}

#[then("keyboard focus moves to the 3D Print row")]
#[then("keyboard focus moves to the Sketch row")]
fn row_has_focus(world: &mut BddWorld, step: &Step) {
    let sketch = step.value.contains("Sketch");
    let _ = focused_row(world, if sketch { "Sketch" } else { "3D Print" });
}

#[then("no panel checkbox has changed")]
fn marks_are_the_same(world: &mut BddWorld) {
    let view = ribbon(world);
    let rows = view.list().expect("an open panel list");
    let marks = rows.iter().map(|it| (it.name.clone(), it.checked));
    let marks: BTreeMap<_, _> = marks.collect();
    assert_eq!(marks, world.shell.marks_before, "marks of the panel list");
}

pub(super) fn choose_document(world: &mut BddWorld, position: usize) {
    let id = world.shell.open_documents[position].1;
    let listed = ops::list_documents(world);
    let row = listed.iter().find(|it| it.id == id);
    let name = &row
        .unwrap_or_else(|| panic!("document {id}: expected it open"))
        .name;
    click(world, "tab", name);
    eventually("document in front", || {
        let front = control(world, "tab", name)?.checked;
        front
            .then_some(())
            .ok_or_else(|| format!("expected {name:?} in front"))
    });
}

#[when("the user activates the second part document")]
fn choose_second(world: &mut BddWorld) {
    choose_document(world, 1);
}

#[when("the user returns to the first part document")]
fn choose_first(world: &mut BddWorld) {
    choose_document(world, 0);
}

#[when("the user selects the Home workspace tab")]
fn choose_home(world: &mut BddWorld) {
    click(world, "tab", "Home");
}

#[when("the user finishes the sketch without changing geometry")]
fn finish_sketch(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return finish_spatial_sketch(world);
    }
    click(world, "button", "Finish Sketch");
    check(world, &[Claim::Sketch(false)]);
}

/// No 3D sketch is open after the click, and its button is not in the ribbon.
fn finish_spatial_sketch(world: &mut BddWorld) {
    click(world, "button", "Finish 3D Sketch");
    eventually("closed 3D sketch", || {
        let open = list_sketches3d(world).into_iter().find(|it| it.editing);
        open.map_or(Ok(()), |it| {
            Err(format!("expected no open 3D sketch, got {:?}", it.name))
        })
    });
    await_absent(world, "button", "Finish 3D Sketch");
}

#[when("the user reopens the same sketch from the model browser")]
fn open_sketch_again(world: &mut BddWorld) {
    ops::double_click_control(world, "Sketch1");
    assert_sketch_environment(world);
}

#[given("a part document is in sketch edit in the MCAD Software")]
fn sketch_is_edited(world: &mut BddWorld) {
    ops::open_fixture_live(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[then("the panel displays a large parameter symbol")]
fn symbol_is_large(world: &mut BddWorld) {
    let node = await_control(world, "button", "Parameters");
    let [_, _, width, height] = node.bounds.expect("a command with an area");
    let large = width.min(height) >= LARGE;
    assert!(large, "expected a side of {LARGE} px or more, got {node:?}");
}

#[when("the user clicks Customize in the Tools ribbon")]
fn click_customize(world: &mut BddWorld) {
    click(world, "button", "Customize");
}

#[given("the Simulation panel is enabled for 3D Model")]
fn simulation_is_shown(world: &mut BddWorld) {
    drive::show_tab(world, "3D Model");
    drive::open_show_panels(world);
    check(world, &[Claim::Checked("Simulation", true)]);
    drive::close_menus(world);
}

#[then("the display policy menu opens with Minimize to Tabs selected")]
fn policy_menu_is_open(world: &mut BddWorld) {
    eventually("display menu", || {
        let row = control(world, "list item", "Minimize to Tabs")?;
        let marked = row.checked.then_some(());
        marked.ok_or_else(|| format!("{DISPLAY_MENU}: expected the mark, got {row:?}"))
    });
}

#[then("the display policy menu closes")]
fn policy_menu_is_closed(world: &mut BddWorld) {
    await_absent(world, "list item", "Minimize to Tabs");
}

#[then("the Show Panels help tooltip appears")]
fn help_is_shown(world: &mut BddWorld) {
    let _ = await_control(world, "dialog", "Ribbon Panel Help");
}

#[then("it explains that the down arrow displays more ribbon panels")]
fn help_tells_arrow(world: &mut BddWorld) {
    expect::text_shown(world, &["The down arrow displays more ribbon panels."]);
}

#[then("it explains that selecting or clearing a checkbox adds or removes a panel")]
fn help_tells_boxes(world: &mut BddWorld) {
    let shows = "Select a checkbox to show its panel.";
    let hides = "Clear a checkbox to hide its panel.";
    expect::text_shown(world, &[shows, hides]);
}

#[then("it offers additional help through F1")]
fn help_tells_key(world: &mut BddWorld) {
    expect::text_shown(world, &["Press F1 for more help."]);
}

#[then("the tooltip closes")]
fn help_is_closed(world: &mut BddWorld) {
    await_absent(world, "dialog", "Ribbon Panel Help");
}

#[when("the user right-clicks a visible solid face outside the selector")]
fn right_click_face(world: &mut BddWorld) {
    let face = super::drive::face_of_block(world);
    world.right_click_at(face).expect("right-click a face");
    let pointer = [face[0], face[1], 0, 0];
    world.shell.places_before.insert(POINTER.into(), pointer);
}

#[then("no face context menu is visible in the captured state")]
fn no_face_menu(world: &mut BddWorld) {
    let menus = nodes(world).into_iter().filter(|it| it.role == "menu");
    let menus: Vec<_> = menus.collect();
    assert!(menus.is_empty(), "expected no open menu, got {menus:?}");
    capture_and_verify_vulkan_frame(world, "face-without-menu");
}

/// The control has the commands for the face, and it is not more than its own size away.
#[then("a small face-selection control appears near the pointer")]
fn face_control_is_near(world: &mut BddWorld) {
    let pointer = world.shell.places_before[POINTER];
    let node = await_control(world, "tool bar", "Selection toolbar");
    let [x, y, width, height] = node.bounds.expect("a control with an area");
    let place = center(&node);
    let near =
        (place[0] - pointer[0]).abs() <= width && (place[1] - pointer[1]).abs() <= 2 * height;
    assert!(
        near,
        "expected it near {pointer:?}, got {:?}",
        [x, y, width, height]
    );
}

#[when("the user clicks Cancel in the Shell properties panel")]
fn cancel_shell(world: &mut BddWorld) {
    click(world, "button", "Cancel");
}

#[then("the selector and Shell properties panel are both visible")]
fn list_and_shell(world: &mut BddWorld) {
    check(world, &[Claim::List(true)]);
    expect::panel_open(world, &["Shell"], true);
}

#[then("the selector and Shell properties panel close")]
fn list_and_shell_close(world: &mut BddWorld) {
    check(world, &[Claim::List(false)]);
    expect::panel_open(world, &["Shell"], false);
}

/// The step tells about a tab behind the one of the step before, which stays in front.
#[given("Navigate is visible on the View ribbon")]
fn navigate_is_on_view(world: &mut BddWorld) {
    drive::show_tab(world, "View");
    check(world, &[Claim::Panel("Navigate", true)]);
    drive::show_tab(world, "3D Model");
}

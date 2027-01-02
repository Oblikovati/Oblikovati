// SPDX-License-Identifier: GPL-2.0-only
//! The Create Block command in the live window (#4430). The pointer selects the geometry, and the
//! block comes from the OK button of the panel, not from the API.

use super::ops;
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        shell::live_controls::{center, click_menu_row, eventually, nodes},
        sketch::{
            dimensions_group::line_tool,
            pick::{self, Target},
            shared::active_sketch_index,
            trace,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::SketchArgs;

/// The view of a placed block, in centimeters.
const VIEW_SIZE: f64 = 3.0;
/// The block is at the left of the middle of this view.
const VIEW_RIGHT: f64 = 1.0;
const TITLE: &str = "Create Block";
/// The sides of the rectangle in the fixtures are its first lines. The right side comes first,
/// because the candidate cue stays open at the right of a click and would cover that side.
const SIDES: [usize; 4] = [1, 0, 2, 3];
/// The circle that a scenario adds in the block, in centimeters.
pub(super) const INNER_CENTER: [f64; 2] = [0.6, 0.4];
/// A place on that circle.
pub(super) const INNER_EDGE: [f64; 2] = [0.8, 0.4];

/// Start Create Block and wait for its panel.
///
/// # Example
/// `block_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_command(world, "Sketch.CreateBlock");
    expect::panel_open(world, &[TITLE], true);
}

/// Click the four sides of the rectangle, one after the other.
///
/// # Example
/// `block_tool::pick_sides(world)`
pub(super) fn pick_sides(world: &mut BddWorld) {
    for (clicked, number) in SIDES.into_iter().enumerate() {
        let side = line_tool::curve(world, number);
        pick::click(world, side);
        expect::selected(world, clicked as i64 + 1);
    }
}

/// Click the outline of the circle that is in no block.
///
/// # Example
/// `block_tool::pick_circle(world)`
pub(super) fn pick_circle(world: &mut BddWorld) {
    pick::click(world, Target::CirclePerimeter);
}

/// Start the selection of the insertion point, and click the sketch point `at`.
///
/// # Example
/// `block_tool::pick_insert_point(world, [0.0, 0.0])`
pub(super) fn pick_insert_point(world: &mut BddWorld, at: [f64; 2]) {
    ops::click_ui(world, "Insert Point");
    pick::click(world, Target::At(at));
}

/// Type `text` in place of the old text of the field `label`.
///
/// # Example
/// `block_tool::type_field(world, "Block Name", "a")`
pub(super) fn type_field(world: &mut BddWorld, label: &str, text: &str) {
    ops::click_ui(world, label);
    ops::press_ctrl(world, 'a');
    let typed = world.type_text(text);
    typed.unwrap_or_else(|cause| panic!("type {text:?} into {label:?}: {cause}"));
}

/// Click OK, and see that the panel closes.
///
/// # Example
/// `block_tool::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[TITLE], false);
}

/// Click Cancel, and see that the panel closes.
///
/// # Example
/// `block_tool::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::panel_open(world, &[TITLE], false);
}

/// Make a block from the four sides of the rectangle.
///
/// # Example
/// `block_tool::create_from_sides(world)`
pub(super) fn create_from_sides(world: &mut BddWorld) {
    open(world);
    pick_sides(world);
    accept(world);
}

/// Choose Properties in the browser menu of the definition Block1.
///
/// # Example
/// `block_tool::open_definition_properties(world)`
pub(super) fn open_definition_properties(world: &mut BddWorld) {
    choose_for_definition(world, "Block1", "Properties");
    expect::panel_open(world, &["Geometry Properties"], true);
}

/// Choose `choice` in the browser menu of the definition `name`.
///
/// # Example
/// `block_tool::choose_for_definition(world, "Block1", "Place Block")`
pub(super) fn choose_for_definition(world: &mut BddWorld, name: &str, choice: &str) {
    let row = definition_row(world, name);
    world
        .right_click_at(row)
        .expect("right-click the definition");
    click_menu_row(world, choice);
}

/// The middle of the row with exactly this name, because the rows of the placed blocks, such as
/// "Block1:2", start with the name of their definition.
fn definition_row(world: &BddWorld, name: &str) -> [i16; 2] {
    let row = eventually("row of the definition", || {
        let mut all = nodes(world).into_iter();
        let found = all.find(|it| it.role == "tree item" && it.name == name);
        found.ok_or_else(|| format!("{name:?}: expected a row with exactly this name"))
    });
    center(&row)
}

/// Choose Edit Block in the browser menu of the first instance of Block1.
///
/// # Example
/// `block_tool::edit_block(world)`
pub(super) fn edit_block(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    tree::choose_in_menu(world, "Block1:1", "Edit Block");
}

/// The block `row` shows each line that the sketch had at the start of the command, at the same
/// place. The lines are in the definition now, thus the selection color of the block shows them.
///
/// # Example
/// `block_tool::has_start_lines(world, "Block1:1")`
pub(super) fn has_start_lines(world: &mut BddWorld, row: &str) {
    let lines = trace::start_lines(world);
    assert!(
        !lines.is_empty(),
        "sketch: expected lines before the block {row:?}"
    );
    tree::choose(world, row);
    for line in lines {
        let place = pick::Target::At(trace::place_on(line));
        pick::target_has_selection_color(world, place, true);
    }
}

/// Look at the newest placed block. The entities of the sketch do not have its geometry.
///
/// # Example
/// `block_tool::look_at_newest_block(world)`
pub(super) fn look_at_newest_block(world: &BddWorld) {
    let args = SketchArgs {
        sketch_index: active_sketch_index(world),
    };
    let client = world.client().expect("wire client");
    let placed = client.sketch().block_instances(&args);
    let placed = placed.expect("sketch.blockInstances").instances;
    let newest = placed.unwrap_or_default().pop().expect("a placed block");
    let position = newest.position.expect("the position of the block");
    pick::look_at_area(world, [position[0] + VIEW_RIGHT, position[1]], VIEW_SIZE);
}

/// Click a center in the rectangle of the block, and a place on the new circle.
///
/// # Example
/// `block_tool::draw_inner_circle(world)`
pub(super) fn draw_inner_circle(world: &mut BddWorld) {
    for at in [INNER_CENTER, INNER_EDGE] {
        pick::click(world, Target::At(at));
    }
}

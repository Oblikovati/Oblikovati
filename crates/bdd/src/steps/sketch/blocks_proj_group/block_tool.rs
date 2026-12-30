// SPDX-License-Identifier: GPL-2.0-only
//! The Create Block command in the live window (#4430). The pointer selects the geometry, and the
//! block comes from the OK button of the panel, not from the API.

use super::ops;
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{
            dimensions_group::line_tool,
            pick::{self, Target},
        },
    },
    world::BddWorld,
};

const TITLE: &str = "Create Block";
/// The sides of the rectangle in the fixtures are its first lines.
const SIDES: usize = 4;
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
    for number in 0..SIDES {
        let side = line_tool::curve(world, number);
        pick::click(world, side);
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
    tree::set_open(world, ["Blocks", "Block1"], true);
    tree::choose_in_menu(world, "Block1", "Properties");
    expect::panel_open(world, &["Geometry Properties"], true);
}

/// Choose Edit Block in the browser menu of the first instance of Block1.
///
/// # Example
/// `block_tool::edit_block(world)`
pub(super) fn edit_block(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    tree::choose_in_menu(world, "Block1:1", "Edit Block");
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

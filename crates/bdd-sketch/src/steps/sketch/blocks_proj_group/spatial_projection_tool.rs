// SPDX-License-Identifier: GPL-2.0-only
//! Project to 3D Sketch in the live window: the row below the arrow of Project Geometry, its
//! panel, and the row of the link in the browser (#4430).

use super::{cut_edges_tool, new_sketch_tool, ops, projection_tool, source_sketch};
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{measure_tool, model_checks, shared_asserts},
    },
    world::BddWorld,
};
use oblikovati_bdd_core::steps::{sketch::pick::ink, sketch3d::constraint_ops::set_camera_view};

pub(super) const COMMAND: &str = "Project to 3D Sketch";
pub(super) const LINK: &str = "Project from Sketch3";
const SOURCE: &str = "Sketch3";
const RESULT: &str = "3D Sketch2";
/// The center of the circles on the target face, in centimeters.
const CENTER: [f64; 3] = [0.5, 0.62, -0.9617];
/// The target face has a radius of 1.5 cm; this place is outside of the circles of the sketch.
const FROM_CENTER: f64 = 1.1;
/// The radii of the circles, in centimeters.
const RADII: [f64; 2] = [0.4, 0.2];
/// The distance of the camera from the curves, in centimeters.
const NEAR: f64 = 2.0;

/// Edit the source sketch, if it is not yet open.
///
/// # Example
/// `spatial_projection_tool::edit_source(world)`
pub(super) fn edit_source(world: &mut BddWorld) {
    source_sketch::open(world, SOURCE);
}

/// Start the command. Its panel has no target.
///
/// # Example
/// `spatial_projection_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    cut_edges_tool::open_flyout(world);
    ops::click_ui(world, COMMAND);
    expect::panel_open(world, &[COMMAND], true);
    target_count_is(world, 0);
}

/// The field of the targets has this number of faces and planes.
///
/// # Example
/// `spatial_projection_tool::target_count_is(world, 1)`
pub(super) fn target_count_is(world: &BddWorld, count: usize) {
    expect::field_value(world, "Faces", &format!("{count} (min 1)"));
}

/// Click the round face of the cylinder in the view.
///
/// # Example
/// `spatial_projection_tool::choose_face(world)`
pub(super) fn choose_face(world: &mut BddWorld) {
    let place = [CENTER[0] + FROM_CENTER, CENTER[1], CENTER[2]];
    let pixel = new_sketch_tool::model_pixel(world, place);
    world.click_at(pixel).expect("click the target face");
    target_count_is(world, 1);
}

/// Press OK, and wait until the panel is away.
///
/// # Example
/// `spatial_projection_tool::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[COMMAND], false);
}

/// Project the source sketch onto the face, and leave the sketch.
///
/// # Example
/// `spatial_projection_tool::project(world)`
pub(super) fn project(world: &mut BddWorld) {
    edit_source(world);
    start(world);
    choose_face(world);
    accept(world);
    new_sketch_tool::finish(world);
    show_link(world);
}

/// Open the branch of the new 3D sketch.
///
/// # Example
/// `spatial_projection_tool::show_link(world)`
pub(super) fn show_link(world: &mut BddWorld) {
    tree::set_open(world, [RESULT, LINK], true);
}

/// Hide the source sketch and the solid; the projected curves stay.
///
/// # Example
/// `spatial_projection_tool::isolate(world)`
pub(super) fn isolate(world: &mut BddWorld) {
    projection_tool::hide(world, SOURCE);
    cut_edges_tool::hide_solid(world);
}

/// Look at the projected curves from a short distance.
///
/// # Example
/// `spatial_projection_tool::enlarge(world)`
pub(super) fn enlarge(world: &mut BddWorld) {
    let eye = [CENTER[0], CENTER[1], CENTER[2] + NEAR];
    set_camera_view(world, eye, CENTER, "projected-circles");
}

/// Edit the new 3D sketch with the menu of its row.
///
/// # Example
/// `spatial_projection_tool::edit_result(world)`
pub(super) fn edit_result(world: &mut BddWorld) {
    tree::choose_in_menu(world, RESULT, "Edit 3D Sketch");
    expect::text_shown(world, &["Finish 3D Sketch"]);
}

/// Both projected circles have the color of the selection.
///
/// # Example
/// `spatial_projection_tool::circles_are_highlighted(world)`
pub(super) fn circles_are_highlighted(world: &mut BddWorld) {
    for radius in RADII {
        let pixel = circle_pixel(world, radius);
        ink::pixel_has_selection_color(world, pixel, true);
    }
}

/// Measure the outer circle, then the inner circle.
///
/// # Example
/// `spatial_projection_tool::measure_circles(world)`
pub(super) fn measure_circles(world: &mut BddWorld) {
    measure_tool::open(world);
    for (number, radius) in (1..).zip(RADII) {
        let pixel = circle_pixel(world, radius);
        world.click_at(pixel).expect("click the circle");
        expect::text_shown(world, &[&format!("Selection {number}: ")]);
    }
}

/// A place on the circle, away from the axes of the view.
fn circle_pixel(world: &BddWorld, radius: f64) -> [i16; 2] {
    let part = radius * std::f64::consts::FRAC_1_SQRT_2;
    let place = [CENTER[0] + part, CENTER[1] + part, CENTER[2]];
    new_sketch_tool::model_pixel(world, place)
}

/// The document has the cylinder with its upper end at the target face, and nothing hides it.
///
/// # Example
/// `spatial_projection_tool::face_is_visible(world)`
pub(super) fn face_is_visible(world: &BddWorld) {
    model_checks::bodies_are_shown(world, true);
    model_checks::sketch_is_shown(world, SOURCE, true);
}

/// The source sketch has the two circles of the scenario around one center.
///
/// # Example
/// `spatial_projection_tool::source_has_circles(world)`
pub(super) fn source_has_circles(world: &BddWorld) {
    let index = ops::sketch_index_named(world, SOURCE);
    let rows = crate::steps::sketch::assertions::sketch_entities(world, index);
    let mut circles: Vec<_> = rows.iter().filter(|row| row.kind == "circle").collect();
    circles.sort_by(|a, b| b.radius.total_cmp(&a.radius));
    let is_near = |a: f64, b: f64| (a - b).abs() < 1.0e-6; // tol:test
    let is_right = circles.len() == RADII.len()
        && circles.iter().zip(RADII).all(|(row, radius)| {
            let center = shared_asserts::entity_points_cm(row)[0];
            is_near(row.radius, radius)
                && is_near(center[0], CENTER[0])
                && is_near(center[1], CENTER[1])
        });
    assert!(
        is_right,
        "{SOURCE}: expected the radii {RADII:?} cm, got {circles:?}"
    );
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> ACAD (`features/sketch3d/insert-acad`) (#4303).

use super::constraint_ops::{assert_ui_contains, current_sketch3d, entities3d, start_tool};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user clicks ACAD in the 3D Sketch ribbon's Insert panel")]
fn when_click_acad_in_insert_panel(world: &mut BddWorld) {
    start_tool(world, "ACAD", "Open");
}

#[then("the picker opens in the Documents folder")]
fn then_picker_opens_in_documents(world: &mut BddWorld) {
    assert_ui_contains(world, &["Documents"]);
}

#[then("the file type filter identifies files matching \"*.dwg\"")]
fn then_file_type_filter_matches_dwg(world: &mut BddWorld) {
    assert_ui_contains(world, &["*.dwg"]);
}

#[then("a Help control is displayed")]
fn then_help_control_displayed(world: &mut BddWorld) {
    let _ = world
        .find_widget("Help")
        .expect("Help control in Open picker");
}

#[then("the \"Open\" drawing file picker appears")]
fn then_open_drawing_file_picker_appears(world: &mut BddWorld) {
    assert_ui_contains(world, &["Open", "*.dwg"]);
}

#[then("no drawing geometry is inserted")]
fn then_no_drawing_geometry_inserted(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(
        entities3d(world, sid).is_empty(),
        "expected empty 3D sketch"
    );
}

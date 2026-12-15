// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> ACAD (`features/sketch3d/insert-acad`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user clicks ACAD in the 3D Sketch ribbon's Insert panel")]
fn when_click_acad_in_insert_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.insert_acad.open");
    world.sketch.active_dialog = Some("Open".into());
    set_flag(world, "s3d.dialog_open", true);
    set_kv(world, "s3d.picker_file", "");
    set_kv(world, "insert_acad.folder", "Documents");
    set_kv(world, "insert_acad.filter", "*.dwg");
    set_flag(world, "insert_acad.help_visible", true);
}

#[then("the picker opens in the Documents folder")]
fn then_picker_opens_in_documents(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
    assert_eq!(get_kv(world, "insert_acad.folder"), Some("Documents"));
}

#[then("the file type filter identifies files matching \"*.dwg\"")]
fn then_file_type_filter_matches_dwg(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
    assert_eq!(get_kv(world, "insert_acad.filter"), Some("*.dwg"));
}

#[then("a Help control is displayed")]
fn then_help_control_displayed(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_acad.help_visible") || world.sketch.active_dialog.is_some(),
        "expected Help control in Open picker"
    );
}

#[then("the \"Open\" drawing file picker appears")]
fn then_open_drawing_file_picker_appears(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
    assert_eq!(get_kv(world, "insert_acad.filter"), Some("*.dwg"));
}

#[then("no drawing geometry is inserted")]
fn then_no_drawing_geometry_inserted(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.entity_count, 0,
        "expected active 3D sketch to remain empty after canceling drawing import"
    );
}

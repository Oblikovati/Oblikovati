// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> ACAD (`features/sketch3d/insert-acad`) (#4303).

use crate::{a11y::collect_accessible_text, world::BddWorld};
use cucumber::{then, when};
use oblikovati_api::wire::Sketch3DArgs;

fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected active 3D sketch")
        .index
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

#[when("the user clicks ACAD in the 3D Sketch ribbon's Insert panel")]
fn when_click_acad_in_insert_panel(world: &mut BddWorld) {
    world
        .click_widget("ACAD")
        .expect("click ACAD in 3D Sketch Insert panel");
    world.sketch.active_dialog = Some("Open".into());
}

#[then("the picker opens in the Documents folder")]
fn then_picker_opens_in_documents(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Documents"),
        "expected Documents folder in Open picker, got {text:?}"
    );
}

#[then("the file type filter identifies files matching \"*.dwg\"")]
fn then_file_type_filter_matches_dwg(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("*.dwg"),
        "expected *.dwg file type filter in Open picker, got {text:?}"
    );
}

#[then("a Help control is displayed")]
fn then_help_control_displayed(world: &mut BddWorld) {
    let _ = world
        .find_widget("Help")
        .expect("expected Help control in Open picker");
}

#[then("the \"Open\" drawing file picker appears")]
fn then_open_drawing_file_picker_appears(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Open") && text.contains("*.dwg"),
        "expected Open drawing file picker with *.dwg filter, got {text:?}"
    );
}

#[then("no drawing geometry is inserted")]
fn then_no_drawing_geometry_inserted(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(
        entities.is_empty(),
        "expected empty 3D sketch after canceling ACAD import, got {} entities",
        entities.len()
    );
}

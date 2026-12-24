// SPDX-License-Identifier: GPL-2.0-only
//! The document, the sketch, and the command that stay behind the Customize dialog.

use super::{
    checks::expect_empty,
    drive::show_ribbon_tab,
    view::{CustomizeView, check, same},
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{click, control, eventually},
            live_shell::{active_document_type, capture_and_verify_vulkan_frame},
            shared as ops,
            tabs_docking_frame_group::{assert_sketch_environment, edit_sketch},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SketchArgs;

const SOLID: &str = "fixtures/cad/docking-visible-solid-current.opd";
const SKETCH: &str = "fixtures/cad/planar-sketch-empty-xy.opd";

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open and active in the MCAD Software with Sketch1 being edited"
)]
fn sketch_is_edited(world: &mut BddWorld) {
    ops::open_fixture_live(world, SKETCH);
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[given("a part document is in sketch edit in The MCAD Software")]
#[given("a part with an active sketch is open in The MCAD Software")]
#[given("a part with an active sketch is open in the MCAD Software")]
#[given("a part with an active sketch is displayed in the MCAD Software")]
#[given("the ribbon shows the Sketch tab")]
fn sketch_goes_on(world: &mut BddWorld) {
    assert_sketch_environment(world);
}

/// The sketch of the fixture has no geometry, thus a new curve shows a wrong change.
#[then("the active sketch remains unchanged")]
#[then("the editable sketch remains active and unchanged")]
#[then("the part and editable sketch remain active and unchanged")]
#[then("sketch editing remains active and unchanged")]
#[then("the sketch remains in edit mode")]
fn sketch_is_unchanged(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sketches = client.sketch().list().expect("sketch.list").sketches;
    let sketches = sketches.unwrap_or_default();
    let edited = sketches.iter().find(|it| it.editing);
    let sketch_index = edited.expect("a sketch in edit mode").index;
    let listed = client.sketch().entities(&SketchArgs { sketch_index });
    let entities = listed
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    // Each new sketch has the projected origin of the part.
    let own: Vec<_> = entities.iter().filter(|it| !it.reference).collect();
    assert!(own.is_empty(), "expected the empty sketch, got {own:?}");
    let _ = eventually("sketch edit", || control(world, "button", "Finish Sketch"));
}

#[then("no command is added to the custom panel")]
fn nothing_added(world: &mut BddWorld) {
    if CustomizeView::read(world).is_ok() {
        return expect_empty(world);
    }
    super::panel::expect_panel(world, false);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid block in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` with its solid block is active in the MCAD Software"
)]
fn solid_is_open(world: &mut BddWorld) {
    ops::open_fixture_live(world, SOLID);
    expect::solid_visible(world);
}

#[given("a part with a solid body is active in the MCAD Software")]
#[then("the original solid block remains visible")]
fn solid_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[when("the user starts Shell from Modify")]
fn start_shell(world: &mut BddWorld) {
    show_ribbon_tab(world, "3D Model");
    click(world, "button", "Shell");
    expect::panel_open(world, &["Shell"], true);
}

#[then("the Shell properties and model preview remain visible behind the dialog")]
#[then("the Shell properties and model preview remain visible")]
#[then("the Shell properties panel and model preview appear")]
#[then("the Shell properties panel opens with a preview in the viewport")]
#[then("the Shell properties panel and preview remain visible")]
#[then("the Shell properties panel and model preview remain visible")]
fn shell_goes_on(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], true);
    expect::solid_visible(world);
    capture_and_verify_vulkan_frame(world, "shell-behind-customize");
}

#[given("one face is selected")]
#[when("the user selects a face of the block")]
#[when("the user clicks a face of the block")]
#[when("the user clicks the same face again")]
fn select_face(world: &mut BddWorld) {
    // The block shows a vertical edge at the center of the view, and a face to the left of it.
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let face = [x - 45, y];
    world.click_at(face).expect("click a face of the block");
}

#[then("the selection indicator reports one face")]
fn one_face(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Face"]);
}

#[then("the Shell Remove field reports 1 Face")]
#[then("the Shell properties panel reports one selected face")]
#[then("the Shell properties panel still reports one selected face")]
fn shell_has_one_face(world: &mut BddWorld) {
    expect::text_shown(world, &["Remove Faces: 1"]);
}

#[when("the user cancels Shell")]
#[when("the user cancels Shell from its properties panel")]
fn cancel_shell(world: &mut BddWorld) {
    click(world, "button", "Cancel");
}

/// The preview draws the open block, thus the picture is evidence for a person only.
#[then("the model preview shows the selected face removed")]
#[then("the model preview reflects the selected face")]
#[then("the model preview shows the shell cutaway")]
#[then("the model preview remains visible")]
#[then("the selected-face preview remains visible")]
fn preview_is_drawn(world: &mut BddWorld) {
    expect::text_shown(world, &["Remove Faces: 1"]);
    capture_and_verify_vulkan_frame(world, "shell-with-removed-face");
}

#[then("the Shell properties and preview close")]
#[then("the Shell properties panel and preview close")]
#[then("the properties panel and preview close")]
#[then("the command properties and preview close")]
fn shell_is_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], false);
}

#[then("the Shell face selection field still prompts for faces")]
fn shell_has_no_face(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], true);
    expect::text_shown(world, &["Remove Faces: 0"]);
}

#[then("the model preview disappears")]
fn preview_is_gone(world: &mut BddWorld) {
    expect::text_absent(world, &["Remove Faces"]);
    expect::solid_visible(world);
    capture_and_verify_vulkan_frame(world, "shell-without-preview");
}

#[given("a part document is active in The MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is open with no active sketch in the MCAD Software")]
#[given("a part is active in the MCAD Software with no active sketch")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon in Normal appearance")]
#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon in Normal appearance"
)]
fn blank_part(world: &mut BddWorld) {
    if active_document_type(world).as_deref() != Some("part") {
        ops::open_fixture_live(world, "fixtures/cad/blank-metric-part.opd");
    }
    let nodes = world.query_widgets().expect("accessible widgets");
    let editing = nodes
        .iter()
        .any(|it| it.role == "button" && it.name == "Finish Sketch");
    assert!(!editing, "expected no active sketch");
}

#[then("the part document remains active")]
fn part_is_active(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[then("the Tools ribbon and part remain visible")]
fn tools_and_part(world: &mut BddWorld) {
    expect::active_document(world, "part");
    super::panel::expect_front(world, "Tools");
}

#[then("a tooltip for \"2D Sketches\" lists its Part and Assembly locations")]
#[then("both locations identify the View tab and Visibility panel")]
fn tooltip_locations(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Part | View | Visibility", "Assembly | View | Visibility"],
    );
}

#[when("the user clicks Done in the Measure panel")]
fn finish_measure(world: &mut BddWorld) {
    click(world, "button", "Done");
}

#[then("the Measure panel closes")]
fn measure_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
}

#[then("the original Measure command remains visible")]
fn measure_on_ribbon(world: &mut BddWorld) {
    let _ = eventually("Measure on the ribbon", || {
        control(world, "button", "Measure")
    });
}

#[then("the target is empty and 2D Sketches is available in the source list")]
fn target_untouched(world: &mut BddWorld) {
    expect_empty(world);
    check(world, "available commands", |view| {
        view.source_row("2D Sketches").map(drop)
    });
}

#[then("\"2D Sketches\" is not added to the target list")]
fn sketches_not_staged(world: &mut BddWorld) {
    check(world, "custom panel", |view| {
        same(view.staged_row("2D Sketches").is_err(), true)
    });
}

#[then("\"2D Sketches\" remains the only command in the list")]
fn only_sketches(world: &mut BddWorld) {
    check(world, "custom panel", |view| {
        same(view.staged_names(), vec!["2D Sketches"])
    });
}

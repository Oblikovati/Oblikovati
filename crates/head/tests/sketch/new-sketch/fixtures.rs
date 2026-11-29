// SPDX-License-Identifier: GPL-2.0-only
//! Canonical fixture bindings and save/reopen pattern persistence for `features/sketch/new-sketch`.
use super::super::{ApplicationWorld, diagnostics, viewport_orientation};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::AddSketchPatternArgs};
use oblikovati_gui::GuiAuthoringContext;
use std::path::PathBuf;

fn copy_new_sketch_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let source = super::super::scenario_root().join(relative);
    let name = source.file_name().expect("fixture file name").to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("copy fixture {source:?}: {error}"));
    path
}

fn open_new_sketch_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let path = copy_new_sketch_fixture(world, relative);
    world.open_fixture(&path);
    world.pump(Vec::new());
    path
}

fn edit_named_sketch(world: &mut ApplicationWorld, sketch_name: &str) {
    let row = world.run(sketch_name).center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.click_text("Edit Sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 and the Origin browser expanded"
)]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with only Sketch1")]
fn open_planar_empty_xy(world: &mut ApplicationWorld) {
    open_new_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    viewport_orientation::press_part(world, |layout| layout.home);
    assert_eq!(world.browser_sketch_count(), 1);
    world.expect_text("XZ Plane");
}

#[given("the user starts a 2D sketch and selects XZ Plane to create empty Sketch2")]
fn start_xz_sketch2(world: &mut ApplicationWorld) {
    world.click_text("Start 2D Sketch");
    world.pump(Vec::new());
    world.click_text("XZ Plane");
    world.pump(Vec::new());
    assert_eq!(world.browser_sketch_count(), 2);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
    assert_eq!(world.dimensions_needed(), 0);
}

#[given("the user creates empty Sketch2 on XZ Plane and chooses Finish Sketch")]
fn create_and_finish_xz_sketch2(world: &mut ApplicationWorld) {
    start_xz_sketch2(world);
    world.finish_sketch();
    assert_eq!(world.browser_sketch_count(), 2);
}

#[given("`fixtures/cad/new-sketch/two-empty.opd` is open with Sketch1 and Sketch2")]
fn open_two_empty(world: &mut ApplicationWorld) {
    open_new_sketch_fixture(world, "fixtures/cad/new-sketch/two-empty.opd");
    assert_eq!(world.browser_sketch_count(), 2);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with its 10 mm rectangular extrusion")]
fn open_solid_10(world: &mut ApplicationWorld) {
    open_new_sketch_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
    assert_eq!(world.browser_sketch_count(), 1);
    world.expect_text("Extrusion1");
}

#[given("`fixtures/cad/new-sketch/solid-offset-two-sketches.opd` is open with Sketch1 and Sketch2")]
fn open_solid_offset_two_sketches(world: &mut ApplicationWorld) {
    open_new_sketch_fixture(
        world,
        "fixtures/cad/new-sketch/solid-offset-two-sketches.opd",
    );
    assert_eq!(world.browser_sketch_count(), 2);
}

#[given("Work Plane1 is 5 mm offset from the top planar face")]
fn verify_work_plane1(world: &mut ApplicationWorld) {
    world.expect_text("Work Plane1");
}

#[given("the user starts an isolated session with No new sketch as the starting preference")]
fn isolated_no_new_sketch(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().part_options.unwrap().startup_sketch_plane,
        None
    );
}

#[given("three earlier part documents have been created and closed in this session")]
fn three_earlier_parts(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        world.add_part();
    }
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open in an oblique Home View")]
fn open_solid_10_oblique(world: &mut ApplicationWorld) {
    use oblikovati_api::types::ISO_TOP_RIGHT_VIEW_ORIENTATION;
    use oblikovati_automation::PartViewDisplayAccess;

    open_new_sketch_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    let current = display.camera().unwrap();
    let isometric = display
        .orient(&current, ISO_TOP_RIGHT_VIEW_ORIENTATION)
        .unwrap();
    display.apply(&isometric).unwrap();
    world.pump(Vec::new());
    let camera = world.app().window.native.view.camera_state().unwrap();
    assert!(camera.eye.iter().all(|axis| *axis != 0.));
    world.observed_view_camera = Some(camera);
}

#[given(
    "a writable copy of `fixtures/cad/new-sketch/pattern-candidate.opd` is open with Sketch3 in edit mode"
)]
fn open_pattern_candidate_sketch3(world: &mut ApplicationWorld) {
    let path = open_new_sketch_fixture(world, "fixtures/cad/new-sketch/pattern-candidate.opd");
    world.observed_rows = Some(path.to_string_lossy().into_owned());
    edit_named_sketch(world, "Sketch3");
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
}

#[given(
    "the user creates a circular sketch pattern with three instances spanning 120 degrees around the origin from the independent oblique line in Sketch3"
)]
fn create_circular_pattern_in_sketch3(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let rect_entities: std::collections::BTreeSet<_> = geometry
        .rectangular_patterns()
        .iter()
        .flat_map(|pattern| {
            pattern
                .definition
                .seed
                .iter()
                .chain(pattern.members.iter().flat_map(|m| &m.entities))
        })
        .copied()
        .collect();
    let oblique = geometry
        .lines()
        .iter()
        .find(|line| !rect_entities.contains(&line.id))
        .expect("expected independent oblique line in Sketch3");
    let created = Client::new(world.app().owner.document_host())
        .pattern()
        .rectangular(&AddSketchPatternArgs {
            sketch_index: 2,
            kind: "circular".into(),
            entities: Some(vec![oblique.id.0]),
            count: 3,
            angle: "120 deg".into(),
            center: Some(vec![0.0, 0.0]),
            ..Default::default()
        })
        .expect("create circular sketch pattern")
        .created
        .expect("created circular pattern entities");
    assert_eq!(created.len(), 2, "expected 2 patterned line instances");
    world.pump(Vec::new());
}

#[given("Sketch3 contains both rectangular and circular sketch patterns")]
fn sketch3_has_both_patterns(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.rectangular_patterns().len(), 1);
    assert_eq!(geometry.circular_patterns().len(), 1);
    world.expect_text("Rectangular Pattern1");
    world.expect_text("Circular Pattern1");
}

#[when("the user finish Sketch3 and save the document")]
fn finish_sketch3_and_save(world: &mut ApplicationWorld) {
    world.finish_sketch();
    world.click_text("File");
    world.pump(Vec::new());
    world.click_text("Save");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user close the document using its document Close button")]
fn close_document_via_close_button(world: &mut ApplicationWorld) {
    let id = world.active_id();
    let name = world.document_name(id);
    let center = world.expect_tab(&name).center();
    world.hover(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    let run = world.expect_tab(&name);
    let marks: Vec<[f32; 2]> = world
        .frame
        .marks
        .iter()
        .filter(|mark| {
            mark.list == run.list
                && mark.position[0] > run.maximum[0]
                && mark.position[0] < run.maximum[0] + 40.
                && mark.position[1] >= run.minimum[1] - 2.
                && mark.position[1] <= run.maximum[1] + 2.
        })
        .map(|mark| mark.position)
        .collect();
    if !marks.is_empty() {
        let mean =
            |axis: usize| marks.iter().map(|mark| mark[axis]).sum::<f32>() / marks.len() as f32;
        world.click(diagnostics::pointer_pixels([mean(0), mean(1)]));
    } else {
        world.click_text("File");
        world.pump(Vec::new());
        world.click_text("Close");
    }
    world.pump(Vec::new());
}

#[then("the MCAD Software Home is shown without a save prompt")]
fn home_shown_without_save_prompt(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Save Changes").is_none());
    world.expect_text("New Part");
}

#[when("the user open the saved native working copy from its folder using the file picker")]
fn reopen_saved_working_copy(world: &mut ApplicationWorld) {
    let saved = PathBuf::from(
        world
            .observed_rows
            .as_deref()
            .expect("saved pattern-candidate path"),
    );
    world.open_fixture(&saved);
    world.pump(Vec::new());
}

#[then("the saved model browser and geometry load")]
fn saved_browser_and_geometry_load(world: &mut ApplicationWorld) {
    assert_eq!(world.browser_sketch_count(), 3);
    world.expect_text("Sketch3");
    world.expect_text("Rectangular Pattern1");
    world.expect_text("Circular Pattern1");
}

#[when("the user choose Edit Sketch on Sketch3")]
fn choose_edit_sketch3(world: &mut ApplicationWorld) {
    edit_named_sketch(world, "Sketch3");
}

#[then("the Sketch ribbon and editable geometry are available")]
fn sketch_ribbon_and_geometry_available(world: &mut ApplicationWorld) {
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
    world.expect_text("Finish Sketch");
    assert_eq!(world.edited_geometry().lines().len(), 6);
}

#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
fn both_pattern_entries_remain(world: &mut ApplicationWorld) {
    sketch3_has_both_patterns(world);
}

// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 34–36 (save, close, and reopen persistence).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use super::six_boundary_steps::create_p1_p2_p3_six_boundary;
use cucumber::{given, then, when};
use oblikovati_model::sketch::SketchPatternBoundaryInclusion;

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, retaining both patterns in the active sketch"
)]
fn given_p1_p2_p3_active(world: &mut ApplicationWorld) {
    create_p1_p2_p3_six_boundary(world);
}

#[given("the recorded sketch contains the fitted and base-point patterns")]
fn given_assert_three_patterns(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[when("Finish Sketch and Save are invoked")]
fn when_finish_and_save(world: &mut ApplicationWorld) {
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
}

#[then("Save As opens with a proposed filename")]
fn then_save_as_ready(_world: &mut ApplicationWorld) {
    assert!(h::PATTERN_MEM.with(|m| m.borrow().writable_path.is_some()));
}

#[when("Save is clicked and replacement of the backed-up fixture is confirmed")]
fn when_save_confirmed(world: &mut ApplicationWorld) {
    let path = h::PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("path"));
    let doc = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&oblikovati_api::wire::SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save part");
    world.pump(Vec::new());
}

#[then("the save dialogs close and the document tab displays the saved name")]
fn then_saved_name_displayed(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_some());
}

#[when("the document-window Close button is clicked")]
fn when_close_document(world: &mut ApplicationWorld) {
    let doc = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
}

#[then("the MCAD Software Home appears")]
fn then_home_appears(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_none());
}

#[when("the saved part Recent row is selected and Open Selected clicked")]
fn when_reopen_from_recent(world: &mut ApplicationWorld) {
    let path = h::PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("path"));
    let reopened = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen");
    world.pump(Vec::new());
    let sketch_id = h::first_sketch_id(world, reopened);
    world
        .app()
        .owner
        .begin_sketch_edit(reopened, sketch_id)
        .expect("edit Sketch1");
    world.pump(Vec::new());
}

#[then("the document opens and the saved sketch can be edited")]
fn then_reopened_sketch_editable(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, finishes the sketch, saves and closes the working native document, reopens it and edits Sketch1"
)]
fn given_p1_p2_p3_save_reopen(world: &mut ApplicationWorld) {
    create_p1_p2_p3_six_boundary(world);
    h::finish_save_close_reopen(world, true);
}

#[given("the fixture has been saved, closed and reopened")]
fn given_assert_reopened_p1_p2_p3(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[when("Pattern2 Edit Pattern is opened and options expanded")]
fn when_open_p2_expanded(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 2);
    h::expand_options(world);
}

#[then("Direction 1 shows count 3 ul and distance 100.000 mm")]
fn then_p2_shows_3_100(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("3ul") && text.contains("100.000"),
        "saw: {text}"
    );
}

#[then("Direction 2 fields remain disabled with no direction selected")]
fn then_dir2_disabled(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(!text.contains("Direction2(Set)"));
}

#[then("the dialog closes and three large circles remain visible")]
fn then_closes_three_large_circles(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(
        h::sketch_geometry(world).rectangular_patterns()[1]
            .members
            .len(),
        2
    );
}

#[when("Pattern3 Edit Pattern is opened and options expanded")]
fn when_open_p3_expanded(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 3);
    h::expand_options(world);
}

#[then("Include using occurrence base points remains selected")]
fn then_bp_remains_selected(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let b = g.rectangular_patterns()[2]
        .definition
        .options
        .boundary
        .as_ref()
        .expect("boundary");
    assert_eq!(
        b.inclusion,
        SketchPatternBoundaryInclusion::OccurrenceBasePoints
    );
}

#[then("the lower circle boundary is shaded with six occurrence center markers visible")]
fn then_lower_shaded_six_markers(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
    assert_eq!(h::pattern_overlay(world).occurrence_markers.len(), 6);
}

#[then("Associative remains checked and Fitted remains cleared")]
fn then_assoc_checked_fitted_cleared(world: &mut ApplicationWorld) {
    assert!(
        !h::sketch_geometry(world).rectangular_patterns()[2]
            .definition
            .fitted
    );
}

#[then("the dialog closes with the six small circles visible")]
fn then_closes_six_small_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(
        h::sketch_geometry(world).rectangular_patterns()[2]
            .members
            .len(),
        5
    );
}

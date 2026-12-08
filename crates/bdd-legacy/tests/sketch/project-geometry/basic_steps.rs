// SPDX-License-Identifier: GPL-2.0-only
//! BDD step bindings for `features/sketch/project-geometry` Scenarios 01–06.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_api::wire::AddSketchImageArgs;
use oblikovati_model::sketch::SketchEntityConstraintState;

// --- Scenario 01, 03, 04: source-circle.opd ---

#[given("a writable copy of `fixtures/cad/project-geometry/source-circle.opd` is open")]
fn open_source_circle(world: &mut ApplicationWorld) {
    h::open_writable_fixture(world, "fixtures/cad/project-geometry/source-circle.opd");
}

#[given("source Sketch1 is visible and contains the circle")]
fn source_sketch1_visible_circle(world: &mut ApplicationWorld) {
    assert!(
        h::sketch_visible(world, "Sketch1"),
        "expected Sketch1 visible"
    );
    assert_eq!(
        h::sketch_geometry(world, "Sketch1").circles().len(),
        1,
        "expected circle in Sketch1"
    );
}

#[given("destination Sketch2 is being edited")]
fn destination_sketch2_edited(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch2");
}

#[given("source Sketch1 is visible and destination Sketch2 is being edited")]
fn source_sketch1_visible_dest_sketch2_edited(world: &mut ApplicationWorld) {
    source_sketch1_visible_circle(world);
    destination_sketch2_edited(world);
}

#[when("the user invoke Project Geometry and select the outer source circle")]
fn invoke_project_select_source_circle(world: &mut ApplicationWorld) {
    let src = h::sketch_geometry(world, "Sketch1");
    let circle = src.circles().first().copied().expect("Sketch1 circle");
    let c = src.point(circle.center).expect("center").position;
    h::start_project_geometry(world);
    h::click_sketch_curve_in(world, "Sketch1", [c[0] + circle.radius, c[1]]);
}

#[when("the user press Escape and hide Sketch1")]
fn escape_and_hide_sketch1(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::set_sketch_visibility(world, "Sketch1", false);
}

#[then("a yellow projected circle remains in Sketch2")]
fn yellow_projected_circle_remains_sketch2(world: &mut ApplicationWorld) {
    assert!(
        !h::sketch_visible(world, "Sketch1"),
        "Sketch1 should be hidden"
    );
    let g = h::sketch_geometry(world, "Sketch2");
    assert_eq!(
        g.circles().len(),
        1,
        "expected 1 projected circle in Sketch2"
    );
    let cid = g.circles()[0].id;
    let states = h::entity_states(world, "Sketch2");
    assert_eq!(
        states.get(&cid),
        Some(&SketchEntityConstraintState::Projected)
    );
}

// --- Scenario 02: active-circle.opd ---

#[given(
    "a writable copy of `fixtures/cad/project-geometry/active-circle.opd` is open with Sketch3 being edited"
)]
fn open_active_circle_sketch3(world: &mut ApplicationWorld) {
    h::open_writable_fixture(world, "fixtures/cad/project-geometry/active-circle.opd");
    h::edit_sketch_by_name(world, "Sketch3");
}

#[given("its circle belongs to active Sketch3")]
fn circle_belongs_to_active_sketch3(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world, "Sketch3").circles().len(), 1);
}

#[when("the user invoke Project Geometry and select that circle")]
fn invoke_project_select_active_circle(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    let circle = g.circles().first().copied().expect("Sketch3 circle");
    let c = g.point(circle.center).expect("center").position;
    h::start_project_geometry(world);
    h::click_sketch_curve_in(world, "Sketch3", [c[0] + circle.radius, c[1]]);
}

#[then("no new projected result is visibly isolated in this trial")]
fn no_new_projected_result(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    assert_eq!(
        g.circles().len(),
        1,
        "no duplicate circle should be created"
    );
    let doc = h::active_doc(world);
    let sid = h::sketch_id_by_name(world, "Sketch3");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    assert!(
        session
            .snapshot()
            .sketches
            .get(sid)
            .expect("Sketch3")
            .geometry_projections()
            .is_empty(),
        "expected no geometry projections when clicking active sketch"
    );
}

// --- Scenario 03: Cancel before selecting ---

#[when("the user invoke Project Geometry without selecting a reference")]
fn invoke_project_without_selecting(world: &mut ApplicationWorld) {
    h::start_project_geometry(world);
}

#[then("the sketch returns to its prior geometry without an added visible projection")]
fn sketch_returns_prior_without_projection(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_project_geometry.is_none());
    world.expect_ready();
    let g = h::sketch_geometry(world, "Sketch2");
    assert!(g.circles().is_empty() && g.lines().is_empty() && g.arcs().is_empty());
}

// --- Scenario 04: History traversal ---

#[given(
    "the user edits Sketch2, projects the visible Sketch1 circle, exits Project Geometry and hides Sketch1 in this session"
)]
fn setup_projected_circle_and_hide(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch2");
    invoke_project_select_source_circle(world);
    escape_and_hide_sketch1(world);
}

#[given("the projected circle and hidden source are present")]
fn projected_circle_and_hidden_source_present(world: &mut ApplicationWorld) {
    yellow_projected_circle_remains_sketch2(world);
}

thread_local! {
    static FIRST_UNDO_RESTORED_SKETCH1: std::cell::Cell<Option<bool>> =
        const { std::cell::Cell::new(None) };
}

#[when("the user use the captured two Undo and two Redo actions")]
fn two_undo_two_redo(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let first_undo_visible = h::sketch_visible(world, "Sketch1");
    FIRST_UNDO_RESTORED_SKETCH1.with(|slot| slot.set(Some(first_undo_visible)));
    world.undo();
    world.pump(Vec::new());
    assert!(
        h::sketch_geometry(world, "Sketch2").circles().is_empty(),
        "second Undo should remove projected circle"
    );
    world.redo();
    world.pump(Vec::new());
    assert_eq!(
        h::sketch_geometry(world, "Sketch2").circles().len(),
        1,
        "first Redo should restore projected circle"
    );
    world.redo();
    world.pump(Vec::new());
}

#[then("the first Undo restores source visibility")]
fn first_undo_restored_visibility(world: &mut ApplicationWorld) {
    assert_eq!(
        FIRST_UNDO_RESTORED_SKETCH1.with(|slot| slot.get()),
        Some(true),
        "first Undo should restore Sketch1 visibility"
    );
    assert!(
        !h::sketch_visible(world, "Sketch1"),
        "final Redo should hide Sketch1 again"
    );
}

#[then("the final Redo restores the isolated yellow projected circle")]
fn final_redo_restores_yellow_circle(world: &mut ApplicationWorld) {
    yellow_projected_circle_remains_sketch2(world);
}

// --- Scenario 05: arc-line.opd ---

#[given(
    "a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open with Sketch3 being edited"
)]
fn open_arc_line_sketch3(world: &mut ApplicationWorld) {
    h::open_writable_fixture(world, "fixtures/cad/project-geometry/arc-line.opd");
    h::edit_sketch_by_name(world, "Sketch3");
}

#[given("Sketch2 is visible and contains the arc and 10 mm d0 line")]
fn sketch2_visible_arc_and_line(world: &mut ApplicationWorld) {
    assert!(h::sketch_visible(world, "Sketch2"));
    let g = h::sketch_geometry(world, "Sketch2");
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.lines().len(), 1);
}

#[given("Sketch3 uses the same YZ plane")]
fn sketch3_uses_yz_plane(world: &mut ApplicationWorld) {
    let p2 = h::sketch_plane(world, "Sketch2");
    let p3 = h::sketch_plane(world, "Sketch3");
    assert_eq!(p2.normal(), p3.normal());
}

#[when("the user select the upper arc and then the line with Project Geometry")]
fn select_upper_arc_and_line(world: &mut ApplicationWorld) {
    let src = h::sketch_geometry(world, "Sketch2");
    let arc = src.arcs()[0];
    let c = src.point(arc.center).expect("arc center").position;
    let a = src.point(arc.start).expect("arc start").position;
    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
    let line = src.lines()[0];
    let p0 = src.point(line.endpoints[0]).expect("p0").position;
    let p1 = src.point(line.endpoints[1]).expect("p1").position;
    h::start_project_geometry(world);
    h::click_sketch_curve_in(world, "Sketch2", [c[0], c[1] + r]);
    h::click_sketch_curve_in(
        world,
        "Sketch2",
        [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
    );
}

#[when("the user press Escape and hide source Sketch2")]
fn escape_and_hide_sketch2(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::set_sketch_visibility(world, "Sketch2", false);
}

#[then("the yellow arc, center point and line remain visible")]
fn yellow_arc_center_and_line_visible(world: &mut ApplicationWorld) {
    assert!(!h::sketch_visible(world, "Sketch2"));
    let g = h::sketch_geometry(world, "Sketch3");
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.lines().len(), 1);
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&g.arcs()[0].id),
        Some(&SketchEntityConstraintState::Projected)
    );
    assert_eq!(
        states.get(&g.arcs()[0].center),
        Some(&SketchEntityConstraintState::Projected)
    );
    assert_eq!(
        states.get(&g.lines()[0].id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[then("Sketch3 reports Fully Constrained")]
#[then("the sketch reports Fully Constrained")]
fn sketch_reports_fully_constrained(world: &mut ApplicationWorld) {
    world.expect_status("Fully Constrained");
}

// --- Scenario 06: Bitmap interior click ---

#[given("a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open")]
fn open_arc_line(world: &mut ApplicationWorld) {
    h::open_writable_fixture(world, "fixtures/cad/project-geometry/arc-line.opd");
}

#[given(
    "the user edits Sketch2 and inserts `fixtures/cad/sketch-image/checkerboard.bmp` as a linked image away from its arc and line"
)]
fn edit_sketch2_insert_checkerboard(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch2");
    let img_path =
        super::super::super::scenario_root().join("fixtures/cad/sketch-image/checkerboard.bmp");
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .sketch()
        .add_image(&AddSketchImageArgs {
            sketch_index: 1,
            ref_: img_path.to_string_lossy().into_owned(),
            anchor: Some(vec![3.0, -2.0]),
            width: "20 mm".into(),
            height: "20 mm".into(),
            rotation: String::new(),
            opacity: 1.0,
        })
        .expect("add linked bitmap image to Sketch2");
    world.pump(Vec::new());
}

#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
fn finish_sketch2_edit_sketch3(world: &mut ApplicationWorld) {
    h::finish_active_sketch(world);
    h::set_sketch_visibility(world, "Sketch2", true);
    h::edit_sketch_by_name(world, "Sketch3");
}

#[given("the user invokes Project Geometry and selects the source arc and line")]
fn given_invoke_project_select_arc_and_line(world: &mut ApplicationWorld) {
    select_upper_arc_and_line(world);
}

#[given("Project Geometry is accepting references")]
fn project_geometry_accepting_references(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_project_geometry,
        Some(oblikovati_gui::GuiSketchProjectGeometryMode::Project)
    );
}

#[when("the user click inside the linked bitmap away from its boundary")]
fn click_inside_linked_bitmap(world: &mut ApplicationWorld) {
    h::click_sketch_curve_in(world, "Sketch2", [4.0, -1.0]);
}

#[when("the user exit the command and hide the source sketch")]
fn exit_command_and_hide_source(world: &mut ApplicationWorld) {
    escape_and_hide_sketch2(world);
}

#[then("no bitmap outline or bitmap content appears among the isolated yellow projections")]
fn no_bitmap_among_projections(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.lines().len(), 1);
    let doc = h::active_doc(world);
    let sid = h::sketch_id_by_name(world, "Sketch3");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    assert!(
        session
            .snapshot()
            .sketches
            .get(sid)
            .expect("Sketch3")
            .images()
            .is_empty(),
        "no bitmap content should appear in Sketch3"
    );
}

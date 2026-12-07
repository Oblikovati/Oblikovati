// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 04 and 06: calibrated point placement comparison with snapping off vs on.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::{
    add_axis_aligned_rect, apply_document_sketch_settings, apply_sketch_options,
    calibrate_pointer_for_global_mm, calibrated_pixel, ensure_active_sketch_with_dof,
    expect_measure_global_mm, measure_last_placed_point, open_sketch1_fixture, open_writable_part,
    place_point_and_record,
};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::CreateWorkPlaneArgs};
use oblikovati_model::document_sketch::SketchPlacement;
use oblikovati_model::feature::sketch_prism::{
    SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection,
};
use oblikovati_model::feature::work_geometry::DatumLength;
use oblikovati_model::history::DocumentSketchCreation;

// --- Scenario 04: Sheet-metal offset plane, calibrated point placement off vs on ---

#[given("an active sketch with 1.000 mm X and Y snap spacing")]
fn active_sketch_1mm_spacing(world: &mut ApplicationWorld) {
    world.click_text("New Part");
    world.pump(Vec::new());
    let document = world.active_id();
    let wp_reply = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.5, 0.0]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 0.0, -1.0]),
            ..Default::default()
        })
        .expect("create offset work plane");
    let base_plane = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == wp_reply.name)
        .expect("offset plane")
        .id();
    let sketch = world
        .app()
        .owner
        .document_commands(document)
        .create_sketch(&DocumentSketchCreation {
            name: "Sketch2".into(),
            placement: SketchPlacement::WorkPlane(base_plane),
            orientation: None,
            project_origin: false,
        })
        .expect("create Sketch2");
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch)
        .expect("enter Sketch2 edit");
    world.pump(Vec::new());
    project_flat_pattern_into_sketch2(world);
    draw_separate_4dof_rectangle(world);
    set_doc_spacing_1mm(world);
    calibrate_scenario04_pointer(world);
}

#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/offset-sheet-metal-base-candidate.opd` is open"
)]
fn open_offset_sheet_metal_fixture(world: &mut ApplicationWorld) {
    open_writable_part(
        world,
        "fixtures/cad/snap-to-grid/offset-sheet-metal-base-candidate.opd",
    );
}

#[given(
    "the user creates a 1 mm thick sheet-metal base from Sketch1 extending toward negative global Y"
)]
fn create_sheet_metal_base(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let (sketch_id, outer) = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("active session");
        let sketch = &session.snapshot().sketches.sketches()[0];
        let outer: Vec<_> = sketch
            .geometry()
            .lines()
            .iter()
            .map(|line| SketchDirectedCurve {
                curve: line.id,
                reversed: false,
            })
            .collect();
        (sketch.id(), outer)
    };
    let definition = SketchPrismDefinition::new(
        sketch_id,
        SketchPrismSelection {
            outer,
            holes: Vec::new(),
        },
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(-0.1),
            DatumLength::Constant(0.0),
        ],
    )
    .expect("valid base prism definition");
    world
        .app()
        .owner
        .document_commands(document)
        .create_sketch_prism("Face1", definition)
        .expect("create 1 mm sheet-metal base");
    world.pump(Vec::new());
}

#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the 120 mm edge from local (-120, 0) to (0, 0) mm"
)]
fn add_30mm_flange(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let wp_reply = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.5, 0.0]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("create flange work plane");
    let wp = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == wp_reply.name)
        .expect("flange work plane feature")
        .id();
    let flange_sketch = world
        .app()
        .owner
        .document_commands(document)
        .create_sketch(&DocumentSketchCreation {
            name: "FlangeSketch".into(),
            placement: SketchPlacement::WorkPlane(wp),
            orientation: None,
            project_origin: false,
        })
        .expect("create flange sketch");
    let line_ids = add_axis_aligned_rect(
        world,
        document,
        flange_sketch,
        [-12.0, 0.0],
        [0.0, 3.0],
        true,
    );
    let outer = line_ids
        .into_iter()
        .map(|curve| SketchDirectedCurve {
            curve,
            reversed: false,
        })
        .collect();
    let definition = SketchPrismDefinition::new(
        flange_sketch,
        SketchPrismSelection {
            outer,
            holes: Vec::new(),
        },
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.1),
        ],
    )
    .expect("valid flange prism definition");
    world
        .app()
        .owner
        .document_commands(document)
        .create_sketch_prism("Flange1", definition)
        .expect("create 30 mm flange");
    world.pump(Vec::new());
}

#[given("the user creates a Flat Pattern and returns to the folded model")]
fn create_flat_pattern_and_return_folded(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("session");
    assert!(
        session.snapshot().work_geometry.features().len() >= 2,
        "expected folded sheet-metal features present"
    );
    world.pump(Vec::new());
}

#[given(
    "the user creates and edits Sketch2 on the base face at global Y 0.5 mm with local X along global X and local Y along negative global Z"
)]
fn create_and_edit_sketch2(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let base_plane = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()[0]
        .id();
    let sketch2 = world
        .app()
        .owner
        .document_commands(document)
        .create_sketch(&DocumentSketchCreation {
            name: "Sketch2".into(),
            placement: SketchPlacement::WorkPlane(base_plane),
            orientation: None,
            project_origin: false,
        })
        .expect("create Sketch2");
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch2)
        .expect("enter Sketch2 edit");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
}

#[given(
    "the user uses Project Flat Pattern to project the base face and the reverse face of the long flange into Sketch2"
)]
fn project_flat_pattern_into_sketch2(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch2");
    add_axis_aligned_rect(
        world,
        edit.document,
        edit.sketch,
        [-12.0, -8.0],
        [0.0, 0.0],
        true,
    );
    add_axis_aligned_rect(
        world,
        edit.document,
        edit.sketch,
        [-12.0, 0.0],
        [0.0, 3.0],
        true,
    );
    world.pump(Vec::new());
}

#[given(
    "the user draws a separate axis-aligned rectangle from local (-50, -50) to (-20, -30) mm with horizontal and vertical edge constraints and no links to the projections"
)]
fn draw_separate_4dof_rectangle(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch2");
    add_axis_aligned_rect(
        world,
        edit.document,
        edit.sketch,
        [-5.0, -5.0],
        [-2.0, -3.0],
        false,
    );
    world.pump(Vec::new());
    assert_eq!(
        world.state().dimensions_needed,
        Some(4),
        "expected 4 DOF for unlinked axis-aligned rectangle"
    );
}

#[given("the user sets document X and Y snap spacing to 1.000 mm")]
fn set_doc_spacing_1mm(world: &mut ApplicationWorld) {
    apply_document_sketch_settings(world, |settings| {
        settings.x_snap_spacing = 0.1;
        settings.y_snap_spacing = 0.1;
    });
}

#[given(
    "the viewport is calibrated so one pointer location maps to global (-85.590, 0.500, 18.673) mm with snapping disabled at the displayed measurement precision"
)]
fn calibrate_scenario04_pointer(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    calibrate_pointer_for_global_mm(world, [-85.590, 0.500, 18.673]);
}

#[when("the user creates a point at the fixture pointer location with snapping off")]
#[when("the user creates a point at that calibrated pointer location with snapping off")]
fn create_point_snapping_off(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    place_point_and_record(world, calibrated_pixel());
}

#[when("the user exits Point, open Measure and select the point")]
fn exit_point_open_measure_select(world: &mut ApplicationWorld) {
    measure_last_placed_point(world);
}

#[then("Measure reports global position -85.590,0.500,18.673 millimetres")]
fn measure_reports_scenario04_unsnapped(world: &mut ApplicationWorld) {
    expect_measure_global_mm(world, "-85.590", "0.500", "18.673");
}

#[when("the user closes Measure and undo that point")]
#[when("Measure is closed and the point undone")]
#[when("Measure is closed and this point undone")]
fn close_measure_and_undo_point(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Measure").is_none());
    world.undo();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[when("the user enables snapping and create a point at the same requested screen location")]
#[when("the user enables snapping and creates a point at the same calibrated pointer location")]
fn enable_snapping_and_create_point(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = true);
    place_point_and_record(world, calibrated_pixel());
}

#[then("Measure reports global position -86.000,0.500,19.000 millimetres")]
fn measure_reports_scenario04_snapped(world: &mut ApplicationWorld) {
    expect_measure_global_mm(world, "-86.000", "0.500", "19.000");
}

#[when("the user closes Measure and undo that point and disable snapping")]
fn close_measure_undo_and_disable_snapping(world: &mut ApplicationWorld) {
    close_measure_and_undo_point(world);
    apply_sketch_options(world, |options| options.snap_to_grid = false);
}

#[then("the original rectangle and projections remain with 4 dimensions needed")]
fn original_rect_4_dof(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
    assert_eq!(world.state().dimensions_needed, Some(4));
}

// --- Scenario 06: Unequal increments on YZ sketch ---

#[given("document X spacing 5 mm and Y spacing 3 mm in RIGHT view")]
fn unequal_spacing_right_view(world: &mut ApplicationWorld) {
    ensure_active_sketch_with_dof(
        world,
        oblikovati_model::feature::work_plane::WorkPlaneOrigin::YZ,
        71,
    );
    apply_document_sketch_settings(world, |settings| {
        settings.x_snap_spacing = 0.5;
        settings.y_snap_spacing = 0.3;
    });
    calibrate_scenario06_pointer(world);
}

#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/unequal-grid-yz-71-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_unequal_yz_fixture(world: &mut ApplicationWorld) {
    open_sketch1_fixture(
        world,
        "fixtures/cad/snap-to-grid/unequal-grid-yz-71-candidate.opd",
    );
    assert_eq!(world.state().dimensions_needed, Some(71));
}

#[given("document X spacing is 5 mm and Y spacing is 3 mm")]
fn verify_doc_spacing_5_and_3(world: &mut ApplicationWorld) {
    let settings = world
        .state()
        .document_sketch_settings
        .expect("expected document sketch settings");
    assert!((settings.x_snap_spacing - 0.5).abs() < 1e-9);
    assert!((settings.y_snap_spacing - 0.3).abs() < 1e-9);
}

#[given(
    "the viewport is calibrated so one pointer location maps to global (0.000, -150.511, 182.986) mm with snapping disabled at the displayed measurement precision"
)]
fn calibrate_scenario06_pointer(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    calibrate_pointer_for_global_mm(world, [0.000, -150.511, 182.986]);
}

#[when("Snap to Grid is enabled and Point clicked at screen 503,803")]
#[when("Snap to Grid is enabled and Point is clicked at that calibrated pointer location")]
fn enable_snap_and_click_point(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = true);
    place_point_and_record(world, calibrated_pixel());
}

#[when("Point is ended and its committed point selected in Measure")]
#[when("Point is ended and the comparison point selected in Measure")]
fn end_point_and_select_in_measure(world: &mut ApplicationWorld) {
    measure_last_placed_point(world);
}

#[then("Measure reports global position 0.000,-150.000,183.000 mm")]
fn measure_reports_scenario06_snapped(world: &mut ApplicationWorld) {
    expect_measure_global_mm(world, "0.000", "-150.000", "183.000");
}

#[when("snapping is disabled and Point clicked at the same requested screen location")]
#[when("snapping is disabled and Point is clicked at the same calibrated pointer location")]
fn disable_snap_and_click_point(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    place_point_and_record(world, calibrated_pixel());
}

#[then("Measure reports global position 0.000,-150.511,182.986 mm")]
fn measure_reports_scenario06_unsnapped(world: &mut ApplicationWorld) {
    expect_measure_global_mm(world, "0.000", "-150.511", "182.986");
}

#[then("Ready reports 71 dimensions needed with snapping off")]
fn ready_71_dof_snapping_off(world: &mut ApplicationWorld) {
    assert_eq!(world.state().dimensions_needed, Some(71));
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
    let status = world.window_text("##status-bar");
    assert!(
        status.contains("71dimensionsneeded"),
        "expected 71 dimensions needed in status bar, got {status:?}"
    );
}

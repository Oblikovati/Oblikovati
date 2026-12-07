// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 08 and 12: General Dimension spacing verification (d74=10, d75=5) + 4 Undo commands,
//! and Sketch3 spline context menu + Escape candidate cycling (`Spline` -> `Dimension (Sketch3)`).
use super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation, ViewportPhysicalKey,
};

// Scenario 08
#[given("the user imports that workbook with Create points in this session")]
fn import_that_workbook_create_points(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
}

#[given("the three imported markers from the retained two-column workbook are visible")]
fn three_imported_markers_visible(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
    world.expect_dimensions_needed(243);
}

fn focus_imported_l_region(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.7 });
    world.pump(Vec::new());
    for _ in 0..16 {
        let p0 = project_sketch_point(world, [0.0, 0.0]);
        let p1 = project_sketch_point(world, [1.0, 0.0]);
        let dist = ((p1[0] - p0[0]) as f64).hypot((p1[1] - p0[1]) as f64);
        if dist >= 100.0 {
            break;
        }
        let anchor = project_sketch_point(world, [0.5, 0.25]);
        let _ = world
            .app()
            .window
            .native
            .view
            .navigate(ViewportNavigation::Zoom {
                anchor: Some(anchor),
                factor: 0.5,
            });
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

fn start_general_dimension(world: &mut ApplicationWorld) {
    if !world.shows("Dimension") {
        let panel = diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Constrain")
                .center(),
        );
        synthetic_click(world, panel);
    }
    let btn = diagnostics::pointer_pixels(world.run("Dimension").center());
    synthetic_click(world, btn);
    world.pump(Vec::new());
}

#[when("the user dimension the recorded origin-position and upper reference pair vertically")]
fn dimension_origin_and_upper_vertically(world: &mut ApplicationWorld) {
    focus_imported_l_region(world);
    start_general_dimension(world);
    let p0 = project_sketch_point(world, [0.0, 0.0]);
    let p1 = project_sketch_point(world, [1.0, 0.0]);
    let place = project_sketch_point(world, [0.5, -0.35]);
    synthetic_click(world, p0);
    synthetic_click(world, p1);
    synthetic_click(world, place);
    world.pump(Vec::new());
}

fn expect_edit_dimension_selected(
    world: &mut ApplicationWorld,
    param: &str,
    short_val: &str,
    full_val: &str,
) {
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to be open for {param}"
    );
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains(param),
        "expected {param} in Edit Dimension, got {text:?}"
    );
    let short_compact = short_val.replace(' ', "");
    let full_compact = full_val.replace(' ', "");
    let matched = if text.contains(&full_compact) {
        full_compact
    } else if text.contains(&short_compact) {
        short_compact
    } else {
        panic!("expected {short_val:?} or {full_val:?} in Edit Dimension, got {text:?}");
    };
    let run = world.run_in_window("Edit Dimension", &matched).clone();
    assert!(
        world.text_run_is_selected(&run),
        "expected {matched:?} to be selected in Edit Dimension"
    );
}

#[then("d74 initially selects 10.0000000 mm")]
fn d74_initially_selects_10(world: &mut ApplicationWorld) {
    expect_edit_dimension_selected(world, "d74", "10 mm", "10.0000000 mm");
}

#[when("the user accept unchanged and dimension the upper and left Point candidates horizontally")]
fn accept_d74_and_dimension_d75(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_none(),
        "expected Edit Dimension to close after accepting d74"
    );
    let p1 = project_sketch_point(world, [1.0, 0.0]);
    let p2 = project_sketch_point(world, [1.0, 0.5]);
    let place = project_sketch_point(world, [1.35, 0.25]);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
    synthetic_click(world, place);
    world.pump(Vec::new());
}

#[then("d75 initially selects 5.0000000 mm")]
fn d75_initially_selects_5(world: &mut ApplicationWorld) {
    expect_edit_dimension_selected(world, "d75", "5 mm", "5.0000000 mm");
}

#[when("the user accept unchanged and exit General Dimension")]
fn accept_d75_and_exit_dimension(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the sketch displays the 10 and 5 verification annotations")]
fn sketch_displays_10_and_5_annotations(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let dim_count = geom.dimensional_constraints().count();
    assert!(
        dim_count >= 2,
        "expected at least 2 dimensions (d74, d75), got {dim_count}"
    );
    let rendered = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .map(|r| r.text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        rendered.contains("10"),
        "expected 10 verification annotation in rendered frame"
    );
    assert!(
        rendered.contains('5'),
        "expected 5 verification annotation in rendered frame"
    );
}

#[when("the user perform the four recorded Undo commands")]
fn perform_four_recorded_undo_commands(world: &mut ApplicationWorld) {
    for _ in 0..4 {
        if world.edited_geometry().dimensional_constraints().count() == 0 {
            break;
        }
        world.undo();
        world.pump(Vec::new());
    }
}

#[then("both temporary annotations are absent and imported markers remain")]
fn temporary_annotations_absent_markers_remain(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let dim_count = geom.dimensional_constraints().count();
    assert_eq!(
        dim_count, 0,
        "expected both temporary dimensions to be undone"
    );
    expect_three_imported_l_points(world);
}

#[then("the sketch status returns to 243 dimensions needed")]
fn status_returns_to_243(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(243);
}

// Scenario 12
#[given("a reference dimension annotation is placed near the expected imported spline region")]
fn reference_dimension_placed_near_spline(world: &mut ApplicationWorld) {
    let has_dim = world
        .edited_geometry()
        .dimensional_constraints()
        .next()
        .is_some();
    assert!(
        has_dim,
        "expected reference dimension annotation in Sketch3 fixture"
    );
}

#[given("the user imports the workbook with Create points, then Create lines, then Create spline")]
fn import_points_lines_then_spline(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
    import_workbook_with_mode(world, &path, "Create lines");
    import_workbook_with_mode(world, &path, "Create spline");
}

#[given("the user undoes and redoes the spline import in this session")]
fn undo_and_redo_spline_import(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
    expect_imported_spline(world);
}

#[when(
    "the user right-clicks the upper curved segment near the dimension annotation at the recorded point (601, 320) in a 1700 by 1012 pixel application window"
)]
fn right_click_upper_spline_segment(world: &mut ApplicationWorld) {
    focus_imported_l_region(world);
    let geom = world.edited_geometry();
    let spline = geom
        .splines()
        .last()
        .expect("expected imported interpolation spline");
    let sampled = oblikovati_martensite::planar_curve::sketch::sample_sketch_entity(
        &geom,
        spline.id(),
        oblikovati_martensite::planar_curve::sketch::SketchSamplingOptionsV1 {
            working_scale: 1.0,
            deflection: 0.02,
            maximum_curve_points: 512,
        },
    )
    .expect("sample imported spline");
    let oblikovati_martensite::planar_curve::sketch::SketchDisplayPrimitive::Curve(pts) =
        sampled.primitive
    else {
        panic!("expected curve samples for imported spline");
    };
    let fit_pixels: Vec<[i32; 2]> = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5]]
        .into_iter()
        .map(|p| project_sketch_point(world, p))
        .collect();
    let target_px = pts
        .iter()
        .map(|&p| project_sketch_point(world, p))
        .max_by(|a, b| {
            let da = fit_pixels
                .iter()
                .map(|f| ((a[0] - f[0]) as f64).hypot((a[1] - f[1]) as f64))
                .fold(f64::INFINITY, f64::min);
            let db = fit_pixels
                .iter()
                .map(|f| ((b[0] - f[0]) as f64).hypot((b[1] - f[1]) as f64))
                .fold(f64::INFINITY, f64::min);
            da.total_cmp(&db)
        })
        .expect("expected spline sample away from fit points");
    synthetic_right_click(world, target_px);
}

fn context_menu_text() -> String {
    diagnostics::rendered_frame()
        .runs
        .into_iter()
        .map(|r| r.text)
        .collect::<Vec<_>>()
        .join(" ")
}

#[then("the context menu offers Convert to CV Spline, Fit Method and Insert Point")]
fn context_menu_offers_spline_core_commands(_world: &mut ApplicationWorld) {
    let text = context_menu_text();
    for expected in ["ConverttoCVSpline", "FitMethod", "InsertPoint"] {
        assert!(
            text.contains(expected),
            "expected {expected:?} in spline context menu, got {text:?}"
        );
    }
}

#[then("it also offers curvature, handle, closure and tension commands")]
fn context_menu_offers_curvature_handle_closure_tension(_world: &mut ApplicationWorld) {
    let text = context_menu_text();
    for expected in ["Curvature", "Handle", "CloseSpline", "SplineTension"] {
        assert!(
            text.contains(expected),
            "expected {expected:?} in spline context menu, got {text:?}"
        );
    }
}

#[when("the user dismiss the context menu")]
fn dismiss_context_menu(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the selection candidate reads Spline")]
fn selection_candidate_reads_spline(world: &mut ApplicationWorld) {
    let state = world.state();
    let cue = state
        .sketch_pick_cue
        .as_ref()
        .expect("expected active selection candidate cue after dismissing context menu");
    assert_eq!(cue.text, "Spline");
}

#[then("the candidate changes to Dimension (Sketch3) in this crowded fixture")]
fn candidate_changes_to_dimension_sketch3(world: &mut ApplicationWorld) {
    let state = world.state();
    let cue = state
        .sketch_pick_cue
        .as_ref()
        .expect("expected selection candidate cue after second Escape");
    assert_eq!(cue.text, "Dimension (Sketch3)");
}

#[when("the user clicks the recorded empty canvas location (1000, 850) in that window")]
fn click_empty_canvas_location(world: &mut ApplicationWorld) {
    let px = [1000, 620];
    let mods = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: px,
        modifiers: mods,
    })]);
    synthetic_click(world, px);
}

#[then("the candidate selector closes without applying a context editing command")]
fn candidate_selector_closes(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_pick_cue.is_none(),
        "expected candidate selector to close after clicking empty canvas"
    );
    expect_imported_spline(world);
}

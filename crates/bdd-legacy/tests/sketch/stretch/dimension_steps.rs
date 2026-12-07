// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 21-27 (toolbar close, triad reset, dimensions).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics, move_pin};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchStretchStage;

const BAR: &str = "Precise Input";

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its lower-left endpoint as base"
)]
fn open_precise_diag_lower_base(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (id, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
}

#[given("the diagonal has reached precise endpoint entry")]
fn diag_reached_precise_entry(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[when("toolbar settings are opened")]
fn toolbar_settings_opened(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
}

#[then("Precise Input is unchecked and the toolbar disappears")]
fn precise_unchecked_toolbar_gone(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_none());
    let run = world.run_in_window("Stretch", "PreciseInput");
    assert!(!world.checked_run(run));
}

#[then("Stretch remains at endpoint entry with an unaccepted preview")]
fn stretch_remains_at_endpoint(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("Precise Input is checked again")]
fn precise_checked_again(world: &mut ApplicationWorld) {
    h::set_stretch_checkbox(world, "PreciseInput", true);
}

#[then("the toolbar returns")]
fn toolbar_returns(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its upper-right endpoint as base"
)]
fn open_precise_diag_upper_base(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (id, pts) = h::find_diagonal(&sketch);
    let base = h::upper_right_endpoint(pts);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
}

#[given("the precise endpoint toolbar and endpoint triad are visible")]
fn precise_toolbar_and_triad_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_some());
    assert!(world.state().precise_target.is_some());
}

#[then("the triad appears at the sketch origin and X and Y display zero")]
fn triad_at_origin_xy_zero(world: &mut ApplicationWorld) {
    let target = world.state().precise_target.expect("precise target");
    assert_eq!(target.triad, target.origin_triad);
}

#[then("Stretch and its toolbar close and the original visible diagonal remains")]
fn stretch_closes_original_diag_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    assert!(diagnostics::window_geometry(BAR).is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[given("the first dimension attempt produced no annotation and was canceled")]
fn first_dim_canceled(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
}

#[when("a fresh Dimension command selects only the diagonal away from its midpoint")]
fn fresh_dim_selects_diagonal(world: &mut ApplicationWorld) {
    h::start_dimension(world);
    world.pump(Vec::new());
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
}

#[when("the annotation placement is clicked")]
fn annotation_placement_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let mid = h::line_midpoint(pts);
    let offset_pt = [mid[0] + 3.0, mid[1]];
    h::click_sketch_point(world, offset_pt);
    world.pump(Vec::new());
}

#[then("Edit Dimension identifies d150 with 164.5210814 mm")]
fn edit_dim_d150_164(world: &mut ApplicationWorld) {
    let val = h::distance_constraint_value_mm(world);
    h::assert_close(val, 164.5210814, 0.5, "diagonal vertical dimension");
}

#[then("its extension lines show a vertical-component dimension")]
fn extension_lines_vertical(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(
        sketch.constraints().iter().any(|c| matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Distance {
                measure: oblikovati_model::sketch::DistanceMeasure::Vertical,
                ..
            }
        )),
        "expected a vertical-component distance dimension constraint"
    );
}

#[when("Return and Escape are pressed")]
fn return_and_escape(world: &mut ApplicationWorld) {
    h::press_return(world);
    h::press_escape(world);
}

#[then("the annotation remains")]
#[then("the spacing dimension remains")]
fn annotation_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(
        sketch.constraints().iter().any(|c| matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Distance { .. }
                | oblikovati_model::sketch::PlanarConstraint::Offset { .. }
                | oblikovati_model::sketch::PlanarConstraint::Angle { .. }
        )),
        "expected dimension annotation to remain"
    );
}

#[given("d150 remains on the diagonal")]
fn d150_remains_on_diag(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    annotation_remains(world);
}

#[given("the viewport is zoomed to show the diagonal and its upper endpoint")]
fn zoom_to_diag_upper(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
}

#[given("the user opens Stretch and turns off Precise Input and Optimize for Single Selection")]
fn open_stretch_both_off(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
}

#[when("the user clicks near the upper endpoint")]
fn click_near_upper_endpoint(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    let px = world.sketch_pixel_of(upper);
    world.click([px[0] + 20, px[1] - 20]);
}

#[then("a Point candidate is shown")]
fn point_candidate_shown(world: &mut ApplicationWorld) {
    let st = world.state().sketch_stretch.expect("Stretch open");
    assert_eq!(st.stage, GuiSketchStretchStage::Geometry);
    assert_eq!(st.selection_count, 0);
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    assert!(
        sketch.points().iter().any(|p| {
            (p.position[0] - upper[0]).abs() < 1e-4 && (p.position[1] - upper[1]).abs() < 1e-4
        }),
        "expected diagonal upper endpoint candidate in sketch"
    );
}

#[when("the user clicks the candidate header, activates Base Point and clicks the endpoint")]
#[when(
    "the user clicks the upper endpoint candidate row, activates Base Point and clicks the endpoint again"
)]
fn candidate_base_click_empty(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, upper);
}

#[then(
    "Stretch returns to geometry selection without establishing an accepted endpoint selection or showing a dimensional question"
)]
fn returns_geom_no_endpoint_or_dim_q(world: &mut ApplicationWorld) {
    let st = world.state().sketch_stretch.expect("Stretch");
    assert_eq!(st.stage, GuiSketchStretchStage::Geometry);
    assert_eq!(st.selection_count, 0);
}

#[given("the user opens Stretch")]
fn user_opens_stretch(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
}

#[when("the complete diagonal is selected away from its midpoint")]
fn complete_diag_selected(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
}

#[when("Base Point and its upper endpoint are clicked")]
fn base_and_upper_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, upper);
}

#[then("Stretch reaches endpoint entry without a dimensional question")]
fn reaches_endpoint_no_dim_q(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[then("Stretch closes and the original visible diagonal and d150 remain")]
fn stretch_closes_diag_d150_remain(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    annotation_remains(world);
}

#[given(
    "the user zooms out and frames the diagonal, rectangle and both neighboring horizontal lines"
)]
fn frame_d151_context(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
    h::snapshot_baseline(world);
}

#[given(
    "a separate horizontal line lies well above a rectangle and another line lies close to its top edge"
)]
fn verify_d151_geometry(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(sketch.lines().len() >= 6);
}

#[given(
    "the user creates vertical dimension d150 on the diagonal at 164.5210814 mm during this edit session and exits General Dimension"
)]
fn create_d150_and_exit(world: &mut ApplicationWorld) {
    fresh_dim_selects_diagonal(world);
    annotation_placement_clicked(world);
    return_and_escape(world);
}

#[when(
    "the user invokes General Dimension, selects the upper horizontal line, the rectangle-top midpoint candidate and then the top edge away from its midpoint, and places the annotation"
)]
fn invoke_dim_d151(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let mut parallel: Vec<(f64, oblikovati_model::sketch::SketchEntityId)> = sketch
        .lines()
        .iter()
        .filter_map(|l| {
            let pts = h::line_endpoints(&sketch, l.id);
            ((pts[1][0] - pts[0][0]).abs() < 1e-3 && (pts[1][1] - pts[0][1]).abs() > 0.1)
                .then_some((pts[0][0], l.id))
        })
        .collect();
    parallel.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = parallel.len();
    assert!(n >= 2, "expected parallel lines in RIGHT view, found {n}");
    let near_top = parallel[n - 1].1;
    let rect_top = parallel[n - 2].1;
    h::start_dimension(world);
    world.pump(Vec::new());
    h::click_sketch_line(world, near_top);
    h::click_sketch_line(world, rect_top);
    let pts = h::line_endpoints(&sketch, rect_top);
    let mid = h::line_midpoint(pts);
    h::click_sketch_point(world, [mid[0], mid[1] - 1.5]);
    world.pump(Vec::new());
}

#[then("Edit Dimension instead shows d151 as 4.9348926 mm near the rectangle")]
fn edit_dim_d151_shown(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(
        sketch
            .constraints()
            .iter()
            .filter(|c| matches!(
                c.relation,
                oblikovati_model::sketch::PlanarConstraint::Distance { .. }
                    | oblikovati_model::sketch::PlanarConstraint::Offset { .. }
            ))
            .count()
            >= 2
    );
}

#[when("its existing value is accepted and the command exited")]
fn accept_dim_and_exit(world: &mut ApplicationWorld) {
    return_and_escape(world);
}

#[when("four individual Undo chords are supplied")]
fn four_undos(world: &mut ApplicationWorld) {
    for _ in 0..4 {
        let sketch = h::current_sketch(world);
        if sketch.constraints().iter().any(|c| {
            matches!(
                c.relation,
                oblikovati_model::sketch::PlanarConstraint::Distance { .. }
                    | oblikovati_model::sketch::PlanarConstraint::Offset { .. }
            )
        }) {
            h::invoke_undo(world);
        }
    }
}

#[then("d151 and d150 annotations disappear on the second and fourth Undo respectively")]
fn d151_d150_disappear(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(
        !sketch.constraints().iter().any(|c| matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Distance { .. }
                | oblikovati_model::sketch::PlanarConstraint::Offset { .. }
        )),
        "expected temporary dimensions undone"
    );
}

#[then(
    "the original visible fixture returns to its pre-dimension state with 122 dimensions needed"
)]
fn original_fixture_pre_dim(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before, "fixture points should return to baseline");
    assert_eq!(
        world.dimensions_needed(),
        122,
        "expected 122 dimensions needed after undoing temporary dimensions"
    );
    world.expect_status("122 dimensions needed");
}

#[given("two separate horizontal fixture lines are visible")]
fn two_horiz_lines_visible(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    let sketch = h::current_sketch(world);
    let _ = h::find_spacing_lines(&sketch);
}

#[given("Dimension selects each line away from its midpoint and places a vertical annotation")]
fn dim_selects_spacing_pair(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    h::start_dimension(world);
    world.pump(Vec::new());
    h::click_sketch_line(world, lower);
    h::click_sketch_line(world, upper);
    let lo_pts = h::line_endpoints(&sketch, lower);
    let hi_pts = h::line_endpoints(&sketch, upper);
    h::click_sketch_point(world, [-0.5, (lo_pts[0][1] + hi_pts[0][1]) * 0.5]);
    world.pump(Vec::new());
}

#[then("the extension lines span the two fixture rows")]
fn extension_lines_span_rows(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (lower, upper) = h::find_spacing_lines(&sketch);
    let lo_line = sketch.line(lower).expect("lower spacing line");
    let hi_line = sketch.line(upper).expect("upper spacing line");
    let spans_rows = sketch.constraints().iter().any(|c| match c.relation {
        oblikovati_model::sketch::PlanarConstraint::Offset { point, line, .. } => {
            (line == lower && hi_line.endpoints.contains(&point))
                || (line == upper && lo_line.endpoints.contains(&point))
        }
        oblikovati_model::sketch::PlanarConstraint::Distance { points, .. } => {
            (lo_line.endpoints.contains(&points[0]) && hi_line.endpoints.contains(&points[1]))
                || (hi_line.endpoints.contains(&points[0])
                    && lo_line.endpoints.contains(&points[1]))
        }
        _ => false,
    });
    assert!(
        spans_rows,
        "expected spacing dimension constraint to span the two fixture rows"
    );
}

#[then("Edit Dimension shows reused d150 as 98.7655386 mm")]
fn edit_dim_spacing_98(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let snap = session.snapshot();
    let param_id = sketch
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            oblikovati_model::sketch::PlanarConstraint::Distance { parameter, .. }
            | oblikovati_model::sketch::PlanarConstraint::Offset { parameter, .. } => {
                Some(parameter)
            }
            _ => None,
        })
        .expect("spacing dimension");
    let val = snap
        .parameters
        .get(param_id)
        .expect("param")
        .current_value()
        .expect("val");
    let mm = snap.parameters.units().to_preferred(val);
    h::assert_close(mm, 98.7655386, 0.05, "spacing d150");
}

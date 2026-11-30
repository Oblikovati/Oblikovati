// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/mirror` fixture setup and scenarios 01–07.
use super::ApplicationWorld;
use super::mirror_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchMirrorStage;

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-mirror/[^`]+)` is open with Sketch1 being edited in (?:RIGHT|TOP) view$"
)]
fn open_mirror_fixture_step(world: &mut ApplicationWorld, path: String) {
    h::open_mirror_fixture(world, &path);
}

#[given("a sketch with an ellipse and a separate mirror line")]
fn sketch_has_ellipse_and_mirror_line(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert!(!g.ellipses().is_empty(), "expected ellipse in fixture");
    let _ = h::find_independent_mirror_edge(&g);
    h::MIRROR_MEM.with(|m| {
        m.borrow_mut().source_ellipse_id = Some(g.ellipses()[0].id());
    });
}

#[given("a sketch with asymmetric seed geometry and a separate mirror line")]
fn sketch_has_asymmetric_seed_and_mirror_line(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert!(!g.lines().is_empty(), "expected lines in fixture");
}

#[given("the user opens Mirror and selects the independent source segment")]
fn given_open_mirror_select_segment(world: &mut ApplicationWorld) {
    h::start_mirror(world);
    let g = h::current_sketch(world);
    let seg = h::find_independent_source_segment(&g);
    h::click_line(world, seg);
    h::MIRROR_MEM.with(|m| m.borrow_mut().source_segment_id = Some(seg));
}

#[given("Mirror is open with only the independent source segment selected")]
fn given_mirror_open_only_segment(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert_eq!(status.selection_count, 1);
    assert!(!status.has_mirror_line);
}

#[given(
    "the user opens Mirror, selects the independent source segment and then the rectangle edge used as mirror line"
)]
fn given_open_mirror_select_segment_and_edge(world: &mut ApplicationWorld) {
    given_open_mirror_select_segment(world);
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let edge = h::find_independent_mirror_edge(&g);
    h::click_line(world, edge);
}

#[given("the independent source segment and separate vertical mirror edge are selected")]
fn given_segment_and_edge_selected(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert_eq!(status.selection_count, 1);
    assert!(status.has_mirror_line);
}

#[given("Apply is available but has not been clicked")]
fn given_apply_available_not_clicked(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert!(status.apply_enabled, "expected Apply available");
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(g.lines().len(), init);
}

#[given("the independent straight segment is selected as source")]
fn given_independent_segment_selected(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert_eq!(status.selection_count, 1);
}

#[given(
    regex = r"^the user mirrors the independent source segment across the rectangle edge and closes Mirror(?: in this session)?$"
)]
fn given_mirror_segment_and_close(world: &mut ApplicationWorld) {
    given_open_mirror_select_segment_and_edge(world);
    h::click_mirror_apply(world);
    h::click_mirror_done(world);
    let g = h::current_sketch(world);
    let reflected = h::find_reflected_independent_segment(&g).expect("reflected segment");
    h::MIRROR_MEM.with(|m| m.borrow_mut().reflected_segment_id = Some(reflected));
}

#[given("the user have applied Mirror to the seed and closed the dialog")]
#[given("a segment reflected about the separate vertical edge")]
fn given_reflected_segment_present(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    let g = h::current_sketch(world);
    assert!(
        h::find_reflected_independent_segment(&g).is_some(),
        "expected reflected segment"
    );
}

#[when("the user select the ellipse and mirror line, then click Apply")]
fn when_select_ellipse_and_mirror_line_apply(world: &mut ApplicationWorld) {
    h::start_mirror(world);
    let g = h::current_sketch(world);
    let ellipse_id = g.ellipses()[0].id();
    let edge_id = h::find_independent_mirror_edge(&g);
    h::click_ellipse_rim(world, ellipse_id);
    h::click_mirror_line_button(world);
    h::click_line(world, edge_id);
    assert!(
        world.state().sketch_mirror.expect("Mirror").apply_enabled,
        "expected Apply enabled"
    );
    h::click_mirror_apply(world);
}

#[then("the mirrored geometry is reflected about the selected line and source geometry remains")]
fn then_ellipse_reflected_and_source_remains(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.ellipses().len(), 2, "expected source + reflected ellipse");
    let src_id = h::MIRROR_MEM.with(|m| m.borrow().source_ellipse_id.expect("source ellipse"));
    let src = g.ellipse(src_id).expect("source ellipse remains");
    let reflected = g
        .ellipses()
        .iter()
        .find(|e| e.id() != src_id)
        .expect("reflected ellipse");
    let c_src = g.point(src.center()).expect("src center").position;
    let c_ref = g.point(reflected.center()).expect("ref center").position;
    assert!((c_src[0] - c_ref[0]).abs() < 1e-3, "same Y coord");
    assert!(
        ((c_src[1] + c_ref[1]) * 0.5 + 2.5973).abs() < 1e-2,
        "midpoint lies on Z = -2.5973 cm"
    );
}

#[then("the ellipse result remains")]
fn then_ellipse_result_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    let g = h::current_sketch(world);
    assert_eq!(g.ellipses().len(), 2, "expected both ellipses retained");
}

#[when("the user activate Mirror line and click a circle edge")]
fn when_activate_mirror_line_click_circle(world: &mut ApplicationWorld) {
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let circle_id = g.circles()[0].id;
    h::click_circle_rim(world, circle_id, 0.0);
}

#[then("Apply remains disabled and no error appears")]
fn then_apply_disabled_no_error(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert!(!status.apply_enabled, "expected Apply disabled");
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|r| r.text.to_ascii_lowercase().contains("error")),
        "expected no error in frame"
    );
}

#[when("the user select the separate vertical rectangle edge")]
fn when_select_vertical_rectangle_edge(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let edge = h::find_independent_mirror_edge(&g);
    h::click_line(world, edge);
}

#[then("Mirror closes without creating a reflected segment")]
fn then_mirror_closes_no_reflected_segment(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(
        g.lines().len(),
        init,
        "expected no reflected segment created"
    );
}

#[when("the user reopen Mirror")]
fn when_reopen_mirror(world: &mut ApplicationWorld) {
    h::start_mirror(world);
}

#[then("source and reference selection are reset and Apply is unavailable")]
fn then_mirror_reset_and_apply_unavailable(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert_eq!(status.selection_count, 0);
    assert!(!status.has_mirror_line);
    assert!(!status.apply_enabled);
}

#[then("the reflected outlines disappear while the source remains")]
fn then_reflected_disappears_source_remains(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(g.lines().len(), init, "reflected segment undone");
    let _ = h::find_independent_source_segment(&g);
}

#[then("the reflected outlines return")]
fn then_reflected_returns(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert!(
        h::find_reflected_independent_segment(&g).is_some(),
        "reflected segment restored"
    );
}

#[then("a separate reflected segment is created and the source remains")]
fn then_separate_reflected_segment_created(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let _ = h::find_independent_source_segment(&g);
    let reflected = h::find_reflected_independent_segment(&g).expect("reflected segment");
    h::MIRROR_MEM.with(|m| m.borrow_mut().reflected_segment_id = Some(reflected));
}

#[then("Mirror remains open with reset selections and Apply unavailable")]
fn then_mirror_remains_open_reset(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror remains open");
    assert_eq!(status.stage, GuiSketchMirrorStage::Select);
    assert_eq!(status.selection_count, 0);
    assert!(!status.has_mirror_line);
    assert!(!status.apply_enabled);
}

#[then("the applied reflected segment remains")]
fn then_applied_reflected_segment_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    let g = h::current_sketch(world);
    assert!(h::find_reflected_independent_segment(&g).is_some());
}

#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
fn when_measure_source_and_reflected_midpoints(world: &mut ApplicationWorld) {
    h::open_measure(world);
    let g = h::current_sketch(world);
    let src = h::find_independent_source_segment(&g);
    let ref_id = h::find_reflected_independent_segment(&g).expect("reflected segment");
    let ref_mid = h::line_midpoint(&g, ref_id);
    let src_mid = h::line_midpoint(&g, src);
    h::click_sketch_point(world, ref_mid);
    h::click_sketch_point(world, src_mid);
    let rows = world.state().measure.expect("Measure").rows;
    h::MIRROR_MEM.with(|m| m.borrow_mut().measured_midpoint_rows = rows);
}

#[then("their displayed global X and Y match and their separation is 82.656 mm for this fixture")]
fn then_midpoints_match_and_separation(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let src = h::line_midpoint(&g, h::find_independent_source_segment(&g));
    let ref_mid = h::line_midpoint(
        &g,
        h::find_reflected_independent_segment(&g).expect("reflected"),
    );
    assert!((src[0] - ref_mid[0]).abs() < 1e-4, "Y matches");
    let sep_mm = (ref_mid[1] - src[1]).abs() * 10.0;
    assert!(
        (sep_mm - 82.656).abs() < 0.01,
        "expected separation 82.656 mm, got {sep_mm:.3}"
    );
    let rows = world.state().measure.expect("Measure").rows;
    assert!(
        rows.iter().any(|r| r.contains("82.656")),
        "expected 82.656 mm in Measure rows: {rows:?}"
    );
}

#[then("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm")]
fn then_reflected_midpoint_coords(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let ref_mid = h::line_midpoint(
        &g,
        h::find_reflected_independent_segment(&g).expect("reflected"),
    );
    assert!((ref_mid[0] * 10.0 - 13.005).abs() < 0.01);
    assert!((ref_mid[1] * 10.0 - 15.355).abs() < 0.01);
}

#[then("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm")]
fn then_source_midpoint_coords(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let src_mid = h::line_midpoint(&g, h::find_independent_source_segment(&g));
    assert!((src_mid[0] * 10.0 - 13.005).abs() < 0.01);
    assert!((src_mid[1] * 10.0 + 67.301).abs() < 0.01);
}

#[then("Measure reports minimum distance 82.656 mm")]
fn then_measure_reports_min_distance(world: &mut ApplicationWorld) {
    let rows = world.state().measure.expect("Measure").rows;
    assert!(
        rows.iter().any(|r| r.contains("82.656")),
        "expected 82.656 mm in Measure rows: {rows:?}"
    );
}

#[when("the user choose that same segment as Mirror line")]
fn when_choose_same_segment_as_mirror_line(world: &mut ApplicationWorld) {
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let seg = h::find_independent_source_segment(&g);
    h::click_line(world, seg);
}

#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
fn then_apply_enabled_self_sym_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert!(status.apply_enabled, "expected Apply enabled");
    assert!(
        !status.self_symmetric_available,
        "expected Self Symmetric disabled"
    );
}

#[then("Mirror resets its selection without a visible error")]
fn then_mirror_resets_without_error(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert_eq!(status.selection_count, 0);
    assert!(!status.has_mirror_line);
    assert!(!status.apply_enabled);
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|r| r.text.to_ascii_lowercase().contains("error")),
        "expected no error in frame"
    );
}

#[then("no distinct new outline is visible")]
fn then_no_distinct_new_outline(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(g.lines().len(), init, "no distinct new outline created");
}

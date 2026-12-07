// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/mirror` scenarios 08–11 (two-line multi-selection, Self Symmetric crossing spline, and circle reflection).
use super::ApplicationWorld;
use super::mirror_helpers as h;
use cucumber::{given, then, when};

#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
fn given_two_source_lines(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (a, b) = h::find_two_source_lines(&g);
    h::MIRROR_MEM.with(|m| m.borrow_mut().source_lines_pair = vec![a, b]);
}

#[when("the user open Mirror and click each source separately without modifier keys")]
fn when_open_mirror_click_each_source(world: &mut ApplicationWorld) {
    h::start_mirror(world);
    let (a, b) = h::MIRROR_MEM.with(|m| {
        let pair = &m.borrow().source_lines_pair;
        (pair[0], pair[1])
    });
    h::click_line(world, a);
    h::click_line(world, b);
    assert_eq!(
        world.state().sketch_mirror.expect("Mirror").selection_count,
        2,
        "expected both source lines selected without modifier keys"
    );
}

#[when("choose a rounded rectangle vertical edge as Mirror line")]
fn when_choose_rounded_rect_mirror_line(world: &mut ApplicationWorld) {
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let edge = h::find_rounded_rect_mirror_edge(&g);
    h::click_line(world, edge);
}

#[then("two distinct blue reflected lines appear to the right of the reference")]
fn then_two_reflected_lines_appear(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(
        g.lines().len(),
        init + 2,
        "expected 2 reflected lines added (was {init}, now {})",
        g.lines().len()
    );
}

#[then("both original source lines remain")]
fn then_both_source_lines_remain(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let sources = h::MIRROR_MEM.with(|m| m.borrow().source_lines_pair.clone());
    for id in sources {
        assert!(g.line(id).is_ok(), "expected source line {id:?} to remain");
    }
}

#[then("the dialog resets selections and disables Apply")]
#[then("Mirror resets selection and disables Apply")]
#[then("Mirror resets selection with Apply disabled")]
fn then_mirror_resets_and_disables_apply(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror remains open");
    assert_eq!(status.selection_count, 0);
    assert!(!status.has_mirror_line);
    assert!(!status.apply_enabled);
}

#[then("the reflected pair remains and Ready returns")]
fn then_reflected_pair_remains_and_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    assert!(world.state().sketch_at_ready, "expected Ready state");
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(g.lines().len(), init + 2);
}

#[when("the user undo once")]
fn when_undo_once(world: &mut ApplicationWorld) {
    h::invoke_undo(world);
}

#[then("both reflected lines disappear together while the sources remain")]
fn then_both_reflected_disappear(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(
        g.lines().len(),
        init,
        "both reflected lines undone together"
    );
    then_both_source_lines_remain(world);
}

#[when("the user immediately redo")]
fn when_immediately_redo(world: &mut ApplicationWorld) {
    h::invoke_redo(world);
}

#[then("both reflected lines return")]
fn then_both_reflected_return(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let init = h::MIRROR_MEM.with(|m| m.borrow().initial_line_count);
    assert_eq!(g.lines().len(), init + 2, "both reflected lines restored");
}

// --- Scenarios 09 & 10: Self Symmetric crossing spline ---

#[given("a three-point interpolation spline and crossing vertical reference exist")]
fn given_crossing_spline_and_axis(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (spline, _) = h::find_crossing_spline_and_axis(&g);
    assert_eq!(g.spline(spline).expect("spline").points().len(), 3);
}

#[when("the user open Mirror and select the spline")]
fn when_open_mirror_select_spline(world: &mut ApplicationWorld) {
    h::start_mirror(world);
    let g = h::current_sketch(world);
    let (spline, _) = h::find_crossing_spline_and_axis(&g);
    h::click_spline(world, spline);
}

#[then("Apply and Self Symmetric remain disabled")]
fn then_apply_and_self_sym_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert!(!status.apply_enabled, "expected Apply disabled");
    assert!(
        !status.self_symmetric_available,
        "expected Self Symmetric disabled"
    );
}

#[when("the user activate Mirror line and select the crossing vertical line")]
fn when_activate_mirror_line_select_crossing_line(world: &mut ApplicationWorld) {
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let (_, axis) = h::find_crossing_spline_and_axis(&g);
    h::click_line(world, axis);
}

#[then("Apply and Self Symmetric become available")]
fn then_apply_and_self_sym_available(world: &mut ApplicationWorld) {
    let status = world.state().sketch_mirror.expect("Mirror open");
    assert!(status.apply_enabled, "expected Apply available");
    assert!(
        status.self_symmetric_available,
        "expected Self Symmetric available"
    );
}

#[when("the user check Self Symmetric and click Apply")]
fn when_check_self_symmetric_and_apply(world: &mut ApplicationWorld) {
    h::click_self_symmetric_checkbox(world);
    assert!(
        world.state().sketch_mirror.expect("Mirror").self_symmetric,
        "expected Self Symmetric checked"
    );
    h::click_mirror_apply(world);
}

fn assert_spline_is_arch(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.splines().len(), 1, "spline replaced in place");
    let spline = &g.splines()[0];
    let pts: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| g.point(*id).expect("pt").position)
        .collect();
    assert_eq!(pts.len(), 3);
    // Symmetric arch about x = 5: endpoints have equal Y (~4.0) and opposite X around 5.0 (7.0 and 3.0).
    assert!(
        (pts[0][1] - pts[2][1]).abs() < 1e-3,
        "expected symmetric arch endpoints with equal Y, got {pts:?}"
    );
    assert!(
        ((pts[0][0] + pts[2][0]) * 0.5 - 5.0).abs() < 1e-3,
        "expected symmetric arch about x=5, got {pts:?}"
    );
}

fn assert_spline_is_original_diagonal(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.splines().len(), 1);
    let spline = &g.splines()[0];
    let pts: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| g.point(*id).expect("pt").position)
        .collect();
    let expected = h::MIRROR_MEM.with(|m| m.borrow().initial_spline_points.clone());
    assert_eq!(pts.len(), expected.len());
    for (a, b) in pts.iter().zip(expected.iter()) {
        assert!(
            (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3,
            "expected original diagonal {expected:?}, got {pts:?}"
        );
    }
}

#[then("the diagonal is replaced visibly by an arch about the reference")]
fn then_diagonal_replaced_by_arch(world: &mut ApplicationWorld) {
    assert_spline_is_arch(world);
}

#[then("the dialog closes and the arch remains")]
fn then_dialog_closes_and_arch_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    assert_spline_is_arch(world);
}

#[given(
    "the user selects the spline and crossing reference in Mirror, enables Self Symmetric, clicks Apply and closes Mirror in this session"
)]
fn given_apply_self_symmetric_and_close(world: &mut ApplicationWorld) {
    when_open_mirror_select_spline(world);
    when_activate_mirror_line_select_crossing_line(world);
    when_check_self_symmetric_and_apply(world);
    h::click_mirror_done(world);
}

#[given("a Self Symmetric arch has been applied and Mirror closed")]
fn given_self_symmetric_arch_applied(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_mirror.is_none(), "Mirror closed");
    assert_spline_is_arch(world);
}

#[then("the original diagonal spline is visible and Ready returns")]
fn then_original_diagonal_visible_and_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready, "expected Ready");
    assert_spline_is_original_diagonal(world);
}

#[then("the arch is visible again and Ready returns")]
fn then_arch_visible_again_and_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready, "expected Ready");
    assert_spline_is_arch(world);
}

// --- Scenario 11: separate circle reflection ---

#[given("the recorded sketch contains a separate lower circle and a vertical rectangle edge")]
fn given_lower_circle_and_vertical_edge(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 1, "expected 1 lower circle");
    let _ = h::find_independent_mirror_edge(&g);
    h::MIRROR_MEM.with(|m| m.borrow_mut().source_circle_id = Some(g.circles()[0].id));
}

#[when("the user open Mirror and select the circle")]
fn when_open_mirror_select_circle(world: &mut ApplicationWorld) {
    h::start_mirror(world);
    let g = h::current_sketch(world);
    let circle_id = g.circles()[0].id;
    h::click_circle_rim(world, circle_id, 0.0);
}

#[when("the user activate Mirror line and select the rectangle vertical edge")]
fn when_activate_mirror_line_select_rect_edge(world: &mut ApplicationWorld) {
    h::click_mirror_line_button(world);
    let g = h::current_sketch(world);
    let edge = h::find_independent_mirror_edge(&g);
    h::click_line(world, edge);
}

#[then("a separate circle appears opposite the reference")]
fn then_separate_circle_appears(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 2, "expected 2 circles after Mirror");
    let src_id = h::MIRROR_MEM.with(|m| m.borrow().source_circle_id.expect("src circle"));
    let reflected = g
        .circles()
        .iter()
        .find(|c| c.id != src_id)
        .expect("reflected circle");
    let c_ref = g.point(reflected.center).expect("ref center").position;
    assert!(c_ref[1] > -2.5973, "reflected circle opposite reference");
}

#[then("the source circle remains")]
fn then_source_circle_remains(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let src_id = h::MIRROR_MEM.with(|m| m.borrow().source_circle_id.expect("src circle"));
    assert!(g.circle(src_id).is_ok(), "source circle remains");
}

#[when("the user click Done and undo then redo")]
fn when_click_done_undo_redo(world: &mut ApplicationWorld) {
    h::click_mirror_done(world);
    h::invoke_undo(world);
    assert_eq!(
        h::current_sketch(world).circles().len(),
        1,
        "added circle disappeared on undo"
    );
    h::invoke_redo(world);
}

#[then("the added circle disappears and returns")]
fn then_added_circle_disappears_and_returns(world: &mut ApplicationWorld) {
    assert_eq!(
        h::current_sketch(world).circles().len(),
        2,
        "added circle returned on redo"
    );
}

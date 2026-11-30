// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for connected profile, Loop Select off, Continue, 1 mm tapered profile, 4 mm rejection, and disconnected curve (Scenarios 8-12).
use super::{ApplicationWorld, offset_helpers as h};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};

#[given("the connected profile has an 11 mm right vertical edge")]
#[given("the reconstructed connected profile is visible")]
fn verify_connected_profile(world: &mut ApplicationWorld) {
    let (id, _, _) = h::right_vertical_edge(world);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().source_right_edge_id = Some(id));
}

#[given(
    "a disposable copy of `fixtures/cad/sketch-offset/tapered-profile.opd` is open with Sketch1 being edited"
)]
fn open_tapered_profile(world: &mut ApplicationWorld) {
    h::open_offset_fixture(world, "fixtures/cad/sketch-offset/tapered-profile.opd");
    verify_connected_profile(world);
}

#[when("the user selects its right vertical edge")]
fn select_right_vertical_edge(world: &mut ApplicationWorld) {
    let (id, a, b) = h::right_vertical_edge(world);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().source_right_edge_id = Some(id));
    let px = h::line_midpoint_px(world, id);
    world.sketch_click(px);
    world.pump(Vec::new());
    let mid_y = 0.5 * (a[1] + b[1]);
    let inward_px = world.sketch_pixel_of([a[0] - 0.15, mid_y]);
    world.hover(inward_px);
    world.pump(Vec::new());
}

#[then("the connected profile previews and Offset requests an offset position")]
fn connected_profile_previews(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_preview().is_some(),
        "expected connected profile preview"
    );
    h::expect_offset_requests_position(world);
}

#[when("the user open and dismiss the context menu and type 1")]
fn open_dismiss_menu_type_1(world: &mut ApplicationWorld) {
    world.right_click([1120, 620]);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    h::type_text(world, "1");
}

#[then("the command-alias input displays 1")]
fn command_alias_displays_1(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_alias.as_deref(),
        Some("1"),
        "expected command-alias input to display '1'"
    );
    world.expect_text("1");
}

#[then("the preview disappears and the sketch returns to Ready")]
fn preview_disappears_ready(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
    assert!(world.state().sketch_offset.is_none());
    world.expect_ready();
}

// --- Scenario 9: Single edge with Loop Select disabled ---

#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
fn disable_loop_select(world: &mut ApplicationWorld) {
    if world.state().sketch_offset.is_some_and(|st| st.loop_select) {
        world.right_click([1120, 620]);
        world.pump(Vec::new());
        world.click_text("Loop Select");
        world.pump(Vec::new());
    }
    assert!(
        !world
            .state()
            .sketch_offset
            .expect("Offset active")
            .loop_select,
        "expected Loop Select disabled"
    );
}

#[when("the user select the profile's right vertical edge")]
fn select_profile_right_edge_no_loop(world: &mut ApplicationWorld) {
    let (id, _, _) = h::right_vertical_edge(world);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().source_right_edge_id = Some(id));
    let px = h::line_midpoint_px(world, id);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("the prompt requests Continue")]
fn prompt_requests_continue(world: &mut ApplicationWorld) {
    world.expect_status("Continue");
    assert!(
        world
            .state()
            .sketch_offset
            .expect("Offset active")
            .can_continue,
        "expected Continue available"
    );
}

#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
fn choose_continue(world: &mut ApplicationWorld) {
    world.right_click([1120, 620]);
    world.pump(Vec::new());
    world.click_text("Continue");
    world.pump(Vec::new());
}

#[then("a single vertical offset line previews")]
fn single_vertical_line_previews(world: &mut ApplicationWorld) {
    let (_, a, b) = h::right_vertical_edge(world);
    let out_px = world.sketch_pixel_of([a[0] + 0.25, 0.5 * (a[1] + b[1])]);
    world.hover(out_px);
    world.pump(Vec::new());
    let Some(oblikovati_viewport::ViewportSketchPreview::Resolved { members, .. }) =
        world.app().owner.sketch_preview()
    else {
        panic!("expected resolved offset preview");
    };
    assert_eq!(members.len(), 1, "expected single line preview");
}

#[when("the user place the line with the pointer and exit Offset")]
fn place_line_with_pointer_exit_offset(world: &mut ApplicationWorld) {
    let before_ids: Vec<_> = h::current_sketch(world)
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    let (_, a, b) = h::right_vertical_edge(world);
    let place_px = world.sketch_pixel_of([a[0] + 0.25, 0.5 * (a[1] + b[1])]);
    world.hover(place_px);
    world.pump(Vec::new());
    world.sketch_click(place_px);
    world.pump(Vec::new());
    let after = h::current_sketch(world);
    let new_line = after
        .lines()
        .iter()
        .find(|l| !before_ids.contains(&l.id))
        .expect("expected committed single offset line")
        .id;
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().single_offset_line_id = Some(new_line));
    world.escape();
    world.pump(Vec::new());
}

#[then("the line remains")]
fn line_remains(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial + 1);
}

#[when("the user open Measure and select the new line")]
fn open_measure_select_new_line(world: &mut ApplicationWorld) {
    h::open_measure(world);
    let id = h::OFFSET_MEM
        .with(|slot| slot.borrow().single_offset_line_id)
        .expect("new offset line id");
    let px = h::line_body_px(world, id);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("its displayed length is 11.000 mm")]
fn displayed_length_11mm(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "11.000 mm");
}

#[then("the line disappears")]
fn line_disappears(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial);
}

#[then("the line returns")]
fn line_returns(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial + 1);
}

#[when("the user undo and reopen Offset's context menu")]
fn undo_and_reopen_offset_menu(world: &mut ApplicationWorld) {
    world.click_text("Undo");
    world.pump(Vec::new());
    h::start_offset(world);
    world.right_click([1120, 620]);
    world.pump(Vec::new());
}

#[then("Loop Select is unchecked and Constrain Offset is checked")]
fn loop_off_constrain_on(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("Offset active");
    assert!(!st.loop_select, "expected Loop Select unchecked");
    assert!(st.constrain_offset, "expected Constrain Offset checked");
}

#[when("the user enable Loop Select and reopen the menu")]
fn enable_loop_select_reopen_menu(world: &mut ApplicationWorld) {
    world.click_text("Loop Select");
    world.pump(Vec::new());
    world.right_click([1120, 620]);
    world.pump(Vec::new());
}

// --- Scenario 10: Offset a connected profile by one millimeter ---

#[when("the user enter 1 mm in the focused distance field and press Enter")]
fn enter_1mm_focused_field_press_enter(world: &mut ApplicationWorld) {
    h::type_text(world, "1 mm");
    h::press_enter(world);
}

#[then("an inner profile is committed and Offset requests another source curve")]
fn inner_profile_committed_requests_curve(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    let g = h::current_sketch(world);
    assert_eq!(
        g.lines().len(),
        initial + 4,
        "expected 4 inner profile lines committed"
    );
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_right_edge_id)
        .expect("source right edge");
    let inner_right = g
        .lines()
        .iter()
        .filter(|l| l.id != src_id)
        .filter(|l| {
            let a = g.point(l.endpoints[0]).expect("a").position;
            let b = g.point(l.endpoints[1]).expect("b").position;
            (a[0] - b[0]).abs() < 1e-4
        })
        .max_by(|l1, l2| {
            let x1 = g.point(l1.endpoints[0]).expect("p").position[0];
            let x2 = g.point(l2.endpoints[0]).expect("p").position[0];
            x1.total_cmp(&x2)
        })
        .map(|l| l.id);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().inner_right_edge_id = inner_right);
    h::expect_offset_requests_curve(world);
}

#[when("the user exit Offset and measure the inner and source right curves")]
fn exit_offset_measure_inner_and_source_right(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_measure(world);
    let (inner_id, src_id) = h::OFFSET_MEM.with(|slot| {
        let m = slot.borrow();
        (
            m.inner_right_edge_id.expect("inner right edge"),
            m.source_right_edge_id.expect("source right edge"),
        )
    });
    let px_inner = h::line_body_px(world, inner_id);
    let px_src = h::line_body_px(world, src_id);
    world.sketch_click(px_inner);
    world.pump(Vec::new());
    world.sketch_click(px_src);
    world.pump(Vec::new());
}

#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
fn displayed_lengths_10_and_11(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "10.000 mm");
    h::expect_measure_contains(world, "11.000 mm");
}

#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
fn minimum_distance_1mm_angle_0(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "1.000 mm");
    h::expect_measure_contains(world, "0.00");
}

#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
fn inner_profile_and_annotation_disappear(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial);
    assert!(
        world
            .app()
            .owner
            .sketch_dimension_annotations()
            .unwrap_or_default()
            .labels
            .is_empty(),
        "expected offset annotation removed by undo"
    );
}

#[then("the inner profile and annotation return")]
fn inner_profile_and_annotation_return(world: &mut ApplicationWorld) {
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial + 4);
    assert!(
        h::has_annotation_containing(world, "1"),
        "expected 1 mm offset annotation restored by redo"
    );
}

// --- Scenario 11: Correct an unaccepted inward profile offset ---

#[when("the user selects its right vertical edge and enters 4 mm")]
fn select_right_edge_enter_4mm(world: &mut ApplicationWorld) {
    select_right_vertical_edge(world);
    h::type_text(world, "4 mm");
}

#[then("no modal warning or separated inner result is visible")]
fn no_modal_or_separated_inner_profile(world: &mut ApplicationWorld) {
    world.expect_no_text("Warning");
    world.expect_no_text("Error");
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial);
}

#[when("the user replace the selected value with 1 mm and press Enter")]
fn replace_selected_with_1mm_enter(world: &mut ApplicationWorld) {
    h::clear_typed_and_enter(world, "1 mm");
    h::press_enter(world);
}

#[when("the user exit Offset and undo")]
fn exit_offset_and_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.click_text("Undo");
    world.pump(Vec::new());
}

// --- Scenario 12: Disconnected second curve ---

#[given("the sketch contains a horizontal curve and a disconnected diagonal")]
fn verify_horizontal_and_diagonal(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let horiz = g
        .lines()
        .iter()
        .find(|l| {
            let a = g.point(l.endpoints[0]).expect("a").position;
            let b = g.point(l.endpoints[1]).expect("b").position;
            (a[1] - b[1]).abs() < 1e-4 && a[0] >= 1.5
        })
        .expect("horizontal curve in sources.opd")
        .id;
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().horizontal_line_id = Some(horiz));
}

#[when("the user select the horizontal curve and then the disconnected diagonal")]
fn select_horizontal_then_diagonal(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let horiz = h::OFFSET_MEM
        .with(|slot| slot.borrow().horizontal_line_id)
        .expect("horizontal line");
    let diag = g
        .lines()
        .iter()
        .find(|l| {
            let a = g.point(l.endpoints[0]).expect("a").position;
            let b = g.point(l.endpoints[1]).expect("b").position;
            (a[0] - b[0]).abs() > 1e-3 && (a[1] - b[1]).abs() > 1e-3
        })
        .expect("disconnected diagonal line")
        .id;
    let h_px = h::line_midpoint_px(world, horiz);
    let d_px = h::line_midpoint_px(world, diag);
    world.sketch_click(h_px);
    world.pump(Vec::new());
    world.sketch_click(d_px);
    world.pump(Vec::new());
}

#[then("only the horizontal curve is visibly selected")]
fn only_horizontal_selected(world: &mut ApplicationWorld) {
    let horiz = h::OFFSET_MEM
        .with(|slot| slot.borrow().horizontal_line_id)
        .expect("horizontal line");
    let selected: Vec<_> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, id)| *id)
        .collect();
    assert_eq!(selected, vec![horiz], "only horizontal curve selected");
}

#[then("a parallel horizontal preview and live distance field appear")]
fn parallel_horizontal_preview_and_hud(world: &mut ApplicationWorld) {
    let above_px = world.sketch_pixel_of([2.5, 0.25]);
    world.hover(above_px);
    world.pump(Vec::new());
    assert!(world.app().owner.sketch_preview().is_some());
    assert!(world.state().sketch_hud.is_some());
}

#[then("the preview disappears without a committed offset")]
fn preview_disappears_no_commit(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
    let initial = h::OFFSET_MEM.with(|slot| slot.borrow().initial_line_count);
    assert_eq!(h::current_sketch(world).lines().len(), initial);
}

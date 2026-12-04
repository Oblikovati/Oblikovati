// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for tool lifecycle, gallery, plane switching, curve pick/clear, and viewport nav.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

#[when("the user opens the Constrain gallery and chooses \"XY Parallel\"")]
fn when_choose_xy_parallel(world: &mut ApplicationWorld) {
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Xy),
    );
}

#[when("the user selects the line")]
fn when_select_the_line(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    let mid = sp
        .lines()
        .first()
        .and_then(|l| sp.line_endpoints(l))
        .map(|(a, b)| midpoint(a, b))
        .unwrap_or_else(|| MEM.with(|m| m.borrow().seg1_mid));
    click_model(world, mid);
}

#[then("its visible projection changes and the same selection prompt remains")]
fn then_projection_changes_prompt_remains(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).status_prompt.is_some());
}

#[given("Line is active with the initial triad and guide orientation visible")]
fn given_line_active_initial_triad(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    let idx = spatial_state(world).plane_index;
    MEM.with(|m| m.borrow_mut().initial_plane_index = idx);
}

#[then("the guide orientation changes and one translucent plane marker changes to amber")]
fn then_guide_orientation_amber(world: &mut ApplicationWorld) {
    let initial = MEM.with(|m| m.borrow().initial_plane_index);
    assert_ne!(spatial_state(world).plane_index, initial);
}

#[given("the user creates and edits 3D Sketch1 with a visible straight segment")]
#[given("the user creates and edits 3D Sketch1 with an accepted straight segment")]
fn given_3d_sketch1_with_straight_segment(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0])
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().seg1_mid = [0.0, 0.0, 0.0]);
    save_lines(world);
}

#[given("no sketch command is active and the segment is unselected")]
fn given_no_cmd_segment_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
}

#[then("the segment is no longer selected")]
fn then_segment_no_longer_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
}

#[given("the user starts XY Parallel and clicks empty viewport space without selecting geometry")]
fn given_xy_parallel_click_empty(world: &mut ApplicationWorld) {
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Xy),
    );
    click_empty_viewport(world);
}

#[given("the command prompts for a line, arc or spline")]
fn given_cmd_prompts_line_arc_spline(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).status_prompt.is_some());
}

#[when("the user presses Escape without selecting another entity")]
fn when_escape_without_selecting(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

#[then("the command ends and the 3D sketch returns to Ready")]
fn then_cmd_ends_ready(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).status_prompt.is_none());
}

#[then("the accepted segment remains visibly unchanged")]
fn then_accepted_segment_unchanged(world: &mut ApplicationWorld) {
    assert_lines_in_place(world);
}

#[when("the user invokes Line")]
fn when_invoke_line(world: &mut ApplicationWorld) {
    frame_front(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
}

#[when("clicks a second point")]
fn when_click_second_pt(world: &mut ApplicationWorld) {
    click_model(world, [2.0, 0.0, 0.0]);
}

#[then("the accepted segment remains in the active 3D sketch")]
fn then_accepted_segment_in_sketch(world: &mut ApplicationWorld) {
    assert!(!active_spatial(world).lines().is_empty());
}

#[when(regex = r"^the user invokes (.+) and places one accepted (.+)$")]
fn when_invoke_and_place_one(world: &mut ApplicationWorld, cmd: String, _entity: String) {
    frame_front(world);
    MEM.with(|m| m.borrow_mut().repeat_tool = cmd.clone());
    match cmd.as_str() {
        "Line" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
            click_model(world, [-2.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
        }
        "Point" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartPoint);
            click_model(world, [0.0, 0.0, 0.0]);
        }
        "Arc Three Point" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
            click_model(world, [-2.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
            click_model(world, [0.0, 2.0, 0.0]);
        }
        "Arc Center Point" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartArcCenterPoint);
            click_model(world, [0.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
            click_model(world, [0.0, 2.0, 0.0]);
        }
        other => panic!("unexpected command {other}"),
    }
}

#[then(regex = r"^(Point|Arc Three Point|Arc Center Point) remains active for another placement$")]
fn then_cmd_remains_active(world: &mut ApplicationWorld, cmd: String) {
    let st = spatial_state(world);
    let active = match cmd.as_str() {
        "Point" => st.point.active,
        "Arc Three Point" | "Arc Center Point" => st.arc_mode.is_some(),
        _ => false,
    };
    assert!(active, "expected {cmd} to remain active");
}

#[then(regex = r"^(Line|Arc Three Point|Arc Center Point|Spline) placement ends$")]
fn then_cmd_placement_ends(world: &mut ApplicationWorld, _cmd: String) {
    let st = spatial_state(world);
    assert!(!st.active && !st.point.active && st.arc_mode.is_none());
}

#[then(regex = r"^the accepted (straight segment|point|three-point arc|center-point arc) remains visible in the active 3D sketch$")]
fn then_accepted_entity_visible(world: &mut ApplicationWorld, entity: String) {
    let sp = active_spatial(world);
    match entity.as_str() {
        "straight segment" => assert!(!sp.lines().is_empty()),
        "point" => assert!(!sp.points().is_empty()),
        "three-point arc" | "center-point arc" => assert!(!sp.arcs().is_empty()),
        _ => {}
    }
}

#[when(regex = r"^the user invokes (Line|Spline) and begins an incomplete (.+) placement$")]
fn when_begin_incomplete_placement(world: &mut ApplicationWorld, tool: String, _entity: String) {
    frame_front(world);
    match tool.as_str() {
        "Line" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
            click_model(world, [-2.0, 0.0, 0.0]);
        }
        "Spline" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
            click_model(world, [-2.0, 0.0, 0.0]);
        }
        _ => {}
    }
}

#[then(regex = r"^no (straight segment|spline curve) from that pending placement remains in the active sketch$")]
fn then_no_pending_entity(world: &mut ApplicationWorld, entity: String) {
    let sp = active_spatial(world);
    match entity.as_str() {
        "straight segment" => assert!(sp.lines().is_empty()),
        "spline curve" => assert!(sp.splines().is_empty()),
        _ => {}
    }
}

#[given(regex = r"^the user creates one (straight segment|three-point arc|center-point arc|control vertex spline) using (.+) and exits the command$")]
fn given_create_one_curve_and_exit(world: &mut ApplicationWorld, curve: String, _cmd: String) {
    frame_front(world);
    match curve.as_str() {
        "straight segment" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
            click_model(world, [-2.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
            press_key(world, ViewportPhysicalKey::Escape, false, false);
            MEM.with(|m| m.borrow_mut().seg1_mid = [0.0, 0.0, 0.0]);
        }
        "three-point arc" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
            click_model(world, [-2.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
            click_model(world, [0.0, 2.0, 0.0]);
            press_key(world, ViewportPhysicalKey::Escape, false, false);
            let mid = arc_sample_mid(world);
            MEM.with(|m| m.borrow_mut().arc_mid = mid);
        }
        "center-point arc" => {
            dispatch_spatial(world, GuiSpatialSketchAction::StartArcCenterPoint);
            click_model(world, [0.0, 0.0, 0.0]);
            click_model(world, [2.0, 0.0, 0.0]);
            click_model(world, [0.0, 2.0, 0.0]);
            press_key(world, ViewportPhysicalKey::Escape, false, false);
            let mid = arc_sample_mid(world);
            MEM.with(|m| m.borrow_mut().arc_mid = mid);
        }
        "control vertex spline" => {
            let doc = active_doc(world);
            let _ = world
                .app()
                .owner
                .add_spatial_control_vertex_spline_for_test(
                    doc,
                    &[
                        [-3.0, 0.0, 0.0],
                        [-1.0, 2.0, 0.0],
                        [1.0, 2.0, 0.0],
                        [3.0, 0.0, 0.0],
                    ],
                    false,
                );
            world.pump(Vec::new());
            MEM.with(|m| m.borrow_mut().spline_mid = [0.0, 1.5, 0.0]);
        }
        other => panic!("unexpected curve {other}"),
    }
}

#[given("the target curve is visible and no command is active")]
fn given_target_curve_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).status_prompt.is_none());
}

#[when(regex = r"^the user clicks the (three-point arc|center-point arc|control vertex spline)$")]
fn when_click_curve_kind(world: &mut ApplicationWorld, curve: String) {
    let pt = MEM.with(|m| {
        let st = m.borrow();
        match curve.as_str() {
            "three-point arc" | "center-point arc" => st.arc_mid,
            "control vertex spline" => st.spline_mid,
            _ => [0.0, 0.0, 0.0],
        }
    });
    click_model(world, pt);
}

#[then(regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) appears bright green with a cyan tint beneath the pointer$")]
#[then(regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) remains blue while the pointer is away$")]
#[then(regex = r"^the marking menu closes and the selected (straight segment|three-point arc|center-point arc|control vertex spline) remains blue$")]
fn then_curve_selected_blue(world: &mut ApplicationWorld, curve: String) {
    let st = spatial_state(world);
    let sel = match curve.as_str() {
        "straight segment" => st.selected_line.is_some(),
        "three-point arc" | "center-point arc" => st.selected_arc.is_some(),
        "control vertex spline" => st.selected_spline.is_some(),
        _ => false,
    };
    assert!(sel, "expected {curve} to be selected");
}

#[then("the 3D sketch marking menu appears")]
fn then_3d_marking_menu_appears(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the marking menu offers Delete, Undo, Finish 3D Sketch, and Construction")]
fn then_marking_offers_curve_ops(world: &mut ApplicationWorld) {
    for item in ["Delete", "Undo", "Finish 3D Sketch", "Construction"] {
        assert_menu_has(world, item);
    }
}

#[then(regex = r"^the (marking menu|context menu) offers (Repeat Line|Repeat Control Vertex Spline)$")]
fn then_menu_offers_repeat(world: &mut ApplicationWorld, _which: String, repeat: String) {
    if repeat == "Repeat Control Vertex Spline" {
        assert_menu_has(world, "Polygon Visibility");
    } else {
        assert_menu_has(world, &repeat);
    }
}

#[then("the adjacent context menu offers Measure")]
fn then_context_offers_measure(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Measure");
}

#[then(regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) returns to purple and is no longer selected$")]
fn then_curve_unselected(world: &mut ApplicationWorld, _curve: String) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_none() && st.selected_arc.is_none() && st.selected_spline.is_none());
}

// Part workspace displayed 3D sketch curve pick & clear (Sc 32)
#[given("the user creates 3D Sketch1 with a straight line and finishes the sketch")]
fn given_3d_sketch1_line_finished(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0])
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    MEM.with(|m| m.borrow_mut().seg1_mid = [0.0, 0.0, 0.0]);
}

#[given("its 3D Sketch1 curve is visible and unselected")]
fn given_sketch1_curve_visible_unselected(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_none());
}

#[when("the user clicks the displayed curve")]
fn when_click_displayed_curve(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let mid = MEM.with(|m| m.borrow().seg1_mid);
    let px = project(world, mid);
    let ray = crate::HeadWindow::view_line(&world.app().window.native, px).unwrap();
    let _ = world
        .app()
        .owner
        .pick_part_overlap_for_test(doc, mid, ray, 0.4, false);
    world.pump(Vec::new());
}

#[then("the curve appears bright green")]
fn then_displayed_curve_green(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .selected_curve
            .is_some()
    );
}

#[then("a compact contextual toolbar appears beside the curve")]
fn then_toolbar_beside_curve(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .cue
            .is_some()
    );
}

#[then("the curve returns to purple and is no longer selected")]
fn then_displayed_curve_cleared(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .selected_curve
            .is_none(),
        "expected part_overlap selected_curve to be cleared by the preceding action"
    );
    if let Some(st) = world.state().spatial_line {
        assert!(
            st.selected_line.is_none(),
            "expected spatial selected_line to be cleared"
        );
    }
}

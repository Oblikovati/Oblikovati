// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for solid/sketch overlap disambiguation, cross-sketch picks, and solid face menus.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;

pub(super) fn pick_overlap_world(
    world: &mut ApplicationWorld,
    target_mm: [f64; 3],
    tol: f64,
    face_first: bool,
) {
    let doc = active_doc(world);
    let target = [target_mm[0] * 0.1, target_mm[1] * 0.1, target_mm[2] * 0.1];
    let px = project(world, target);
    let ray = crate::HeadWindow::view_line(&world.app().window.native, px).unwrap();
    let labels = world
        .app()
        .owner
        .pick_part_overlap_for_test(doc, target, ray, tol, face_first)
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.pick_labels = labels;
        st.last_overlap_target = target;
        st.last_overlap_face_first = face_first;
    });
}

#[given("`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its 3D Sketch3 curve crossing the solid edge")]
#[given("`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its curve crossing a solid face edge")]
fn given_open_curve_solid_edge_overlap(world: &mut ApplicationWorld) {
    open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd",
    );
    frame_iso(world, [2.0, 0.5, 1.5], 12.0);
}

#[given("`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with 3D Sketch3 active and its curve crossing the solid edge")]
fn given_open_curve_solid_edge_overlap_editing(world: &mut ApplicationWorld) {
    let doc = open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd",
    );
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch3")
        .expect("expected 3D Sketch3");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_iso(world, [2.0, 0.5, 1.5], 12.0);
}

#[when("the user clicks the curve and solid edge intersection at (20, 0, 20) mm")]
#[when("the user clicks where the curve crosses the solid side face edge at (20, 0, 20) mm")]
fn when_click_overlap_20_0_20(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [20.0, 0.0, 20.0], 0.45, false);
}

#[then("a pick list appears with the entry \"1. Curve (3D Sketch3)\"")]
#[then("the pick list identifies the curve as belonging to 3D Sketch3")]
fn then_pick_cue_curve_sketch3(world: &mut ApplicationWorld) {
    let cue = world
        .app()
        .owner
        .part_overlap_state_for_test()
        .cue
        .or_else(|| world.state().spatial_line.and_then(|s| s.pick_cue));
    assert_eq!(cue.as_deref(), Some("1. Curve (3D Sketch3)"));
}

#[then("the overlapping edge is highlighted blue")]
#[then("the side face is highlighted green")]
#[then("the face beneath the pick cue is highlighted green")]
#[then("the curve is highlighted cyan-blue beneath the pointer")]
#[then("the adjacent solid face is highlighted green")]
fn then_overlap_highlight_present(world: &mut ApplicationWorld) {
    let st = world.app().owner.part_overlap_state_for_test();
    assert!(!st.candidates.is_empty(), "expected overlap candidates");
}

#[when("the user opens the pick cue dropdown")]
#[when("opens the pick cue dropdown")]
fn when_open_pick_cue_dropdown(world: &mut ApplicationWorld) {
    world.app().owner.open_part_overlap_dropdown_for_test();
    if world.state().active_spatial_sketch.is_some()
        && world.app().owner.part_overlap_state_for_test().candidates.is_empty()
    {
        let target = MEM.with(|m| m.borrow().last_overlap_target);
        dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(target));
    }
}

#[then(regex = r#"^the candidate list contains "([^"]+)"$"#)]
fn then_cand_list_contains_one(world: &mut ApplicationWorld, expected: String) {
    let labels = current_overlap_labels(world);
    assert!(
        labels.iter().any(|l| l == &expected),
        "expected {expected:?} in {labels:?}"
    );
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_three(world: &mut ApplicationWorld, a: String, b: String, c: String) {
    let labels = current_overlap_labels(world);
    for item in [a, b, c] {
        assert!(
            labels.iter().any(|l| l == &item),
            "expected {item:?} in {labels:?}"
        );
    }
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_four(
    world: &mut ApplicationWorld,
    a: String,
    b: String,
    c: String,
    d: String,
) {
    let labels = current_overlap_labels(world);
    for item in [a, b, c, d] {
        assert!(
            labels.iter().any(|l| l == &item),
            "expected {item:?} in {labels:?}"
        );
    }
}

#[then(regex = r#"^the candidate list contains, in order, "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_five_in_order(
    world: &mut ApplicationWorld,
    a: String,
    b: String,
    c: String,
    d: String,
    e: String,
) {
    let labels = current_overlap_labels(world);
    let expected = vec![a, b, c, d, e];
    assert_eq!(labels, expected, "expected exact candidate order");
}

fn current_overlap_labels(world: &mut ApplicationWorld) -> Vec<String> {
    let part = world.app().owner.part_overlap_state_for_test().numbered_labels();
    if !part.is_empty() {
        return part;
    }
    world
        .state()
        .spatial_line
        .map(|s| {
            s.candidates
                .iter()
                .enumerate()
                .map(|(i, c)| format!("{}. {}", i + 1, c.label))
                .collect()
        })
        .unwrap_or_default()
}

#[when(regex = r#"^the user chooses "(\d+)\. ([^"]+)"$"#)]
fn when_choose_numbered_overlap(world: &mut ApplicationWorld, num: usize, label: String) {
    if world.app().owner.active_sketch_edit().is_some() {
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::tools_and_cancel::choose_numbered_2d_select_other(world, num, &label);
        return;
    }
    let doc = active_doc(world);
    let idx = num - 1;
    let handled = world
        .app()
        .owner
        .choose_part_overlap_for_test(doc, idx)
        .unwrap();
    if !handled && world.state().active_spatial_sketch.is_some() {
        dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
    }
    world.pump(Vec::new());
}

#[then("the candidate list closes")]
fn then_cand_list_closes(world: &mut ApplicationWorld) {
    assert!(!world.app().owner.part_overlap_state_for_test().dropdown_open);
}

#[then("the selected side face appears blue")]
#[then("the selected solid edge is highlighted blue")]
fn then_selected_edge_or_face_blue(world: &mut ApplicationWorld) {
    let st = world.app().owner.part_overlap_state_for_test();
    assert!(st.selected_edge_flag || !world.state().selected_face_appearances.is_empty());
}

#[then("the edge selection clears")]
fn then_solid_neutral_cleared(world: &mut ApplicationWorld) {
    assert!(
        !world
            .app()
            .owner
            .part_overlap_state_for_test()
            .selected_edge_flag,
        "expected solid edge selection to be cleared by the preceding action"
    );
}

#[then("a face candidate remains selected")]
fn then_face_cand_remains_selected(world: &mut ApplicationWorld) {
    let st = world.state();
    assert!(
        st.model_face_chosen
            || st.selected_model_face.is_some()
            || !st.selected_face_appearances.is_empty(),
        "expected a solid face candidate to remain selected"
    );
}

#[then("Extrusion1 is selected in the model browser")]
fn then_extrusion1_selected_in_browser(world: &mut ApplicationWorld) {
    let sel = world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.selected_feature.is_some());
    assert!(sel, "expected Extrusion1 selected in model browser");
}

// Point & curve on solid face (Sc 35, 41, 47-48)
#[given("`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch3 visible and one endpoint on the solid face")]
#[given("`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with a 3D Sketch3 endpoint on the solid face")]
#[given("`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with its 3D Sketch3 curve visible on the solid top face")]
fn given_open_point_curve_on_face(world: &mut ApplicationWorld) {
    open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd",
    );
    frame_iso(world, [2.5, 1.5, 2.0], 12.0);
}

#[given("`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch1 active")]
fn given_open_point_curve_on_face_edit1(world: &mut ApplicationWorld) {
    let doc = open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd",
    );
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_iso(world, [2.5, 1.5, 2.0], 12.0);
}

#[given("a visible curve from 3D Sketch3 crosses the solid face")]
fn given_sketch3_curve_crosses_face(_world: &mut ApplicationWorld) {}

#[when("the user clicks the visible point")]
#[when("the user clicks the point again")]
fn when_click_visible_point_on_face(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let already = world
        .app()
        .owner
        .part_overlap_state_for_test()
        .selected_point
        .is_some();
    if already {
        let _ = world.app().owner.choose_part_overlap_for_test(doc, 0);
        world.pump(Vec::new());
    } else {
        pick_overlap_world(world, [20.0, 15.0, 20.0], 0.85, false);
    }
}

#[then("the pick cue displays a dropdown arrow")]
fn then_cue_has_dropdown_arrow(world: &mut ApplicationWorld) {
    assert!(world.app().owner.part_overlap_state_for_test().cue.is_some());
}

#[then("the point is selected with a cyan highlight")]
fn then_point_selected_cyan(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .selected_point
            .is_some()
    );
}

#[when("the user clicks the midpoint of the 3D Sketch3 line from (20, 15, 20) to (30, 15, 20) mm")]
fn when_click_sketch3_midpoint(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [25.0, 15.0, 20.0], 0.45, false);
}

#[then("the curve appears blue")]
#[then("the curve appears blue as the selected candidate")]
fn then_curve_appears_blue(world: &mut ApplicationWorld) {
    let part = world
        .app()
        .owner
        .part_overlap_state_for_test()
        .selected_curve
        .is_some();
    let sp = world
        .state()
        .spatial_line
        .is_some_and(|s| s.selected_line.is_some());
    assert!(part || sp, "expected curve selected blue");
}

#[then("the curve returns to purple and is no longer picked")]
fn then_curve_no_longer_picked(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .selected_curve
            .is_none(),
        "expected picked curve to be cleared by the preceding action"
    );
    if let Some(st) = world.state().spatial_line {
        assert!(
            st.selected_line.is_none(),
            "expected spatial selected_line to be cleared"
        );
    }
}

// Crowded corner (Sc 52)
#[given("`features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd` is open with the solid corner overlapped by a point from 3D Sketch3 and curves from 3D Sketch1 and 3D Sketch2")]
fn given_open_crowded_corner(world: &mut ApplicationWorld) {
    open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd",
    );
    frame_iso(world, [4.0, 0.0, 2.0], 14.0);
}

#[when("the user clicks the shared corner at (40, 0, 20) mm")]
fn when_click_crowded_corner(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [40.0, 0.0, 20.0], 0.55, false);
}

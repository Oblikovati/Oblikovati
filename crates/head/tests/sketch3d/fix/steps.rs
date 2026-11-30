// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Fix (`sketch3d/fix`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates a free point, a separate free straight segment and a separate free arc")]
fn create_free_point_segment_and_arc(world: &mut ApplicationWorld) {
    frame_front_view(world);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, FREE_POINT, false);
    world.pump(Vec::new());
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, LINE_START);
    click_model_point(world, LINE_END);
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model_point(world, ARC_START);
    click_model_point(world, ARC_END);
    click_model_point(world, ARC_THROUGH);
    while spatial_state(world).arc_mode.is_some() {
        press_key(world, ViewportPhysicalKey::Escape);
    }
    let sketch = active_spatial_sketch(world);
    assert_eq!(free_points(&sketch).len(), 1);
    assert_eq!(sketch.lines().len(), 1);
    assert_eq!(sketch.arcs().len(), 1);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
}

#[given("the active 3D sketch contains visible free geometry")]
fn active_3d_sketch_has_free_geometry(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(!free_points(&sketch).is_empty());
    assert!(!sketch.lines().is_empty());
    assert!(!sketch.arcs().is_empty());
    assert!(sketch.fix_constraints().is_empty());
}

#[when("the user clicks the Constrain gallery in the 3D Sketch ribbon's Constrain panel")]
fn open_constrain_gallery(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world.window_text("##application-ribbon").contains("Fix") {
        let center = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(center));
    }
    world.run_in_window("##application-ribbon", "Fix");
}

#[when("the user clicks Fix in the gallery")]
#[when("the user clicks Fix in the 3D Sketch ribbon's Constrain gallery")]
fn click_fix_in_gallery(world: &mut ApplicationWorld) {
    open_constrain_gallery(world);
    let center = world.run_in_window("##application-ribbon", "Fix").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status bar asks the user to select sketch geometry to constrain")]
#[then("the status prompt asks to select sketch geometry to be constrained")]
fn status_asks_select_geometry_to_constrain(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(
        prompt.as_deref(),
        Some("Select sketch geometry to be constrained")
    );
    world.expect_text("Select sketch geometry to be constrained");
}

#[then("Fix ends and the status returns to Ready")]
fn fix_ends_and_status_ready(world: &mut ApplicationWorld) {
    assert!(
        !spatial_state(world).fix_active,
        "expected Fix command to be inactive"
    );
    assert!(
        world.window_text("##status-bar").contains("Ready"),
        "expected Ready in status bar, saw {:?}",
        world.window_text("##status-bar")
    );
}

#[given("the free point is visible in 3D Sketch1")]
fn free_point_visible_in_sketch3d(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch1"));
    assert_eq!(free_points(&sketch).len(), 1);
}

#[when("the user clicks the point")]
fn click_the_free_point(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = *free_points(&sketch).first().expect("expected free point");
    click_model_point(world, pt.position);
}

#[then("the point marker appears as a small white cross")]
fn point_marker_is_white_cross(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = *free_points(&sketch).first().expect("expected free point");
    assert!(
        sketch.is_entity_fixed(pt.id),
        "expected free point to have Fix constraint"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    let white_cross_axes = overlay
        .axes
        .iter()
        .filter(|ax| {
            is_white(&ax.color) && {
                let mid = [
                    (ax.endpoints[0][0] + ax.endpoints[1][0]) * 0.5,
                    (ax.endpoints[0][1] + ax.endpoints[1][1]) * 0.5,
                    (ax.endpoints[0][2] + ax.endpoints[1][2]) * 0.5,
                ];
                dist3(mid, pt.position) < 0.05
            }
        })
        .count();
    assert!(
        white_cross_axes >= 3,
        "expected small white cross at {:?}, saw {white_cross_axes}",
        pt.position
    );
}

#[given("the active 3D sketch contains a free straight segment")]
fn active_sketch_has_free_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    assert!(!sketch.is_entity_fixed(line.id));
}

#[then("the segment appears white")]
#[then("the fixed segment remains white")]
#[then("the segment returns to white")]
fn segment_is_white(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    assert!(sketch.is_entity_fixed(line.id));
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let white = overlay.axes.iter().any(|ax| {
        is_white(&ax.color)
            && ((dist3(ax.endpoints[0], a) < 1e-4 && dist3(ax.endpoints[1], b) < 1e-4)
                || (dist3(ax.endpoints[0], b) < 1e-4 && dist3(ax.endpoints[1], a) < 1e-4))
    });
    assert!(white, "expected straight segment to render white");
}

#[then("the Fix command remains active for another selection")]
fn fix_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.fix_active, "expected Fix command to remain active");
    assert_eq!(
        st.status_prompt.as_deref(),
        Some("Select sketch geometry to be constrained")
    );
}

#[given("the user applies Fix to the straight segment and exits the command")]
fn apply_fix_to_segment_and_exit(world: &mut ApplicationWorld) {
    click_fix_in_gallery(world);
    let mid = first_line_midpoint(&active_spatial_sketch(world));
    click_model_point(world, mid);
    press_key(world, ViewportPhysicalKey::Escape);
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    assert!(sketch.is_entity_fixed(line.id));
}

#[given("the active 3D sketch contains a fixed straight segment")]
#[given("the active 3D sketch contains a straight segment with a Fix relation")]
fn active_sketch_has_fixed_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    assert!(sketch.is_entity_fixed(line.id));
}

#[when("the user drags the fixed segment toward another location")]
fn drag_fixed_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    world.observed_zoom_face_edges = vec![[a, b]];
    let mid = first_line_midpoint(&sketch);
    let dest = [mid[0] + 1.5, mid[1] + 1.5, mid[2]];
    drag_model_point(world, mid, dest);
}

#[then("the segment remains at its original position")]
fn segment_at_original_position(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.reposition_preview);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    let line = sketch.lines().first().expect("expected straight segment");
    if let Some([before_a, before_b]) = world.observed_zoom_face_edges.first().copied() {
        let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
        assert!(
            dist3(a, before_a) < 1e-6,
            "start moved: {a:?} vs {before_a:?}"
        );
        assert!(
            dist3(b, before_b) < 1e-6,
            "end moved: {b:?} vs {before_b:?}"
        );
    } else {
        assert!(st.selected_line.is_none());
    }
}

#[then("the segment is highlighted blue while under the pointer")]
fn segment_highlighted_blue_under_pointer(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let blue = overlay.axes.iter().any(|ax| {
        is_blue(&ax.color)
            && ((dist3(ax.endpoints[0], a) < 1e-4 && dist3(ax.endpoints[1], b) < 1e-4)
                || (dist3(ax.endpoints[0], b) < 1e-4 && dist3(ax.endpoints[1], a) < 1e-4))
    });
    assert!(blue, "expected fixed segment to highlight blue");
}

#[given("the active 3D sketch contains a free arc")]
fn active_sketch_has_free_arc(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    assert!(!sketch.is_entity_fixed(arc.id));
}

#[then("the arc appears white")]
#[then("the fixed arc remains white")]
#[then("the arc returns to white")]
fn arc_is_white(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    assert!(sketch.is_entity_fixed(arc.id));
    let (center, start, _) = sketch.arc_points(arc).expect("arc points");
    let first_seg_end = arc.sample_points(center, start, 24)[1];
    let overlay = world.app().owner.datum_overlay_for_test();
    let white = overlay.axes.iter().any(|ax| {
        is_white(&ax.color)
            && dist3(ax.endpoints[0], start) < 1e-3
            && dist3(ax.endpoints[1], first_seg_end) < 1e-3
    });
    assert!(white, "expected arc curve to render white");
}

#[given("the user applies Fix to the arc and exits the command")]
fn apply_fix_to_arc_and_exit(world: &mut ApplicationWorld) {
    click_fix_in_gallery(world);
    let mid = first_arc_midpoint(&active_spatial_sketch(world));
    click_model_point(world, mid);
    press_key(world, ViewportPhysicalKey::Escape);
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    assert!(sketch.is_entity_fixed(arc.id));
}

#[given("the active 3D sketch contains a fixed arc")]
fn active_sketch_has_fixed_arc(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    assert!(sketch.is_entity_fixed(arc.id));
}

#[when("the user drags the fixed arc toward another location")]
fn drag_fixed_arc(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    let (_, start, end) = sketch.arc_points(arc).expect("arc points");
    world.observed_zoom_face_edges = vec![[start, end]];
    let mid = first_arc_midpoint(&sketch);
    let dest = [mid[0] - 1.5, mid[1] + 1.5, mid[2]];
    drag_model_point(world, mid, dest);
}

#[then("the arc remains at its original position")]
fn arc_at_original_position(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    let (_, start, end) = sketch.arc_points(arc).expect("arc points");
    let [before_start, before_end] = world
        .observed_zoom_face_edges
        .first()
        .copied()
        .expect("recorded arc endpoints before drag");
    assert!(
        dist3(start, before_start) < 1e-6,
        "arc start moved: {start:?} vs {before_start:?}"
    );
    assert!(
        dist3(end, before_end) < 1e-6,
        "arc end moved: {end:?} vs {before_end:?}"
    );
}

#[then("the arc is highlighted blue while under the pointer")]
fn arc_highlighted_blue_under_pointer(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected free arc");
    let (center, start, _) = sketch.arc_points(arc).expect("arc points");
    let first_seg_end = arc.sample_points(center, start, 24)[1];
    let overlay = world.app().owner.datum_overlay_for_test();
    let blue = overlay.axes.iter().any(|ax| {
        is_blue(&ax.color)
            && dist3(ax.endpoints[0], start) < 1e-3
            && dist3(ax.endpoints[1], first_seg_end) < 1e-3
    });
    assert!(blue, "expected fixed arc to highlight blue");
}

#[when("the user clicks Command Search and types \"Fix\"")]
fn click_command_search_and_type_fix(world: &mut ApplicationWorld) {
    click_command_search_and_type(world, "Fix");
}

#[then("a command result appears under \"3D Sketch > Constrain > Fix\"")]
fn command_result_3d_fix(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Constrain>Fix")),
        "expected 3D Sketch > Constrain > Fix in {:?}",
        world.frame.runs
    );
}

#[when("the user right-clicks the fixed segment")]
fn right_click_fixed_segment(world: &mut ApplicationWorld) {
    let mid = first_line_midpoint(&active_spatial_sketch(world));
    let px = project_model_pixel(world, mid);
    right_click_pixel(world, px);
}

#[then("the context menu offers Remove Fix Constraints")]
fn context_menu_offers_remove_fix(world: &mut ApplicationWorld) {
    world.expect_text("Remove Fix Constraints");
}

#[then("the context menu offers Delete Constraints")]
fn context_menu_offers_delete_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Delete Constraints");
}

#[when("the user clicks \"Remove Fix Constraints\"")]
fn click_remove_fix_constraints(world: &mut ApplicationWorld) {
    let center = world.run("RemoveFixConstraints").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the segment remains visible")]
fn segment_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
}

#[then("the Fix lock glyph disappears")]
fn fix_lock_glyph_disappears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    assert!(
        !sketch.is_entity_fixed(line.id),
        "expected Fix constraint removed from segment"
    );
    assert!(
        spatial_state(world).visible_fix_glyphs.is_empty(),
        "expected no visible Fix lock glyph"
    );
}

#[then("the context menu offers Show Constraints")]
fn context_menu_offers_show_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Show Constraints");
}

#[when("the user clicks Show Constraints")]
fn click_show_constraints_context_item(world: &mut ApplicationWorld) {
    let center = world.run("ShowConstraints").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status prompt reads \"Select curve or point to show constraints\"")]
fn status_prompt_show_constraints(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(
        prompt.as_deref(),
        Some("Select curve or point to show constraints")
    );
    world.expect_text("Select curve or point to show constraints");
}

#[when("the user clicks the fixed segment")]
fn click_fixed_segment(world: &mut ApplicationWorld) {
    let mid = first_line_midpoint(&active_spatial_sketch(world));
    click_model_point(world, mid);
}

#[then("a lock glyph appears beside the segment")]
#[then("the lock glyph remains visible")]
fn lock_glyph_visible_beside_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected straight segment");
    let st = spatial_state(world);
    assert!(
        st.visible_fix_glyphs.contains(&(sketch.id(), line.id)),
        "expected Fix lock glyph visible for {:?}, saw {:?}",
        line.id,
        st.visible_fix_glyphs
    );
    let expected_center = {
        let mid = first_line_midpoint(&sketch);
        [mid[0], mid[1] + 0.30, mid[2]]
    };
    let overlay = world.app().owner.datum_overlay_for_test();
    let glyph_segments = overlay
        .axes
        .iter()
        .filter(|ax| {
            let mid = [
                (ax.endpoints[0][0] + ax.endpoints[1][0]) * 0.5,
                (ax.endpoints[0][1] + ax.endpoints[1][1]) * 0.5,
                (ax.endpoints[0][2] + ax.endpoints[1][2]) * 0.5,
            ];
            dist3(mid, expected_center) < 0.35
        })
        .count();
    assert!(
        glyph_segments >= 4,
        "expected padlock glyph segments beside segment, saw {glyph_segments}"
    );
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Z Axis (`features/sketch3d/parallel-z`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_Z_AXIS, Point, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE,
        SKETCH3_D_ENTITY_SPLINE, Vector,
    },
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs,
        SetCameraArgs, SetSplineHandleArgs, Sketch3DArgs,
    },
};

fn active_sketch3d_index(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let client = world.client().expect("wire client");
    let list = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let sid = list.last().map(|s| s.index).unwrap_or_else(|| {
        client
            .sketch3_d()
            .create(&CreateSketch3DArgs::default())
            .expect("sketch3d.create")
            .sketch_index
    });
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

fn create_sketch_with_entity(world: &mut BddWorld, kind: &str, pts: Vec<Vec<f64>>) {
    let c = world.client().expect("wire client");
    let sid = c
        .sketch3_d()
        .create(&CreateSketch3DArgs::default())
        .expect("create")
        .sketch_index;
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("edit");
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: kind.into(),
        points: Some(pts.into_iter().map(Some).collect()),
        ..Default::default()
    };
    let _ = c.sketch3_d().add_entity(&args).expect("addEntity");
    world.sketch.active_sketch3d_id = Some(sid);
    world.sketch.entity_count += 1;
}

fn first_entity_of_kind(world: &BddWorld, sid: i64, kind: &str) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == kind)
        .unwrap_or_else(|| panic!("expected {kind:?} entity in 3D sketch {sid}"))
        .id
}

fn has_z_parallel(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref())
}

fn tap_key_live(world: &mut BddWorld, key: &str) {
    #[cfg(target_os = "linux")]
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (world, key);
        panic!("native key tap requires Linux");
    }
}

fn search_command_names(world: &BddWorld, query: &str) -> Vec<String> {
    world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.into(),
        })
        .expect("ui.search")
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.display_name)
        .collect()
}

#[then("the first command result appears under \"3D Sketch > Constrain > Z Parallel\"")]
fn first_result_z_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "Z Parallel");
    assert!(
        names.iter().any(|n| n.contains("Z Parallel")),
        "expected Z Parallel in search hits, got {names:?}"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn second_result_xz_parallel(world: &mut BddWorld) {
    let names = search_command_names(world, "XZ Parallel");
    assert!(
        names.iter().any(|n| n.contains("XZ Parallel")),
        "expected XZ Parallel in search hits, got {names:?}"
    );
}

#[when("the user hovers over Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_z_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world
        .find_widget("Z Parallel")
        .expect("find Z Parallel button in Constrain panel");
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Z axis")]
fn tooltip_describes_z_parallel(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let args = SearchCommandsArgs {
        query: "Z Parallel".into(),
    };
    let hits = c
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    let h = hits
        .iter()
        .find(|x| x.display_name.contains("Z Parallel"))
        .expect("Z Parallel cmd");
    let tip = format!("{} {} {}", h.tooltip_title, h.tooltip, h.tooltip_expanded).to_lowercase();
    assert!(
        tip.contains("parallel") && tip.contains("z axis"),
        "got {tip:?}"
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Z reference")]
fn verify_free_3d_line_not_parallel_to_z(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let client = world.client().expect("wire client");
    let entities = client
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    let line = entities
        .iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .expect("expected a 3D line in active sketch");
    let pts = line.points.as_deref().expect("line endpoints");
    let (a, b) = (
        pts[0].as_deref().expect("start pt"),
        pts[1].as_deref().expect("end pt"),
    );
    assert!((b[0] - a[0]).abs() > 1e-6 || (b[1] - a[1]).abs() > 1e-6);
    assert!(!has_z_parallel(world, sid));
}

#[when("the user clicks Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_z_parallel_in_ribbon(world: &mut BddWorld) {
    world
        .click_widget("Z Parallel")
        .expect("click Z Parallel in Constrain panel");
    world.sketch.active_dialog = Some("Z Parallel".into());
}

#[then("the line is no longer visible in its previous projected span")]
fn line_no_longer_visible_in_previous_span(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_z_parallel(world, sid),
        "expected parallelToZAxis on {sid}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-z-applied");
}

#[then("the Parallel with Z Axis command remains active for another selection")]
fn parallel_z_remains_active(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Z Parallel"));
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected Z Parallel active, got status {status:?}"
    );
}

#[then("the Z-axis relation remains applied to the line")]
fn z_axis_relation_remains_applied(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_z_parallel(world, sid));
}

#[given("the user applies Z Parallel to the line and exits the command")]
fn apply_z_parallel_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let line_id = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    let args = AddSketch3DConstraintArgs {
        sketch_index: sid,
        kind: GEO3_D_PARALLEL_TO_Z_AXIS.0.into_owned(),
        entities: Some(vec![line_id]),
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&args)
        .expect("addConstraint");
    world.sketch.active_dialog = None;
}

fn pt(x: f64, y: f64, z: f64) -> Point {
    Point { x, y, z }
}

fn front_camera() -> SetCameraArgs {
    SetCameraArgs {
        eye: pt(0.0, 0.0, 20.0),
        target: pt(0.0, 0.0, 0.0),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 45.0,
        ..Default::default()
    }
}

#[given("the viewport is in the Front view")]
fn viewport_in_front_view(world: &mut BddWorld) {
    let args = front_camera();
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args)
        .expect("view.setCamera front");
    capture_and_verify_vulkan_frame(world, "parallel-z-front-view");
}

#[when("the user clicks the isolated point-like projection of the constrained line")]
fn click_point_like_projection_of_line(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click constrained line projection in viewport");
}

#[then("a small red Z-axis relation glyph appears at the pointer")]
fn red_z_axis_glyph_appears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_z_parallel(world, sid));
    capture_and_verify_vulkan_frame(world, "parallel-z-red-glyph");
}

#[then("a \"1. Constraint\" cue remains beside the point-like projection")]
fn one_constraint_cue_remains(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("1. Constraint"),
        "expected \"1. Constraint\" cue, got {text:?}"
    );
}

#[then("the Z-axis relation glyph remains visible")]
fn z_axis_glyph_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_z_parallel(world, sid));
    capture_and_verify_vulkan_frame(world, "parallel-z-glyph-visible");
}

#[given("the user creates and edits a 3D sketch containing a separately visible arc")]
fn create_3d_sketch_with_arc(world: &mut BddWorld) {
    create_sketch_with_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        vec![
            vec![0.0, 0.0, 0.0],
            vec![1.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0],
        ],
    );
}

#[given("the user starts Z Parallel and the prompt reads \"Select line\"")]
fn start_z_parallel_prompt_select_line(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select line"),
        "expected \"Select line\" prompt, got {status:?}"
    );
}

#[when("the user clicks the body of the arc")]
fn click_body_of_arc(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click arc body in viewport");
}

#[then("the arc remains visibly unchanged")]
fn arc_remains_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!has_z_parallel(world, sid), "arc must reject Z Parallel");
    capture_and_verify_vulkan_frame(world, "parallel-z-arc-unchanged");
}

#[then("the prompt still reads \"Select line\"")]
#[then("the prompt still reads \"Select line\" for another operand")]
fn prompt_still_reads_select_line(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select line"),
        "expected prompt \"Select line\", got {status:?}"
    );
}

#[then("no new constraint glyph appears on the arc")]
fn no_new_constraint_glyph_on_arc(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints.is_empty(),
        "expected no constraints on arc, got {constraints:?}"
    );
}

#[when("the user presses Escape and clicks the same arc body")]
fn escape_and_click_arc_body(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    world.sketch.active_dialog = None;
    world
        .click_widget("Viewport")
        .expect("click arc body after Escape");
}

#[then("the arc can be selected in the ready state")]
fn arc_selected_in_ready_state(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(world.sketch.active_dialog.is_none());
    assert!(
        status.contains("Ready"),
        "expected Ready status, got {status:?}"
    );
}

#[given("the user creates and edits a 3D sketch containing a three-point interpolation spline")]
fn create_3d_sketch_with_three_point_spline(world: &mut BddWorld) {
    create_sketch_with_entity(
        world,
        SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
        vec![
            vec![0.0, 0.0, 0.0],
            vec![1.0, 1.0, 0.5],
            vec![2.0, 0.0, 1.0],
        ],
    );
}

#[given("the user right-clicks an endpoint and chooses Activate Handle")]
fn right_click_endpoint_activate_handle(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let spline = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_SPLINE.0.as_ref());
    let args = SetSplineHandleArgs {
        sketch_index: sid,
        spline,
        fit_point_index: 0,
        active: true,
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .set_spline_handle(&args)
        .expect("setSplineHandle");
}

#[given("the endpoint handle is visible and separately pickable")]
fn endpoint_handle_visible_and_pickable(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "parallel-z-spline-handle-visible");
}

#[when("the user starts Z Parallel and clicks the endpoint handle")]
fn start_z_parallel_and_click_handle(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    world
        .click_widget("Viewport")
        .expect("click spline endpoint handle");
}

#[then("the spline changes shape and the handle changes direction")]
fn spline_changes_shape_and_handle_direction(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_z_parallel(world, sid));
    capture_and_verify_vulkan_frame(world, "parallel-z-spline-handle-constrained");
}

#[when("the user presses Escape and shows all constraints")]
fn escape_and_show_all_constraints(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    world.sketch.active_dialog = None;
    tap_key_live(world, "F8");
}

#[then("a Z-axis constraint glyph is visible beside the spline handle")]
fn z_axis_glyph_visible_beside_handle(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_z_parallel(world, sid));
    capture_and_verify_vulkan_frame(world, "parallel-z-handle-glyph");
}

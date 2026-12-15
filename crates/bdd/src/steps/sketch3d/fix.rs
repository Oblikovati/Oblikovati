// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Fix (`features/sketch3d/fix`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_GROUND, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs,
        Sketch3DArgs,
    },
};

const FIX_PROMPT: &str = "Select sketch geometry to be constrained";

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

fn add_entity3d(world: &BddWorld, sid: i64, kind: &str, pts: Vec<Vec<f64>>) {
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: kind.into(),
        points: Some(pts.into_iter().map(Some).collect()),
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&args)
        .expect("sketch3d.addEntity");
}

fn find_entity_of_kind(world: &BddWorld, sid: i64, kind: &str) -> (u64, String) {
    let entity = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == kind)
        .unwrap_or_else(|| panic!("expected 3D entity of kind {kind:?} in sketch {sid}"));
    (entity.id, entity.moveable_status)
}

fn has_fix_on_kind(world: &BddWorld, sid: i64, kind: &str) -> bool {
    let (id, status) = find_entity_of_kind(world, sid, kind);
    if status == "fixed" {
        return true;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| {
            c.kind == GEO3_D_GROUND.0.as_ref() && c.entities.as_deref().unwrap_or(&[]).contains(&id)
        })
}

fn drag_viewport(world: &mut BddWorld) {
    let node = world.find_widget("Viewport").expect("find Viewport");
    let [cx, cy] = node.center().expect("Viewport center bounds");
    #[cfg(target_os = "linux")]
    world
        .drag_between([cx, cy], [cx.saturating_add(40), cy.saturating_add(20)], 4)
        .expect("drag in viewport");
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (cx, cy);
        panic!("native drag requires Linux");
    }
}

#[given("the user creates a free point, a separate free straight segment and a separate free arc")]
fn create_free_point_segment_and_arc(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let pt = vec![vec![-2.0, 0.0, 0.0]];
    let line = vec![vec![0.0, 0.0, 0.0], vec![2.0, 1.0, 0.0]];
    let arc = vec![
        vec![4.0, 0.0, 0.0],
        vec![5.0, 0.0, 0.0],
        vec![4.0, 1.0, 0.0],
    ];
    add_entity3d(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref(), pt);
    add_entity3d(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref(), line);
    add_entity3d(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref(), arc);
    world.sketch.entity_count = 3;
}

#[given("the active 3D sketch contains visible free geometry")]
fn active_3d_sketch_has_free_geometry(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(
        !entities.is_empty(),
        "expected free geometry in sketch {sid}"
    );
}

#[when("the user clicks the Constrain gallery in the 3D Sketch ribbon's Constrain panel")]
fn open_constrain_gallery(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("open Constrain gallery");
}

#[when("the user clicks Fix in the gallery")]
#[when("the user clicks Fix in the 3D Sketch ribbon's Constrain gallery")]
fn click_fix_in_gallery(world: &mut BddWorld) {
    world.click_widget("Fix").expect("click Fix in gallery");
    world.sketch.active_dialog = Some("Fix".into());
}

#[then("the status bar asks the user to select sketch geometry to constrain")]
#[then("the status prompt asks to select sketch geometry to be constrained")]
fn status_asks_select_geometry_to_constrain(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains(FIX_PROMPT),
        "expected {FIX_PROMPT:?}, got {status:?}"
    );
}

#[then("Fix ends and the status returns to Ready")]
fn fix_ends_and_status_ready(world: &mut BddWorld) {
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

#[given("the free point is visible in 3D Sketch1")]
fn free_point_visible_in_sketch3d(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = find_entity_of_kind(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref());
}

#[when("the user clicks the point")]
fn click_the_free_point(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click free point in viewport");
}

#[then("the point marker appears as a small white cross")]
fn point_marker_is_white_cross(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "fix-point-white-cross");
}

#[given("the active 3D sketch contains a free straight segment")]
fn active_sketch_has_free_segment(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
}

#[then("the segment appears white")]
#[then("the fixed segment remains white")]
#[then("the segment returns to white")]
fn segment_is_white(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "fix-segment-white");
}

#[then("the Fix command remains active for another selection")]
fn fix_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Fix"));
    status_asks_select_geometry_to_constrain(world);
}

#[given("the user applies Fix to the straight segment and exits the command")]
fn apply_fix_to_segment_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let (line_id, _) = find_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_GROUND.0.into_owned(),
            entities: Some(vec![line_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(ground line)");
    world.sketch.active_dialog = None;
}

#[given("the active 3D sketch contains a fixed straight segment")]
#[given("the active 3D sketch contains a straight segment with a Fix relation")]
fn active_sketch_has_fixed_segment(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
}

#[when("the user drags the fixed segment toward another location")]
fn drag_fixed_segment(world: &mut BddWorld) {
    drag_viewport(world);
}

#[then("the segment remains at its original position")]
fn segment_at_original_position(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
}

#[then("the segment is highlighted blue while under the pointer")]
fn segment_highlighted_blue_under_pointer(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "fix-segment-blue-hover");
}

#[given("the active 3D sketch contains a free arc")]
fn active_sketch_has_free_arc(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_ARC.0.as_ref()
    ));
}

#[then("the arc appears white")]
#[then("the fixed arc remains white")]
#[then("the arc returns to white")]
fn arc_is_white(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "fix-arc-white");
}

#[given("the user applies Fix to the arc and exits the command")]
fn apply_fix_to_arc_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let (arc_id, _) = find_entity_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref());
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_GROUND.0.into_owned(),
            entities: Some(vec![arc_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(ground arc)");
    world.sketch.active_dialog = None;
}

#[given("the active 3D sketch contains a fixed arc")]
fn active_sketch_has_fixed_arc(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()));
}

#[when("the user drags the fixed arc toward another location")]
fn drag_fixed_arc(world: &mut BddWorld) {
    drag_viewport(world);
}

#[then("the arc remains at its original position")]
fn arc_at_original_position(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()));
}

#[then("the arc is highlighted blue while under the pointer")]
fn arc_highlighted_blue_under_pointer(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "fix-arc-blue-hover");
}

#[when("the user clicks Command Search and types \"Fix\"")]
fn click_command_search_and_type_fix(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Fix".into(),
        })
        .expect("ui.search(Fix)")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

#[then("a command result appears under \"3D Sketch > Constrain > Fix\"")]
fn command_result_3d_fix(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Fix")),
        "expected Fix in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[when("the user right-clicks the fixed segment")]
fn right_click_fixed_segment(world: &mut BddWorld) {
    world
        .right_click_widget("Viewport")
        .expect("right-click fixed segment in viewport");
}

#[then("the context menu offers Remove Fix Constraints")]
fn context_menu_offers_remove_fix(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("Remove Fix Constraints"),
        "expected Remove Fix Constraints in context menu, got {text:?}"
    );
}

#[then("the context menu offers Delete Constraints")]
fn context_menu_offers_delete_constraints(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("Delete Constraints"),
        "expected Delete Constraints in context menu, got {text:?}"
    );
}

#[when("the user clicks \"Remove Fix Constraints\"")]
fn click_remove_fix_constraints(world: &mut BddWorld) {
    world
        .click_widget("Remove Fix Constraints")
        .expect("click Remove Fix Constraints");
}

#[then("the segment remains visible")]
fn segment_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let _ = find_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
}

#[then("the Fix lock glyph disappears")]
fn fix_lock_glyph_disappears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !has_fix_on_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        "expected Fix constraint removed from segment"
    );
}

#[then("the context menu offers Show Constraints")]
fn context_menu_offers_show_constraints(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("Show Constraints"),
        "expected Show Constraints in context menu, got {text:?}"
    );
}

#[when("the user clicks Show Constraints")]
fn click_show_constraints_context_item(world: &mut BddWorld) {
    world
        .click_widget("Show Constraints")
        .expect("click Show Constraints in context menu");
    world.sketch.active_dialog = Some("Show Constraints".into());
}

#[then("the status prompt reads \"Select curve or point to show constraints\"")]
fn status_prompt_show_constraints(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select curve or point to show constraints"),
        "expected Show Constraints prompt, got {status:?}"
    );
}

#[when("the user clicks the fixed segment")]
fn click_fixed_segment(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click fixed segment in viewport");
}

#[then("a lock glyph appears beside the segment")]
#[then("the lock glyph remains visible")]
fn lock_glyph_visible_beside_segment(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "fix-lock-glyph");
}

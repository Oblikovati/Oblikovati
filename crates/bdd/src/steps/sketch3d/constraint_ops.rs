// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for 3D Sketch constraint & surface-curve BDD step modules (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    types::{Point, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, Vector},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, BodyInfo, Constraint3DInfo,
        CreateSketch3DArgs, SearchCommandsArgs, SetCameraArgs, Sketch3DArgs, Sketch3DEntityInfo,
    },
};

pub(super) fn current_sketch3d(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let client = world.client().expect("wire client");
    client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected an active 3D sketch")
        .index
}

fn find_or_create_sketch3d(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let list = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    if let Some(last) = list.last() {
        return last.index;
    }
    let args = CreateSketch3DArgs::default();
    client
        .sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index
}

pub(super) fn active_sketch3d(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let sid = find_or_create_sketch3d(world);
    let client = world.client().expect("wire client");
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

pub(super) fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let client = world.client().expect("wire client");
    let args = CreateSketch3DArgs { name: name.into() };
    let sid = client
        .sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

pub(super) fn create_sketch_with_entity(world: &mut BddWorld, kind: &str, pts: Vec<Vec<f64>>) {
    let sid = create_named_sketch3d(world, "");
    let _ = add_entity3d(world, sid, kind, pts);
    world.sketch.entity_count += 1;
}

pub(super) fn add_entity3d(world: &BddWorld, sid: i64, kind: &str, pts: Vec<Vec<f64>>) -> u64 {
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: kind.into(),
        points: Some(pts.into_iter().map(Some).collect()),
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&args)
        .expect("sketch3d.addEntity")
        .entity_id
}

pub(super) fn add_line3d(world: &BddWorld, sid: i64, p0: [f64; 3], p1: [f64; 3]) -> u64 {
    let pts = vec![p0.to_vec(), p1.to_vec()];
    add_entity3d(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref(), pts)
}

pub(super) fn add_arc3d(
    world: &BddWorld,
    sid: i64,
    p0: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
) -> u64 {
    let pts = vec![p0.to_vec(), p1.to_vec(), p2.to_vec()];
    add_entity3d(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref(), pts)
}

pub(super) fn add_constraint3d(world: &BddWorld, sid: i64, kind: &str, entities: Vec<u64>) {
    let args = AddSketch3DConstraintArgs {
        sketch_index: sid,
        kind: kind.into(),
        entities: Some(entities),
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&args)
        .expect("sketch3d.addConstraint");
}

pub(super) fn entities3d(world: &BddWorld, sid: i64) -> Vec<Sketch3DEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
}

pub(super) fn ids_of_kind(world: &BddWorld, sid: i64, kind: &str) -> Vec<u64> {
    entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.id)
        .collect()
}

pub(super) fn first_entity_of_kind(world: &BddWorld, sid: i64, kind: &str) -> Sketch3DEntityInfo {
    entities3d(world, sid)
        .into_iter()
        .find(|e| e.kind == kind)
        .unwrap_or_else(|| panic!("expected {kind:?} entity in 3D sketch {sid}"))
}

pub(super) fn first_line_endpoints(world: &BddWorld, sid: i64) -> ([f64; 3], [f64; 3]) {
    let line = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    let pts = line.points.as_deref().expect("line endpoints");
    let a = pts[0].as_deref().expect("start");
    let b = pts[1].as_deref().expect("end");
    ([a[0], a[1], a[2]], [b[0], b[1], b[2]])
}

pub(super) fn constraints3d(world: &BddWorld, sid: i64) -> Vec<Constraint3DInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
}

pub(super) fn has_constraint(world: &BddWorld, sid: i64, kind: &str) -> bool {
    constraints3d(world, sid).iter().any(|c| c.kind == kind)
}

pub(super) fn status_text(world: &BddWorld) -> String {
    world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text
}

pub(super) fn assert_status_contains(world: &BddWorld, needle: &str) {
    let text = status_text(world);
    assert!(
        text.contains(needle),
        "expected status containing {needle:?}, got {text:?}"
    );
}

pub(super) fn assert_command_active(world: &BddWorld, expected: &str) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some(expected));
    let status = status_text(world);
    assert!(
        !status.eq_ignore_ascii_case("Ready"),
        "expected {expected:?} active, got status {status:?}"
    );
}

fn search_command_infos(world: &BddWorld, query: &str) -> Vec<oblikovati_api::wire::CommandInfo> {
    let args = SearchCommandsArgs {
        query: query.into(),
    };
    world
        .client()
        .expect("wire client")
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default()
}

pub(super) fn search_commands(world: &mut BddWorld, query: &str) {
    let hits = search_command_infos(world, query);
    world.shell.last_search_hits = hits.into_iter().map(|c| c.display_name).collect();
}

pub(super) fn assert_search_hit(world: &BddWorld, query: &str) {
    let hits = search_command_infos(world, query);
    assert!(
        hits.iter().any(|c| c.display_name.contains(query)),
        "expected {query:?} in command search hits, got {hits:?}"
    );
}

pub(super) fn command_tooltip(world: &BddWorld, query: &str) -> String {
    let hits = search_command_infos(world, query);
    let needle = query.to_ascii_lowercase();
    let hit = hits
        .iter()
        .find(|c| c.display_name.to_ascii_lowercase().contains(&needle))
        .unwrap_or_else(|| panic!("expected {query:?} in command registry"));
    format!(
        "{} {} {}",
        hit.tooltip_title, hit.tooltip, hit.tooltip_expanded
    )
    .to_ascii_lowercase()
}

pub(super) fn assert_tooltip_any(world: &BddWorld, query: &str, needles: &[&str]) {
    let tip = command_tooltip(world, query);
    assert!(
        needles.iter().any(|n| tip.contains(n)),
        "expected tooltip for {query:?} to match one of {needles:?}, got {tip:?}"
    );
}

pub(super) fn ui_text(world: &BddWorld) -> String {
    collect_accessible_text(&world.query_widgets().expect("query AT-SPI widgets"))
}

pub(super) fn assert_ui_contains(world: &BddWorld, needles: &[&str]) {
    let text = ui_text(world);
    for needle in needles {
        assert!(
            text.contains(needle),
            "expected {needle:?} in accessible UI, got {text:?}"
        );
    }
}

pub(super) fn assert_ui_absent(world: &BddWorld, needle: &str) {
    let text = ui_text(world);
    assert!(
        !text.contains(needle),
        "expected {needle:?} absent from accessible UI"
    );
}

pub(super) fn start_tool(world: &mut BddWorld, widget: &str, dialog: &str) {
    world
        .click_widget(widget)
        .unwrap_or_else(|e| panic!("click {widget:?}: {e}"));
    world.sketch.active_dialog = Some(dialog.into());
}

fn pt3(p: [f64; 3]) -> Point {
    Point {
        x: p[0],
        y: p[1],
        z: p[2],
    }
}

pub(super) fn set_camera_view(world: &mut BddWorld, eye: [f64; 3], target: [f64; 3], tag: &str) {
    let args = SetCameraArgs {
        eye: pt3(eye),
        target: pt3(target),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 45.0,
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c.view().set_camera(&args).expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, tag);
}

pub(super) fn bodies_list(world: &BddWorld) -> Vec<BodyInfo> {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default()
}

pub(super) fn tap_key_live(world: &mut BddWorld, key: &str) {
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

pub(super) fn drag_viewport(world: &mut BddWorld) {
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

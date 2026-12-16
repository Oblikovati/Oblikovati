// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for 3D Sketch constraint & surface-curve BDD step modules (#4303),
//! delegating core sketch/a11y/input operations to [`super::shared_live`].

pub(super) use super::shared_live::status_text;
use super::shared_live::{
    active_sketch3d_index, add_constraint_3d_live, add_entity_3d, assert_accessible_absent,
    assert_accessible_contains, create_and_edit_sketch3d, ensure_active_sketch3d,
    sketch3d_entities, viewport_offset,
};
use crate::{
    steps::shell::{
        capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::given;
use oblikovati_api::{
    json::EmptyObject,
    types::{Point, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, Vector},
    wire::{
        BodyInfo, Constraint3DInfo, SearchCommandsArgs, SetCameraArgs, Sketch3DArgs,
        Sketch3DEntityInfo,
    },
};

pub(super) fn current_sketch3d(world: &BddWorld) -> i64 {
    active_sketch3d_index(world)
}

pub(super) fn active_sketch3d(world: &mut BddWorld) -> i64 {
    ensure_active_sketch3d(world, None)
}

pub(super) fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    create_and_edit_sketch3d(world, name)
}

pub(super) fn create_sketch_with_entity(world: &mut BddWorld, kind: &str, pts: Vec<Vec<f64>>) {
    let sid = create_named_sketch3d(world, "");
    let _ = add_entity3d(world, sid, kind, pts);
    world.sketch.entity_count += 1;
}

pub(super) fn add_entity3d(world: &BddWorld, sid: i64, kind: &str, pts: Vec<Vec<f64>>) -> u64 {
    let wrapped = Some(pts.into_iter().map(Some).collect());
    add_entity_3d(world, sid, kind, wrapped, false).entity_id
}

pub(super) fn add_line3d(world: &BddWorld, sid: i64, p0: [f64; 3], p1: [f64; 3]) -> u64 {
    add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        vec![p0.to_vec(), p1.to_vec()],
    )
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
    add_constraint_3d_live(world, sid, kind, entities);
}

pub(super) fn entities3d(world: &BddWorld, sid: i64) -> Vec<Sketch3DEntityInfo> {
    sketch3d_entities(world, sid)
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

pub(super) fn assert_status_contains(world: &BddWorld, needle: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let text = status_text(world);
        if text.contains(needle) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected status containing {needle:?}, got {text:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

pub(super) fn assert_command_active(world: &BddWorld, expected: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let status = status_text(world);
        if !status.eq_ignore_ascii_case("Ready") {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected {expected:?} active, got status {status:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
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

pub(super) fn assert_ui_contains(world: &BddWorld, needles: &[&str]) {
    for needle in needles {
        assert_accessible_contains(world, needle);
    }
}

pub(super) fn assert_ui_absent(world: &BddWorld, needle: &str) {
    assert_accessible_absent(world, needle);
}

pub(super) fn start_tool(world: &mut BddWorld, widget: &str, _dialog: &str) {
    world
        .click_widget(widget)
        .unwrap_or_else(|e| panic!("click {widget:?}: {e}"));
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
        fov: 45.0_f64.to_radians(),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c.view().set_camera(&args).expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, tag);
}

pub(super) fn aim_and_click_3d_point(world: &mut BddWorld, target: [f64; 3]) {
    let eye = [target[0], target[1], target[2] + 15.0];
    set_camera_view(world, eye, target, "aim-3d-target");
    super::shared_live::click_viewport_offset(world, 0, 0);
}

pub(super) fn aim_and_click_nth_entity(world: &mut BddWorld, kind: &str, nth: usize) {
    let sid = current_sketch3d(world);
    let matches: Vec<_> = entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == kind)
        .collect();
    let Some(ent) = matches.get(nth).or_else(|| matches.first()) else {
        super::shared_live::click_viewport_offset(world, 0, 0);
        return;
    };
    let pts = ent.points.as_deref().unwrap_or(&[]);
    let target = match (
        pts.first().and_then(Option::as_deref),
        pts.get(1).and_then(Option::as_deref),
    ) {
        (Some(a), Some(b)) if ent.kind == "line" => [
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5,
            (a[2] + b[2]) * 0.5,
        ],
        (_, Some(mid)) => [mid[0], mid[1], mid[2]],
        (Some(p), None) => [p[0], p[1], p[2]],
        _ => [0.0, 0.0, 0.0],
    };
    aim_and_click_3d_point(world, target);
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
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

pub(super) fn drag_viewport(world: &mut BddWorld) {
    let [cx, cy] = viewport_offset(world, 0, 0);
    world
        .drag_between([cx, cy], [cx.saturating_add(40), cy.saturating_add(20)], 4)
        .expect("drag in viewport");
}

#[given("the MCAD Software is running")]
fn given_mcad_software_is_running(world: &mut BddWorld) {
    if world.app().is_err() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
}

#[given("the MCAD Software has a part document open")]
fn given_mcad_has_part_document_open(world: &mut BddWorld) {
    if world.app().is_err() {
        open_pinned_in_live_window(world, "fixtures/cad/blank-metric-part.opd");
        return;
    }
    let has_docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .is_some_and(|d| !d.is_empty());
    if !has_docs {
        let f = world
            .copy_pinned_fixture("fixtures/cad/blank-metric-part.opd")
            .unwrap();
        let _ = open_document_wire(world, &f);
    }
}

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open")]
fn given_writable_blank_metric_part_backtick(world: &mut BddWorld) {
    open_pinned_in_live_window(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open")]
fn given_writable_docking_visible_solid_backtick(world: &mut BddWorld) {
    open_pinned_in_live_window(world, "fixtures/cad/docking-visible-solid-current.opd");
}

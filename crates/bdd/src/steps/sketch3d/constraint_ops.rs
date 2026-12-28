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
use cucumber as _;
use oblikovati_api::{
    json::EmptyObject,
    types::{Point, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, Vector},
    wire::{BodyInfo, Constraint3DInfo, SetCameraArgs, Sketch3DArgs, Sketch3DEntityInfo},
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

pub(super) fn assert_has_constraint(world: &BddWorld, sid: i64, kind: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        if has_constraint(world, sid, kind) {
            return;
        }
        if std::time::Instant::now() >= deadline {
            let found = constraints3d(world, sid);
            let status = status_text(world);
            panic!(
                "expected 3D constraint {kind:?} on sketch {sid}, got {found:?} (status={status:?})"
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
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

/// Status-bar prompts a running 3D Sketch constraint command shows. The host exposes no
/// active-command name on the wire for 3D sketch tools, so the prompt is the observable proof
/// that `command` (and not only "some command") is running.
fn command_status_prompts(command: &str) -> &'static [&'static str] {
    match command {
        "Parallel" | "Perpendicular" | "Colinear" => &["Select line", "Select line, plane or axis"],
        "X Parallel" | "Y Parallel" | "Z Parallel" => &["Select line"],
        "XY Parallel" | "XZ Parallel" | "YZ Parallel" => &["Select line, arc or spline"],
        other => panic!(
            "no status prompts known for 3D Sketch command {other:?} (expected Parallel, \
             Perpendicular, Colinear, or an X/Y/Z/XY/XZ/YZ Parallel command)"
        ),
    }
}

pub(super) fn assert_command_active(world: &BddWorld, expected: &str) {
    let prompts = command_status_prompts(expected);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let status = status_text(world);
        if prompts.iter().any(|p| status.eq_ignore_ascii_case(p)) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected {expected:?} active (status one of {prompts:?}), got status {status:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

pub(super) fn search_commands(world: &mut BddWorld, query: &str) {
    super::command_search::search(world, query);
}

/// The points of a line come before a free point that the step made after it.
pub(super) fn aim_and_click_last_point(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    let points = ids_of_kind(
        world,
        sid,
        oblikovati_api::types::SKETCH3_D_ENTITY_POINT.0.as_ref(),
    );
    let last = points
        .len()
        .checked_sub(1)
        .expect("a point in the 3D sketch");
    aim_and_click_nth_entity(world, "point", last);
}

/// The help below the pointer, which is on the button `query`, in small letters.
pub(super) fn command_tooltip(world: &BddWorld, query: &str) -> String {
    let is_help = |node: &crate::a11y::A11yNode| node.name.contains('\n');
    let help = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        let nodes = world.query_widgets().expect("accessible widgets");
        nodes.into_iter().find(is_help)
    });
    let help = help.unwrap_or_else(|| panic!("help of {query:?}: expected it below the pointer"));
    help.name.to_ascii_lowercase()
}

pub(super) fn assert_tooltip_any(world: &BddWorld, query: &str, needles: &[&str]) {
    let tip = command_tooltip(world, query);
    assert!(
        needles.iter().any(|n| tip.contains(n)),
        "expected tooltip for {query:?} to match one of {needles:?}, got {tip:?}"
    );
}

#[cucumber::then(regex = r#"^the tooltip is titled "(Parallel with [XYZ]+ (?:Axis|Plane))"$"#)]
fn the_help_has_the_title(world: &mut BddWorld, title: String) {
    let help = command_tooltip(world, &title);
    let shown = help.lines().next().unwrap_or_default().to_owned();
    assert_eq!(shown, title.to_ascii_lowercase(), "title of the help");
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

/// Expand collapsed ribbon `panel` when `button` is not yet visible, then click exact `button`.
pub(super) fn click_panel_button(world: &mut BddWorld, panel: &str, button: &str) {
    ensure_panel_button_visible(world, panel, button);
    world
        .click_widget_with_role(button, "button")
        .unwrap_or_else(|e| panic!("click {button:?} in {panel:?} panel: {e}"));
}

/// Expand collapsed ribbon `panel` when `button` is not yet visible, then hover `button`.
pub(super) fn hover_panel_button(world: &mut BddWorld, panel: &str, button: &str) {
    ensure_panel_button_visible(world, panel, button);
    world
        .hover_widget(button)
        .unwrap_or_else(|e| panic!("hover {button:?} in {panel:?} panel: {e}"));
}

fn ensure_panel_button_visible(world: &mut BddWorld, panel: &str, button: &str) {
    let visible = world.query_widgets().is_ok_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.role == "button" && n.name.eq_ignore_ascii_case(button))
    });
    if !visible {
        world
            .click_widget_with_role(panel, "button")
            .or_else(|_| world.click_widget(panel))
            .unwrap_or_else(|e| panic!("expand {panel:?} ribbon panel: {e}"));
    }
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
    super::pick_colour::note(world);
    super::shared_live::click_viewport_offset(world, 0, 0);
}

pub(super) fn aim_and_right_click_3d_point(world: &mut BddWorld, target: [f64; 3]) {
    let eye = [target[0], target[1], target[2] + 15.0];
    set_camera_view(world, eye, target, "aim-3d-target");
    super::pick_colour::note(world);
    super::shared_live::right_click_viewport_offset(world, 0, 0);
}

/// Aim the camera at the `nth` live entity of `kind` and click it; fails when the sketch
/// has no such entity instead of clicking an arbitrary spot.
pub(super) fn aim_and_click_nth_entity(world: &mut BddWorld, kind: &str, nth: usize) {
    let target = nth_entity_click_target(world, kind, nth);
    aim_and_click_3d_point(world, target);
}

/// Aim the camera at the `nth` live entity of `kind` and right-click it.
pub(super) fn aim_and_right_click_nth_entity(world: &mut BddWorld, kind: &str, nth: usize) {
    let target = nth_entity_click_target(world, kind, nth);
    aim_and_right_click_3d_point(world, target);
}

fn nth_entity_click_target(world: &BddWorld, kind: &str, nth: usize) -> [f64; 3] {
    let sid = current_sketch3d(world);
    let matches: Vec<_> = entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == kind)
        .collect();
    let ent = matches.get(nth).unwrap_or_else(|| {
        panic!(
            "expected a {kind:?} entity at index {nth} in 3D sketch {sid}, found {} of that kind",
            matches.len()
        )
    });
    entity_click_target(ent)
        .unwrap_or_else(|| panic!("3D sketch entity {ent:?}: expected at least one point"))
}

/// Return `(center, start, end)` for the `nth` arc in the active 3D sketch.
pub(super) fn arc_points_3d(world: &BddWorld, nth: usize) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let sid = current_sketch3d(world);
    let arc = entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_ARC.0.as_ref())
        .nth(nth)
        .unwrap_or_else(|| panic!("expected arc at index {nth} in 3D sketch {sid}"));
    let pts = arc.points.as_deref().expect("arc points");
    let to_arr = |i: usize| {
        let p = pts[i].as_deref().expect("arc point");
        [p[0], p[1], p[2]]
    };
    (to_arr(0), to_arr(1), to_arr(2))
}

/// Pick point for an entity: a line's midpoint, else its second (mid/through) point, else
/// its only point.
fn entity_click_target(ent: &Sketch3DEntityInfo) -> Option<[f64; 3]> {
    let pts = ent.points.as_deref().unwrap_or(&[]);
    let first = pts.first().and_then(Option::as_deref);
    let second = pts.get(1).and_then(Option::as_deref);
    let third = pts.get(2).and_then(Option::as_deref);
    let fourth = pts.get(3).and_then(Option::as_deref);
    match (first, second) {
        (Some(center), Some(start)) if ent.kind == "arc" => middle_of_arc(center, start, third?),
        (Some(a), Some(b)) if ent.kind == "line" => {
            Some(std::array::from_fn(|i| (a[i] + b[i]) * 0.5))
        }
        (Some(p0), Some(p1)) if ent.kind == "controlPointSpline" => match (third, fourth) {
            (Some(p2), Some(p3)) => Some(std::array::from_fn(|i| {
                (p0[i] + 3.0 * p1[i] + 3.0 * p2[i] + p3[i]) * 0.125
            })),
            _ => Some([p1[0], p1[1], p1[2]]),
        },
        (_, Some(mid)) => Some([mid[0], mid[1], mid[2]]),
        (Some(p), None) => Some([p[0], p[1], p[2]]),
        _ => None,
    }
}

/// The place on the arc that is as far from its start as from its end.
fn middle_of_arc(center: &[f64], start: &[f64], end: &[f64]) -> Option<[f64; 3]> {
    let side = |axis: usize| (start[axis] + end[axis]) * 0.5 - center[axis];
    let radius = (0..3)
        .map(|axis| (start[axis] - center[axis]).powi(2))
        .sum::<f64>()
        .sqrt();
    let side_len = side(0).hypot(side(1)).hypot(side(2));
    if side_len > 1e-9 {
        let ratio = radius / side_len;
        let place = std::array::from_fn(|axis| center[axis] + ratio * side(axis));
        return ratio.is_finite().then_some(place);
    }
    // 180-degree semicircle in the XY plane: rotate (start - center) by +90 deg CCW around +Z.
    let dx = start[0] - center[0];
    let dy = start[1] - center[1];
    (dx.hypot(dy) > 1e-9).then_some([center[0] - dy, center[1] + dx, center[2]])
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

pub(crate) fn given_mcad_software_is_running(world: &mut BddWorld) {
    if world.app().is_err() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
}

pub(crate) fn given_mcad_has_part_document_open(world: &mut BddWorld) {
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
#[cfg(test)]
mod tests {
    use super::*;

    fn entity(kind: &str, pts: Vec<Vec<f64>>) -> Sketch3DEntityInfo {
        Sketch3DEntityInfo {
            kind: kind.into(),
            points: Some(pts.into_iter().map(Some).collect()),
            ..Default::default()
        }
    }

    #[test]
    fn entity_click_target_uses_line_midpoint_arc_midpoint_or_single_point() {
        let line = entity("line", vec![vec![0.0, 0.0, 0.0], vec![2.0, 4.0, 6.0]]);
        assert_eq!(entity_click_target(&line), Some([1.0, 2.0, 3.0]));
        let arc = entity(
            "arc",
            // The interface gives the center, the start and the end.
            vec![vec![0.0; 3], vec![5.0, 0.0, 0.0], vec![3.0, 4.0, 0.0]],
        );
        let [x, y, _] = entity_click_target(&arc).expect("arc place");
        assert!((x - 2.0 * 5_f64.sqrt()).abs() < 1e-9 && (y - 5_f64.sqrt()).abs() < 1e-9);
        let semicircle = entity(
            "arc",
            vec![
                vec![2.0, 0.0, 0.0],
                vec![1.0, 0.0, 0.0],
                vec![3.0, 0.0, 0.0],
            ],
        );
        let [sx, sy, sz] = entity_click_target(&semicircle).expect("semicircle place");
        assert!((sx - 2.0).abs() < 1e-9 && (sy + 1.0).abs() < 1e-9 && sz.abs() < 1e-9);
        let point = entity("point", vec![vec![5.0, 6.0, 7.0]]);
        assert_eq!(entity_click_target(&point), Some([5.0, 6.0, 7.0]));
        assert_eq!(entity_click_target(&entity("point", vec![])), None);
    }

    #[test]
    fn command_status_prompts_name_each_command_family() {
        assert!(command_status_prompts("Parallel").contains(&"Select line"));
        assert_eq!(command_status_prompts("Z Parallel"), &["Select line"]);
        assert_eq!(
            command_status_prompts("XZ Parallel"),
            &["Select line, arc or spline"]
        );
        let unknown = std::panic::catch_unwind(|| command_status_prompts("Bogus"));
        assert!(unknown.is_err());
    }
}

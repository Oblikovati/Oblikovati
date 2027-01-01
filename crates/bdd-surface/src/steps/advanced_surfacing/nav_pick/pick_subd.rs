// SPDX-License-Identifier: GPL-2.0-only
//! Picks of hulls, CVs, and parts of subdivision bodies with the pointer (#4304, review of #4453).

use super::view_pick::{
    assert_drawn_picked, assert_edges_picked, assert_picked, assert_points_picked, box_around,
    drag_places, pick_place_with, pick_with, picked_refs, start_pick,
};
use crate::steps::{
    advanced_surfacing::{
        assertions::assert_selection_exact,
        audit::{
            collections::add_flat_patch,
            drawn_panels::{click_place, look_down_at},
        },
        eval::blackbox::{ensure_cv_curve, ensure_subd_body},
        geometry_probe::{
            Point3, edge_key, edge_poles, edge_samples, feature_body, feature_id, live_faces,
        },
        shared::{click_ui_widget, create_nurbs_primitive, list_model_features, start_named_tool},
        shared_steps::show_tool_icon,
        subd_mesh_ext::subd_ops_c::add_sheet_with_pentagon,
        transform::known_patch::{cvs, flat_patch},
    },
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{FreeformCageFace, FreeformGetCageArgs, SelectArgs};
use std::collections::{BTreeMap, BTreeSet};

/// The binding of "a patch with hulls displayed" in `shared_steps.rs` makes this surface.
const HULLED: &str = "Patch1";
const HULL_CURVE: &str = "BaseCurve";
const SUBD: &str = "BaseSubD";
const NURBS: &str = "NurbsSurface";
/// The seam of the torus with the radii 5 cm and 2 cm goes through this CV, in cm. A circle has its
/// next CVs on the corners of the square around it.
const SEAM_CV: Point3 = [7.0, 0.0, 0.0];
const BESIDE_SEAM: [Point3; 2] = [[7.0, 7.0, 0.0], [7.0, -7.0, 0.0]];
/// The largest part along an axis of a unit normal that is perpendicular to it.
const FLAT: f64 = 1e-6;
/// Half the side in cm of a cage face of the sheet with the pentagon, which is in the middle.
const HALF_FACE: f64 = 5.0 / 3.0;
/// The lowest and the highest X and Y in cm of two faces of the cage.
const PENTAGON: [[f64; 2]; 2] = [[-HALF_FACE; 2], [HALF_FACE; 2]];
const LEFT_OF_PENTAGON: [[f64; 2]; 2] = [[-5.0, -HALF_FACE], [-HALF_FACE, HALF_FACE]];
/// Places in cm away from the sides of the surfaces.
const IN_PENTAGON: Point3 = [0.6, -0.6, 0.0];
const BESIDE_PENTAGON: Point3 = [-1.9, 0.6, 0.0];
/// Distance in cm from a block of CVs to the box around it.
const BLOCK_EDGE_CM: f64 = 0.4;

#[given("one CV in the middle of a patch is picked")]
fn given_one_cv_middle_picked(world: &mut BddWorld) {
    let middle = add_block_patch(world)[2][2];
    pick_place_with(world, "Pick CV", middle);
    assert_points_picked(world, &[middle], &[]);
}

/// Make a flat patch with five by five points, and give the rows of its CVs.
fn add_block_patch(world: &mut BddWorld) -> Vec<Vec<Point3>> {
    flat_patch(world, 5, 2.0, [-4.0, -4.0, 0.0]);
    let (places, columns) = cvs(world);
    places.chunks(columns).map(<[Point3]>::to_vec).collect()
}

/// Drag a box with the tool Pick CV around `count` by `count` CVs from the second row on.
fn pick_cv_block(world: &mut BddWorld, count: usize) {
    let rows = add_block_patch(world);
    let block: Vec<Point3> = rows[1..=count]
        .iter()
        .flat_map(|row| &row[1..=count])
        .copied()
        .collect();
    start_pick(world, "Pick CV");
    look_down_at(world, [0.0; 3]);
    let [first, last] = [block[0], block[block.len() - 1]];
    let outside = |at: Point3, by: f64| [at[0] + by, at[1] + by, at[2]];
    drag_places(
        world,
        outside(first, -BLOCK_EDGE_CM),
        outside(last, BLOCK_EDGE_CM),
    );
    assert_points_picked(world, &block, &[rows[0][0]]);
}

#[given("a CV on the seam of a periodic surface is picked")]
fn given_cv_on_periodic_seam(world: &mut BddWorld) {
    create_nurbs_primitive(world, "torus", "PeriodicSrf");
    pick_place_with(world, "Pick CV", SEAM_CV);
    assert_points_picked(world, &[SEAM_CV], &BESIDE_SEAM);
}

#[given("a 3 x 3 block of CVs is picked")]
fn given_3x3_cv_block(world: &mut BddWorld) {
    pick_cv_block(world, 3);
}

#[given("a 2x2 block of CVs is picked")]
fn given_2x2_cv_block(world: &mut BddWorld) {
    pick_cv_block(world, 2);
}

#[when("I grow the selection")]
fn when_grow_selection(world: &mut BddWorld) {
    start_named_tool(world, "Grow Current Selection");
}

#[when("I shrink the selection")]
fn when_shrink_selection(world: &mut BddWorld) {
    start_named_tool(world, "Shrink Current Selection");
}

#[then("the eight neighbouring CVs are added to the selection")]
fn then_eight_neighbors_added(world: &mut BddWorld) {
    assert_selection_exact(world, 9);
}

#[then("CVs on both sides of the seam are picked")]
fn then_cvs_both_sides_seam(world: &mut BddWorld) {
    assert_selection_exact(world, 9);
    for at in BESIDE_SEAM {
        assert_drawn_picked(world, at, true);
    }
}

#[then("only the centre CV remains picked")]
fn then_only_centre_cv_remains(world: &mut BddWorld) {
    assert_selection_exact(world, 1);
}

/// The surface or the curve of the scenario that has hulls.
fn hulled(world: &BddWorld) -> &'static str {
    let is_curve = world.part.named_feature_kinds.contains_key(HULL_CURVE);
    if is_curve { HULL_CURVE } else { HULLED }
}

fn halfway(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0)
}

/// The two CVs at the start of the first hull line.
fn hull_segment(world: &BddWorld) -> [Point3; 2] {
    let poles = edge_poles(world, hulled(world), 0);
    [poles[0], poles[1]]
}

/// The four CVs around the first hull face of the flat patch. The CV that is not on a side is
/// opposite to the corner, because the hull faces of a flat patch are rectangles.
fn hull_face(world: &BddWorld) -> [Point3; 4] {
    let [corner, along] = hull_segment(world);
    let is_corner = |place: &Point3| (0..3).all(|axis| (place[axis] - corner[axis]).abs() < 1e-6);
    let side = (1..4).find_map(|index| {
        let mut poles = edge_poles(world, HULLED, index);
        if poles.last().is_some_and(is_corner) {
            poles.reverse();
        }
        is_corner(&poles[0]).then_some(poles[1])
    });
    let up = side.unwrap_or_else(|| panic!("expected a second side of {HULLED:?} at {corner:?}"));
    let opposite = std::array::from_fn(|axis| along[axis] + up[axis] - corner[axis]);
    [corner, along, opposite, up]
}

#[given("one CV of a hull segment is picked")]
fn given_one_cv_hull_segment_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, HULL_CURVE);
    let [first, second] = hull_segment(world);
    pick_place_with(world, "Pick CV", first);
    assert_points_picked(world, &[first], &[second]);
}

#[given("a subdivision body with a pentagon face")]
fn given_subd_with_pentagon(world: &mut BddWorld) {
    add_sheet_with_pentagon(world);
    assert_pentagon(world);
}

#[when(regex = r"^(?:I click a hull segment|I left-click that hull segment)$")]
fn when_click_hull_segment(world: &mut BddWorld) {
    let [first, second] = hull_segment(world);
    pick_place_with(world, "Pick Edge", halfway(first, second));
}

#[when("I click inside a hull face")]
fn when_click_hull_face(world: &mut BddWorld) {
    let [corner, _, opposite, _] = hull_face(world);
    pick_place_with(world, "Pick Face", halfway(corner, opposite));
}

#[when("I click inside it")]
fn when_click_inside_pentagon(world: &mut BddWorld) {
    pick_place_with(world, "Pick Face", IN_PENTAGON);
}

#[then(regex = r"^(?:its two end CVs are picked|both CVs are picked)$")]
fn then_two_end_cvs_picked(world: &mut BddWorld) {
    let ends = hull_segment(world);
    assert_points_picked(world, &ends, &[]);
}

#[then("its four corner CVs are picked")]
fn then_four_corner_cvs_picked(world: &mut BddWorld) {
    let corners = hull_face(world);
    assert_points_picked(world, &corners, &[]);
}

#[then("the pentagon face is picked")]
fn then_pentagon_face_picked(world: &mut BddWorld) {
    assert_cage_face_picked(world, PENTAGON);
}

/// The surfaces of the smooth body that come from one face of the cage are picked, and no others.
fn assert_cage_face_picked(world: &BddWorld, [low, high]: [[f64; 2]; 2]) {
    let is_inside = |at: Point3| (0..2).all(|axis| (low[axis]..high[axis]).contains(&at[axis]));
    let faces = live_faces(world).into_iter();
    let own = faces.filter(|face| is_inside(face.point));
    let own: BTreeSet<String> = own.map(|face| format!("face:{}", face.key)).collect();
    assert!(
        !own.is_empty(),
        "expected surfaces from {low:?} to {high:?}"
    );
    eventually("surfaces of the cage face", || {
        let picked: BTreeSet<String> = picked_refs(world)?.into_iter().collect();
        let message = || format!("expected {own:?} picked, got {picked:?}");
        (picked == own).then_some(()).ok_or_else(message)
    });
}

fn assert_pentagon(world: &BddWorld) {
    let counts: Vec<usize> = cage_faces(world).iter().map(Vec::len).collect();
    assert!(
        counts.contains(&5),
        "expected a face with 5 corners, got {counts:?}"
    );
}

/// The corners of each face of the control cage of the subdivision body.
fn cage_faces(world: &BddWorld) -> Vec<Vec<i64>> {
    let id = feature_id(world, SUBD);
    let client = world.client().expect("wire client");
    let cage = client.freeform().get_cage(&FreeformGetCageArgs { id });
    let faces = cage.expect("freeform.getCage").faces.unwrap_or_default();
    let corners = |face: FreeformCageFace| face.vertices.unwrap_or_default();
    faces.into_iter().map(corners).collect()
}

#[given(
    regex = r"^(?:a NURBS surface and a subdivision body|a scene with a subdivision body and a NURBS surface overlapping)$"
)]
fn given_nurbs_and_subd(world: &mut BddWorld) {
    ensure_subd_body(world, SUBD);
    add_flat_patch(world, NURBS, [2.0, 14.0], [2.0, 14.0]);
}

/// The loop crosses the side between the pentagon and the face on its left.
#[given("a face loop that reaches a pentagon")]
fn given_face_loop_reaches_pentagon(world: &mut BddWorld) {
    given_subd_with_pentagon(world);
    pick_place_with(world, "Pick Face Loop", BESIDE_PENTAGON);
}

#[given("an edge loop reaching a 5-valence vertex")]
fn given_edge_loop_5_valence(world: &mut BddWorld) {
    ensure_subd_body(world, SUBD);
    click_edge_with(world, "Pick Subdiv Edge Loop");
}

#[given("one subdivision edge is picked")]
fn given_one_subd_edge_picked(world: &mut BddWorld) {
    ensure_subd_body(world, SUBD);
    let args = SelectArgs {
        refs: Some(vec![format!("edge:{}", edge_key(world, SUBD, 0))]),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args);
    picked.unwrap_or_else(|e| panic!("model.select({args:?}): {e}"));
}

#[given("no subdivision edge is picked")]
fn given_no_subd_edge_picked(world: &mut BddWorld) {
    ensure_subd_body(world, SUBD);
    assert_picked(world, &[]);
}

/// The name of the subdivision body of the scenario. A shared step makes it with a default name.
fn subd_name(world: &BddWorld) -> String {
    let features = list_model_features(world);
    let found = features.iter().find(|feature| feature.kind == "freeform");
    let found = found.unwrap_or_else(|| panic!("expected a subdivision body in {features:?}"));
    found.name.clone()
}

/// Start `tool`, and click the middle of the highest edge of the subdivision body.
fn click_edge_with(world: &mut BddWorld, tool: &str) {
    start_named_tool(world, tool);
    let name = subd_name(world);
    let count = feature_body(world, &name).edges as usize;
    let middles = (0..count).map(|index| edge_samples(world, &name, index, 3)[1]);
    let highest = middles.max_by(|a, b| a[2].total_cmp(&b[2]));
    let at = highest.unwrap_or_else(|| panic!("expected edges on {name:?}"));
    look_down_at(world, at);
    click_place(world, at);
}

/// The scenario tells what the tool "Pick Subdiv" takes.
#[when(regex = r"^(?:I box-pick both with Pick Subdiv|I box both with Pick Subdivision Body)$")]
fn when_box_pick_subdiv(world: &mut BddWorld) {
    start_named_tool(world, "Pick Subdiv");
    box_around(world, &[SUBD, NURBS]);
}

#[when("I pick a face loop")]
fn when_pick_face_loop(world: &mut BddWorld) {
    let name = subd_name(world);
    pick_with(world, "Pick Face Loop", &name);
}

#[when("I click an edge with Pick Subdiv Edge Loop")]
fn when_click_subd_edge_loop(world: &mut BddWorld) {
    click_edge_with(world, "Pick Subdiv Edge Loop");
}

#[when("I apply Pick Subdiv Edge Loop From Edge")]
fn when_apply_loop_from_edge(world: &mut BddWorld) {
    start_named_tool(world, "Pick Subdiv Edge Loop From Edge");
}

/// The window shows the refusal to a user who clicks the button; the API gives it as an error.
#[when("I run Loop from Edge")]
fn when_click_loop_from_edge(world: &mut BddWorld) {
    let name = "Pick Subdiv Edge Loop From Edge";
    show_tool_icon(world, name);
    click_ui_widget(world, name);
}

#[then("only the subdivision body is picked")]
fn then_only_subd_picked(world: &mut BddWorld) {
    assert_picked(world, &[SUBD]);
}

/// The loop over the middle of the box goes around the X axis or around the Y axis.
#[then("all faces around the loop are picked")]
fn then_all_faces_loop_picked(world: &mut BddWorld) {
    let loops = [0, 1].map(|axis| faces_around(world, axis));
    assert!(
        loops.iter().all(|keys| keys.len() >= 4),
        "expected two loops of faces, got {loops:?}"
    );
    eventually("picked faces", || {
        let picked: BTreeSet<String> = picked_refs(world)?.into_iter().collect();
        let message = || format!("expected one of {loops:?} picked, got {picked:?}");
        loops.contains(&picked).then_some(()).ok_or_else(message)
    });
}

/// The items of the faces that go around `axis`: their normals have no part along it.
fn faces_around(world: &BddWorld, axis: usize) -> BTreeSet<String> {
    let faces = live_faces(world).into_iter();
    let own = faces.filter(|face| face.normal[axis].abs() < FLAT);
    own.map(|face| format!("face:{}", face.key)).collect()
}

#[then("the loop ends before the pentagon")]
fn then_loop_ends_before_pentagon(world: &mut BddWorld) {
    assert_cage_face_picked(world, LEFT_OF_PENTAGON);
}

#[then(
    regex = r"^(?:the entire edge loop through that edge is picked|the whole loop containing that edge is picked)$"
)]
fn then_entire_edge_loop_picked(world: &mut BddWorld) {
    let name = subd_name(world);
    assert_edges_picked(world, &name);
}

/// At a vertex with five edges, a loop has no opposite edge, thus it must end there.
#[then("the loop ends at that vertex")]
fn then_edge_loop_ends_at_vertex(world: &mut BddWorld) {
    assert_edges_picked(world, SUBD);
    let mut counts = BTreeMap::<i64, usize>::new();
    for corners in cage_faces(world) {
        for corner in corners {
            *counts.entry(corner).or_default() += 1;
        }
    }
    let has_five = counts.values().any(|count| *count == 5);
    assert!(has_five, "expected a vertex with 5 edges, got {counts:?}");
}

#[then(regex = r#"^the message "([^"]+)" is shown$"#)]
fn then_message_shown(world: &mut BddWorld, message: String) {
    expect::text_shown(world, &[&message]);
}

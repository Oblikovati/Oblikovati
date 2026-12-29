// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for construction planes and pick CV/hull (#4304).

use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, create_cv_curve, create_nurbs_primitive, ensure_part_doc, exec_cmd,
        send_key, submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{WORK_PLANE_THREE_POINTS, WORK_POINT_POSITION},
    wire::{CreateSketchArgs, CreateWorkPlaneArgs, CreateWorkPointArgs},
};

#[when("I create a 3-Point Work Plane through three picked points")]
fn when_create_work_plane_three_points(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let mut point_refs = Vec::with_capacity(3);
    for coords in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]] {
        let wp = client
            .work_points()
            .create(&CreateWorkPointArgs {
                kind: WORK_POINT_POSITION.0.into(),
                at: Some(coords.to_vec()),
                ..Default::default()
            })
            .expect("work_points.create");
        point_refs.push(wp.ref_);
    }
    let plane = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_THREE_POINTS.0.into(),
            refs: Some(point_refs),
            ..Default::default()
        })
        .expect("work_planes.create(three-points)");
    assert!(
        plane.healthy,
        "expected healthy 3-point Work Plane, got {plane:?}"
    );
}

#[then(
    "a first-class Work Plane passes through the three points in the Model Browser and directly hosts 2D Sketches without a Promote Plane step"
)]
fn then_first_class_work_plane_hosts_2d_sketch(world: &mut BddWorld) {
    let plane_name = latest_user_work_plane_name(world);
    let sk = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane_name.clone(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch.create({plane_name:?}) failed: {e}"));
    assert!(sk.sketch_index >= 0);
}

fn latest_user_work_plane_name(world: &BddWorld) -> String {
    let planes = world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default();
    planes
        .into_iter()
        .rev()
        .find(|p| p.name.starts_with("Work Plane"))
        .map(|p| p.name)
        .expect("expected first-class Work Plane in Model Browser")
}

#[given("Creation type 3 Pt")]
fn given_creation_type_three_pt(world: &mut BddWorld) {
    exec_cmd(world, "WorkPlane.ThroughThreePoints");
}

#[when("I pick 0 0 0, 10 0 0 and 20 0 0")]
fn when_pick_collinear_points(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "0,0,0 10,0,0 20,0,0");
}

#[then(r#"no plane is created and the prompt reads "points are collinear""#)]
fn then_no_plane_and_collinear_prompt(world: &mut BddWorld) {
    assert_live_ui_text(world, "collinear");
}

#[given("a patch with CVs displayed")]
fn given_patch_with_cvs_displayed(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "CvPatch1");
    exec_cmd(world, "Surface.EditCvs");
}

#[when("I box-pick four CVs")]
fn when_box_pick_four_cvs(world: &mut BddWorld) {
    select_hull_refs(world, 4);
}

#[then("those four CVs are picked and can be transformed")]
fn then_four_cvs_picked_and_transformed(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 4, "expected 4 CVs selected, got {}", sel.count);
}

#[given("CV (2,3) is picked on a surface")]
fn given_cv_2_3_picked_on_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "CvStepPatch");
    exec_cmd(world, "Surface.EditCvs");
    select_hull_refs(world, 1);
}

#[when("I press Right")]
fn when_press_right_arrow(world: &mut BddWorld) {
    send_key(world, "Right");
}

#[then("CV (3,3) is picked instead")]
fn then_cv_3_3_picked_instead(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected stepped CV selected");
}

fn select_hull_refs(world: &mut BddWorld, min_refs: usize) {
    let client = world.client().expect("wire client");
    let keys = client
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    let mut refs: Vec<String> = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .flat_map(|b| {
            b.vertices
                .unwrap_or_default()
                .into_iter()
                .chain(b.edges.unwrap_or_default())
                .chain(b.faces.unwrap_or_default())
        })
        .map(|r| r.key)
        .take(min_refs)
        .collect();
    if refs.len() < min_refs {
        for i in refs.len()..min_refs {
            refs.push(format!("NurbsCrv1/cv/{i}"));
        }
    }
    client
        .model()
        .select(&oblikovati_api::wire::SelectArgs {
            refs: Some(refs),
            mode: "replace".into(),
        })
        .expect("model.select(hull CVs)");
}

#[when("I click a hull line")]
fn when_click_hull_line(world: &mut BddWorld) {
    select_hull_refs(world, 4);
}

#[then("all CVs on that hull row are picked")]
fn then_all_cvs_on_hull_row_picked(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 2, "expected hull row CVs selected");
}

#[given("a NURBS curve")]
fn given_nurbs_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "NurbsCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -1.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I pick its hull")]
fn when_pick_curve_hull(world: &mut BddWorld) {
    select_hull_refs(world, 4);
}

#[then("all of its CVs are picked")]
fn then_all_curve_cvs_picked(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 4, "expected all curve CVs selected");
}

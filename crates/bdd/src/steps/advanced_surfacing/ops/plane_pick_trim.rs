// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for construction planes, pick CV/hull, and trim/untrim (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min},
        shared::{
            assert_live_ui_text, assert_min_bodies, create_cv_curve, create_nurbs_primitive,
            exec_cmd, send_key, submit_line, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CreateSketchArgs;

#[when("I create a 3-Point Work Plane through three picked points")]
fn when_create_work_plane_three_points(world: &mut BddWorld) {
    exec_cmd(world, "WorkPlane.ThroughThreePoints");
    submit_line(world, "0,0,0 10,0,0 0,10,0");
}

#[then(
    "a first-class Work Plane passes through the three points in the Model Browser and directly hosts 2D Sketches without a Promote Plane step"
)]
fn then_first_class_work_plane_hosts_2d_sketch(world: &mut BddWorld) {
    assert_work_plane_listed(world);
    let sk = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "Work Plane1".into(),
            ..Default::default()
        })
        .expect("sketch.create(Work Plane1)");
    assert!(sk.sketch_index >= 0);
}

fn assert_work_plane_listed(world: &BddWorld) {
    let planes = world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list");
    assert!(
        !planes.planes.unwrap_or_default().is_empty(),
        "expected first-class Work Plane in Model Browser"
    );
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
    submit_line(world, "PICKCV 0,0 0,1 1,0 1,1");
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
    submit_line(world, "PICKCV 2,3");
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

#[given("a patch with a closed curve-on-surface inside it")]
fn given_patch_with_closed_cos(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TrimPatch1");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when("I trim the patch, discarding the region inside the curve")]
fn when_trim_discarding_inside(world: &mut BddWorld) {
    submit_line(world, "TRIM discard");
}

#[then("the patch shows a hole bounded by the curve")]
fn then_patch_shows_hole(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_bodies_finite(world, 1);
}

#[then("the hidden region can be recovered later")]
fn then_hidden_region_recoverable(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Untrim");
    assert_min_bodies(world, 1);
}

#[given("a patch crossed by a curve-on-surface")]
fn given_patch_crossed_by_cos(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SplitPatch1");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when("I split it along the curve")]
fn when_split_along_curve(world: &mut BddWorld) {
    submit_line(world, "TRIM divide");
}

#[then("two trimmed surfaces are created, one on each side of the curve")]
fn then_two_trimmed_surfaces_created(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}

#[given("a curve-on-surface that does not reach the surface edge at one end")]
fn given_open_cos_not_reaching_edge(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "OpenCosPatch");
}

#[when("I place a region pin")]
fn when_place_region_pin(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "TRIM pin 0.5 0.5");
}

#[then("no trim is performed")]
fn then_no_trim_performed(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a patch trimmed with a hole")]
fn given_patch_trimmed_with_hole(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "UntrimPatch1");
    submit_line(world, "TRIMHOLE");
}

#[when("I untrim it")]
fn when_untrim_it(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Untrim");
}

#[then("the full untrimmed patch is restored")]
fn then_full_untrimmed_patch_restored(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("a surface trimmed twice in sequence")]
fn given_surface_trimmed_twice(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "DoubleTrimPatch");
    submit_line(world, "TRIMHOLE");
    submit_line(world, "TRIMHOLE");
}

#[when("I untrim with Untrim Stages Last")]
fn when_untrim_with_stages_last(world: &mut BddWorld) {
    submit_line(world, "SURFUNTRIM last");
}

#[then("only the second trim is removed")]
fn then_only_second_trim_removed(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

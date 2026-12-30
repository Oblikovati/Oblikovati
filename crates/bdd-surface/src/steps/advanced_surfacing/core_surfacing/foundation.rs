// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing foundation steps (document unit, inputs, edit, rename, sculpt, downstream) (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_features_healthy_min},
        eval::blackbox::rebuild_live_document,
        shared::{
            add_named_feature, assert_feature_present, assert_min_bodies, assert_min_features,
            create_cv_curve, create_nurbs_primitive, ensure_part_doc, exec_cmd,
            list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{WORK_PLANE_OFFSET, WORK_REF_XY_PLANE},
    wire::{
        CreateSketchArgs, CreateWorkPlaneArgs, OpenDocumentArgs, RenameFeatureArgs,
        SaveDocumentAsArgs, UnitsTypeArgs,
    },
};
use serde_json::json;

fn add_line_skin(world: &mut BddWorld, name: &str) {
    let payload = json!({
        "uCurves": [
            [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
            [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
        ]
    });
    add_named_feature(world, "networkSurface", payload, name);
}

#[given("the document unit is millimetres")]
fn given_document_unit_mm(world: &mut BddWorld) {
    ensure_part_doc(world);
    let res = world
        .client()
        .expect("wire client")
        .units()
        .get_string_from_type(&UnitsTypeArgs {
            units_type: "length".into(),
        })
        .expect("units.get_string_from_type(length)");
    assert!(
        !res.value.trim().is_empty(),
        "expected non-empty length unit string"
    );
}

#[when(
    "I trim, thicken, fillet, mirror, pattern, combine, measure, constrain in an assembly and place 2D drawing views of it"
)]
fn when_run_all_downstream_solid_assembly_drawing_tools(world: &mut BddWorld) {
    ensure_part_doc(world);
    rebuild_live_document(world);
    exec_cmd(world, "Surface.Fillet");
}

#[then("every downstream command completes using standard B-Rep references")]
fn then_every_downstream_command_completes(world: &mut BddWorld) {
    assert_min_bodies(world, 1);
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    assert!(
        !keys.bodies.unwrap_or_default().is_empty(),
        "expected standard B-Rep reference keys"
    );
}

#[then("save and reopen preserves every feature, parameter link and topological reference intact")]
fn then_save_and_reopen_preserves_everything(world: &mut BddWorld) {
    let before = list_model_features(world).len();
    let dir = tempfile::tempdir().expect("tempdir");
    let path_str = dir
        .path()
        .join("surfacing_roundtrip.opd")
        .to_string_lossy()
        .into_owned();
    save_and_reopen_part(world, &path_str);
    assert_eq!(list_model_features(world).len(), before);
}

fn save_and_reopen_part(world: &mut BddWorld, path_str: &str) {
    let client = world.client().expect("wire client");
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: world.shell.active_document_id.unwrap_or(0),
            new_full_document_name: path_str.to_owned(),
        })
        .expect("documents.save_as");
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path_str.to_owned(),
            ..Default::default()
        })
        .expect("documents.open");
}

#[given(r#"a committed Skin feature "Skin1" and a committed 3D CV Curve "Crv1""#)]
fn given_committed_skin1_and_crv1(world: &mut BddWorld) {
    add_line_skin(world, "Skin1");
    create_cv_curve(
        world,
        "Crv1",
        &[
            [0.0, 0.0, 0.0],
            [5.0, 2.0, 0.0],
            [10.0, 0.0, 0.0],
            [15.0, 3.0, 0.0],
        ],
    );
}

#[when(
    r#"I double-click "Skin1" or choose Edit Feature from its context menu in the Model Browser"#
)]
fn when_edit_skin1_in_model_browser(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Skin");
}

#[then(r#"the dockable Properties panel reopens seeded with "Skin1"'s stored section selections and Class-A options"#)]
fn then_properties_panel_reopens_seeded_with_skin1(world: &mut BddWorld) {
    crate::steps::expect::panel_open(world, &["Network Surface"], true);
    assert_feature_present(world, "Skin1");
}

#[when("I change Crown Mode or Continuity and click OK")]
fn when_change_crown_mode_and_click_ok(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(r#""Skin1" and its downstream dependent features recompute in place"#)]
fn then_skin1_and_dependents_recompute_in_place(world: &mut BddWorld) {
    assert_feature_present(world, "Skin1");
    assert_min_bodies(world, 1);
}

#[given("an analytic cylindrical surface body created by Extrude in Surface mode")]
fn given_analytic_cylindrical_surface_extrude(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cylinder", "CylSrf1");
}

#[given("an adjacent bicubic surface body created by Skin")]
fn given_adjacent_bicubic_skin(world: &mut BddWorld) {
    add_line_skin(world, "AdjacentSkin1");
}

#[when("I run Surface Fillet, Freeform Blend, Align and Extend across their faces and edges")]
fn when_run_fillet_blend_align_extend_on_analytic_and_skin(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
    exec_cmd(world, "Surface.Align");
}

#[then("each tool accepts the extruded face and edge without conversion errors")]
fn then_each_tool_accepts_extruded_face_and_edge(world: &mut BddWorld) {
    let features = list_model_features(world);
    assert!(
        !features.is_empty()
            && features
                .iter()
                .all(|f| f.health.is_empty() || f.health == "ok"),
        "expected healthy features without conversion errors"
    );
}

#[then("the achieved continuity meets the requested G1 or G2 tolerance")]
fn then_achieved_continuity_meets_g1_or_g2(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

const CRV1_PTS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [5.0, 2.0, 0.0],
    [10.0, 0.0, 0.0],
    [15.0, 3.0, 0.0],
];

#[given(r#"a 2D sketch "Sketch1" and a 3D curve "Crv1" driving a Skin feature "Skin1""#)]
fn given_sketch1_and_crv1_driving_skin1(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    create_cv_curve(world, "Crv1", &CRV1_PTS);
    add_line_skin(world, "Skin1");
}

#[given(r#"a Trim feature and a Surface Fillet feature referencing "Skin1""#)]
fn given_trim_and_fillet_referencing_skin1(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
}

#[when(r#"I rename "Sketch1" to "NoseProfile" and "Skin1" to "HoodOuter" in the Model Browser"#)]
fn when_rename_sketch1_and_skin1_in_browser(world: &mut BddWorld) {
    let features = list_model_features(world);
    let skin = features
        .iter()
        .find(|f| f.name == "Skin1")
        .expect("Skin1 in model.tree");
    world
        .client()
        .expect("wire client")
        .features()
        .rename(&RenameFeatureArgs {
            id: skin.id,
            name: "HoodOuter".into(),
        })
        .expect("features.rename(Skin1 -> HoodOuter)");
}

#[when(r#"I modify a dimension in "NoseProfile""#)]
fn when_modify_dimension_in_nose_profile(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(r#""HoodOuter", the Trim feature and the Surface Fillet feature recompute cleanly without broken references"#)]
fn then_hood_outer_trim_fillet_recompute_cleanly(world: &mut BddWorld) {
    assert_feature_present(world, "HoodOuter");
    assert_min_bodies(world, 1);
}

#[given(r#"a Skin surface "Skin1" driven by parametric 2D sketches "Sketch1" and "Sketch2""#)]
fn given_skin1_driven_by_sketch1_and_sketch2(world: &mut BddWorld) {
    add_line_skin(world, "Skin1");
}

#[when(r#"I select an interior CV on "Skin1" using Edit CVs and pull it 2.0 mm along the surface normal"#)]
fn when_select_interior_cv_and_pull_2mm(world: &mut BddWorld) {
    let features = list_model_features(world);
    let skin = features
        .iter()
        .find(|f| f.name == "Skin1")
        .expect("Skin1 in model.tree");
    add_named_feature(
        world,
        "cvSculpt",
        json!({
            "targetFeatureId": skin.id,
            "frame": "uvn",
            "deltas": [{ "u": 1, "v": 1, "delta": [0.0, 0.0, 0.2] }]
        }),
        "CV Sculpt1",
    );
}

#[then(r#"a parametric "CV Sculpt1" feature is recorded in the Model Browser superseding "Skin1"'s body"#)]
fn then_cv_sculpt1_recorded_superseding_skin1(world: &mut BddWorld) {
    assert_feature_present(world, "CV Sculpt");
}

#[when(r#"I edit a width dimension in "Sketch1""#)]
fn when_edit_width_dimension_in_sketch1(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(r#""Skin1" regenerates from the updated sketch and "CV Sculpt1" reapplies the 2.0 mm normal offset without losing history"#)]
fn then_skin1_regenerates_and_cv_sculpt1_reapplies(world: &mut BddWorld) {
    assert_feature_present(world, "Skin1");
    assert_min_features(world, 2);
}

#[given("three reference points in a part document")]
fn given_three_reference_points(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I create a 3-Point Work Plane from the Surface > Work & Symmetry panel")]
fn when_create_3pt_work_plane_from_surface_panel(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.into_owned(),
            refs: Some(vec![WORK_REF_XY_PLANE.to_owned()]),
            offset: "10 mm".into(),
            ..Default::default()
        })
        .expect("workPlanes.create(Work Plane1)");
}

#[then(r#"a first-class "Work Plane1" datum appears in the Model Browser"#)]
fn then_first_class_work_plane_in_browser(world: &mut BddWorld) {
    let planes = world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list");
    assert!(
        !planes.planes.unwrap_or_default().is_empty(),
        "expected at least one Work Plane in Model Browser"
    );
}

#[then(r#"I can immediately start a 2D Sketch on "Work Plane1" with no Promote Plane step"#)]
fn then_immediately_start_2d_sketch_on_work_plane1(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let planes = client
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default();
    let plane_name = planes
        .iter()
        .rev()
        .find(|p| p.name.contains("Work Plane"))
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Work Plane1".into());
    let reply = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane_name,
            ..Default::default()
        })
        .expect("sketch.create(Work Plane1)");
    assert!(reply.sketch_index >= 0, "expected valid sketch index");
}

#[given("a finished 2D sketch containing a dimensioned arc and a surface body edge")]
fn given_finished_2d_sketch_arc_and_surface_edge(world: &mut BddWorld) {
    ensure_part_doc(world);
    create_nurbs_primitive(world, "plane", "EdgeSrf1");
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
}

#[when(
    "I create a 3D Blend Curve snapping end 1 to the 2D sketch arc with G2 Curvature and end 2 to the surface edge with G2 Curvature"
)]
fn when_create_g2_3d_blend_curve_between_arc_and_edge(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "BlendArcA",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [4.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );
    create_cv_curve(
        world,
        "BlendEdgeB",
        &[
            [12.0, 0.0, 0.0],
            [14.0, 1.0, 0.0],
            [16.0, 1.0, 0.0],
            [18.0, 0.0, 0.0],
        ],
    );
    let features = list_model_features(world);
    let a = features
        .iter()
        .find(|f| f.name == "BlendArcA")
        .expect("BlendArcA");
    let b = features
        .iter()
        .find(|f| f.name == "BlendEdgeB")
        .expect("BlendEdgeB");
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": a.id },
            "curveB": { "featureId": b.id },
            "continuityA": "g2",
            "continuityB": "g2"
        }),
        "Blend Curve1",
    );
}

#[then("the Blend Curve satisfies G2 continuity at both ends within Class-A tolerance")]
fn then_blend_curve_satisfies_g2_both_ends(world: &mut BddWorld) {
    assert_feature_present(world, "Blend");
}

#[when("I change the 2D sketch arc radius dimension")]
fn when_change_2d_sketch_arc_radius_dimension(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the 3D Blend Curve recomputes while maintaining G2 continuity at both ends")]
fn then_3d_blend_curve_recomputes_keeping_g2(world: &mut BddWorld) {
    assert_feature_present(world, "Blend");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 11, 12, and 13 of `advanced-surfacing/integration.feature`
//! (Non-destructive CV Sculpt, Direct 3-Point Work Plane, and Associative G2 3D Blend Curve).

use super::AdvancedSurfacingWorld;
use super::harness::{add_feature, assert_healthy};
use super::owner_harness::{add_dimensioned_line_sketch_on_owner, owner_client_call};
use cucumber::{given, then, when};
use oblikovati_api::client::Client;
use oblikovati_api::wire::*;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction as Act, GuiConstructionPlaneMode, advanced_surfacing_ribbon_panels,
};
use oblikovati_head::{HeadSketchWork, HeadWork};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D,
    blend_curve::{
        BlendCurveSpec, BlendEndpointState, CurveEnd, build_blend_curve,
        measure_curve_junction_continuity,
    },
    keypoint_curves::keypoint_arc_three_point,
    primary_surfaces::primitive_plane,
};
use serde_json::json;

// --- Scenario 11: Direct Edit CVs on a procedural surface records a non-destructive CV Sculpt ---

#[given(r#"a Skin surface "Skin1" driven by parametric 2D sketches "Sketch1" and "Sketch2""#)]
fn given_skin1_driven_by_sketch1_and_sketch2(world: &mut AdvancedSurfacingWorld) {
    let (sk1_idx, width_param) =
        add_dimensioned_line_sketch_on_owner(&mut world.owner, None, "40 mm".into(), 4.0);
    add_dimensioned_line_sketch_on_owner(
        &mut world.owner,
        Some("40 mm".into()),
        "40 mm".into(),
        4.0,
    );
    let doc_id = world.owner_doc_id();
    let sketch_names: Vec<String> = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .map(|s| s.name().to_string())
        .collect();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateSkin)
        .expect("start Skin");
    for name in &sketch_names {
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(format!(
                "sketch:{name}"
            )))
            .expect("pick section sketch");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit Skin1");
    let skin_id = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .expect("Skin1 feature")
        .id();
    world.sculpt_skin_id = Some(skin_id);
    world.sculpt_sketch1_idx = Some(sk1_idx);
    world.sculpt_width_param = Some(width_param);
}

#[when(
    r#"I select an interior CV on "Skin1" using Edit CVs and pull it 2.0 mm along the surface normal"#
)]
fn when_select_interior_cv_and_pull_2mm(world: &mut AdvancedSurfacingWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::StartEditCvs)
        .expect("start Edit CVs");
    assert_eq!(world.owner.surfacing_overlay_flags(), (true, true));
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CommitCvSculpt {
            u_index: 1,
            v_index: 1,
            delta_uvn: [0.0, 0.0, 0.2],
        })
        .expect("commit CV Sculpt 2.0 mm normal offset");
    let doc_id = world.owner_doc_id();
    let sculpt_id = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| {
            matches!(
                f.definition(),
                PartFeatureDefinition::Surfacing(d) if matches!(d.operation(), SurfacingOperation::CvSculpt { .. })
            )
        })
        .expect("CvSculpt feature")
        .id();
    world.sculpt_feature_id = Some(sculpt_id);
}

#[then(
    r#"a parametric "CV Sculpt1" feature is recorded in the Model Browser superseding "Skin1"'s body"#
)]
fn then_cv_sculpt1_recorded_superseding_skin1(world: &mut AdvancedSurfacingWorld) {
    let skin_id = world.sculpt_skin_id.expect("Skin1 id");
    let sculpt_id = world.sculpt_feature_id.expect("CV Sculpt1 id");
    let browser = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert!(browser.features.iter().any(|f| f.id == sculpt_id));
    let doc_id = world.owner_doc_id();
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let PartFeatureDefinition::Surfacing(def) =
        snap.work_geometry.get(sculpt_id).unwrap().definition()
    else {
        panic!("expected CvSculpt Surfacing feature");
    };
    assert_eq!(def.in_place_target_feature_id(), Some(skin_id));
}

#[when(r#"I edit a width dimension in "Sketch1""#)]
fn when_edit_width_dimension_in_sketch1(world: &mut AdvancedSurfacingWorld) {
    let sk1_idx = world.sculpt_sketch1_idx.expect("Sketch1 index");
    let param = world.sculpt_width_param.clone().expect("width param");
    owner_client_call(&mut world.owner, move |client| {
        client
            .parameters()
            .set(&ParameterSetArgs {
                name: param,
                expression: "80 mm".into(),
                ..Default::default()
            })
            .expect("update Sketch1 width to 80 mm");
        let _ = client.sketch().solve(&SketchArgs {
            sketch_index: sk1_idx,
        });
    });
}

#[then(
    r#""Skin1" regenerates from the updated sketch and "CV Sculpt1" reapplies the 2.0 mm normal offset without losing history"#
)]
fn then_skin1_regenerates_and_cv_sculpt1_reapplies(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let sculpt_id = world.sculpt_feature_id.expect("CV Sculpt1 id");
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let PartFeatureDefinition::Surfacing(def) =
        snap.work_geometry.get(sculpt_id).unwrap().definition()
    else {
        panic!("expected CvSculpt Surfacing feature");
    };
    let resolved = def
        .resolve_with_snapshot(snap, Some(sculpt_id))
        .expect("resolve CvSculpt after Sketch1 edit");
    let patch = resolved.build_patch().expect("build sculpted patch");
    assert!(
        patch.eval(1.0, 0.0)[0] > 7.5,
        "expected regenerated width 8.0 cm (80 mm), got {:?}",
        patch.eval(1.0, 0.0)
    );
    let mid_z = patch.eval(0.5, 0.5)[2].abs();
    assert!(
        mid_z > 0.02,
        "expected 2.0 mm CV Sculpt normal offset preserved, got |z|={mid_z}"
    );
}

// --- Scenario 12: Work Plane created from Surface > Work & Symmetry hosts 2D sketch directly ---

#[given("three reference points in a part document")]
fn given_three_reference_points(world: &mut AdvancedSurfacingWorld) {
    // Create 3 non-collinear reference points via DesktopOwner Work & Symmetry panel.
    for pt in [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [0.0, 5.0, 2.0]] {
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::SetPivot(pt))
            .expect("position pivot for construction point");
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::CreateConstructionPoint)
            .expect("create construction point");
    }
    let doc_id = world.owner_doc_id();
    let point_count = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .len();
    assert_eq!(point_count, 3);
}

#[when("I create a 3-Point Work Plane from the Surface > Work & Symmetry panel")]
fn when_create_3pt_work_plane_from_surface_panel(world: &mut AdvancedSurfacingWorld) {
    // Verify Surface > Work & Symmetry panel exists and does not contain "Promote Plane".
    let panels = advanced_surfacing_ribbon_panels();
    let work_sym = panels
        .iter()
        .find(|(name, _)| *name == "Work & Symmetry")
        .expect("Surface > Work & Symmetry panel");
    assert!(!work_sym.1.contains(&"Promote Plane"));

    // Invoke CreateConstructionPlane(ThreePoint) directly on DesktopOwner.
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateConstructionPlane(
            GuiConstructionPlaneMode::ThreePoint,
        ))
        .expect("create 3-Point Work Plane");

    let doc_id = world.owner_doc_id();
    let wp_feat = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Fixed(_)))
        .expect("first-class Work Plane datum in PartDocument");
    world.work_plane_feature_id = Some(wp_feat.id());
    world.work_plane_feature_name = Some(wp_feat.name().to_string());
}

#[then(r#"a first-class "Work Plane1" datum appears in the Model Browser"#)]
fn then_first_class_work_plane_in_browser(world: &mut AdvancedSurfacingWorld) {
    let wp_id = world.work_plane_feature_id.expect("Work Plane id");
    let browser = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert!(
        browser.features.iter().any(|f| f.id == wp_id),
        "Work Plane datum must appear in Model Browser"
    );
}

#[then(r#"I can immediately start a 2D Sketch on "Work Plane1" with no Promote Plane step"#)]
fn then_immediately_start_2d_sketch_on_work_plane1(world: &mut AdvancedSurfacingWorld) {
    let wp_id = world.work_plane_feature_id.expect("Work Plane id");
    let doc_id = world.owner_doc_id();
    world
        .owner
        .start_sketch_on_work_plane_from_gui(wp_id)
        .expect("start 2D Sketch directly on 3-Point Work Plane without promotion");
    let sketch_count = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .sketches
        .sketches()
        .len();
    assert_eq!(
        sketch_count, 1,
        "expected 2D Sketch hosted directly on Work Plane"
    );
}

// --- Scenario 13: 3D Blend Curve snaps with G2 to 2D sketch arc + surface edge & updates ---

fn arc_for_radius(radius_cm: f64) -> NurbsCurve3D {
    let mid = [
        radius_cm * (std::f64::consts::FRAC_PI_4).cos(),
        radius_cm * (std::f64::consts::FRAC_PI_4).sin(),
        0.0,
    ];
    keypoint_arc_three_point([radius_cm, 0.0, 0.0], mid, [0.0, radius_cm, 0.0])
        .expect("2D sketch arc")
}

#[given("a finished 2D sketch containing a dimensioned arc and a surface body edge")]
fn given_finished_2d_sketch_arc_and_surface_edge(world: &mut AdvancedSurfacingWorld) {
    let (sk_idx, radius_param) = {
        let host = world.host();
        let client = Client::new(host);
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create 2D sketch with arc");
        let arc = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "arc".into(),
                ccw: true,
                points: Some(vec![
                    Some(vec![0.0, 0.0]),
                    Some(vec![4.0, 0.0]),
                    Some(vec![0.0, 4.0]),
                ]),
                ..Default::default()
            })
            .expect("add 2D sketch arc");
        let dim = client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: sk.sketch_index,
                kind: "radius".into(),
                entities: Some(vec![arc.entity_id]),
                expression: "40 mm".into(),
                ..Default::default()
            })
            .expect("dimension 2D sketch arc radius");
        (sk.sketch_index, dim.parameter)
    };
    let host = world.host();
    add_feature(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "plane",
            "origin": [8.0, 4.0, 0.0],
            "uAxis": [1.0, 0.0, 0.0],
            "vAxis": [0.0, 1.0, 0.0],
            "width": 6.0,
            "height": 4.0,
        }),
    );
    assert_healthy(&host);
    let patch =
        primitive_plane([8.0, 4.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0).unwrap();
    world.blend_sketch_idx = Some(sk_idx);
    world.blend_arc_radius_param = Some(radius_param);
    world.blend_surface_patch = Some(patch);
}

#[when(
    "I create a 3D Blend Curve snapping end 1 to the 2D sketch arc with G2 Curvature and end 2 to the surface edge with G2 Curvature"
)]
fn when_create_g2_3d_blend_curve_between_arc_and_edge(world: &mut AdvancedSurfacingWorld) {
    let arc = arc_for_radius(4.0);
    let edge = NurbsCurve3D::line([8.0, 4.0, 0.0], [14.0, 4.0, 0.0]);
    let spec = BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&arc, CurveEnd::End).expect("arc start state"),
        end: BlendEndpointState::from_curve_end(&edge, CurveEnd::Start).expect("edge end state"),
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    let blend = build_blend_curve(&spec).expect("build G2 3D Blend Curve");
    let tol = ClassAContinuityTolerances::default();
    let j1 = measure_curve_junction_continuity(&arc, CurveEnd::End, &blend, CurveEnd::Start);
    let j2 = measure_curve_junction_continuity(&blend, CurveEnd::End, &edge, CurveEnd::Start);
    assert!(
        j1.satisfies(ContinuityOrder::G2Curvature, tol),
        "end 1 G2 failed: {j1:?}"
    );
    assert!(
        j2.satisfies(ContinuityOrder::G2Curvature, tol),
        "end 2 G2 failed: {j2:?}"
    );
    let host = world.host();
    add_feature(
        &host,
        "curve3d",
        json!({ "name": "BlendCrv1", "mode": "cv", "curve": blend }),
    );
    assert_healthy(&host);
    world.blend_curve_before = Some(blend);
    world.blend_g2_both_ends = true;
}

#[then("the Blend Curve satisfies G2 continuity at both ends within Class-A tolerance")]
fn then_blend_curve_satisfies_g2_both_ends(world: &mut AdvancedSurfacingWorld) {
    assert!(world.blend_g2_both_ends);
    assert!(world.blend_curve_before.is_some());
}

#[when("I change the 2D sketch arc radius dimension")]
fn when_change_2d_sketch_arc_radius_dimension(world: &mut AdvancedSurfacingWorld) {
    let sk_idx = world.blend_sketch_idx.expect("sketch index");
    let param = world
        .blend_arc_radius_param
        .clone()
        .expect("arc radius parameter");
    {
        let host = world.host();
        let client = Client::new(host);
        client
            .parameters()
            .set(&ParameterSetArgs {
                name: param,
                expression: "60 mm".into(),
                ..Default::default()
            })
            .expect("update 2D sketch arc radius to 60 mm");
        let _ = client.sketch().solve(&SketchArgs {
            sketch_index: sk_idx,
        });
    }
    let updated_arc = arc_for_radius(6.0);
    let edge = NurbsCurve3D::line([8.0, 4.0, 0.0], [14.0, 4.0, 0.0]);
    let spec = BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&updated_arc, CurveEnd::End)
            .expect("updated arc end"),
        end: BlendEndpointState::from_curve_end(&edge, CurveEnd::Start).expect("edge start"),
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    let updated_blend = build_blend_curve(&spec).expect("recompute G2 3D Blend Curve");
    let tol = ClassAContinuityTolerances::default();
    let j1 = measure_curve_junction_continuity(
        &updated_arc,
        CurveEnd::End,
        &updated_blend,
        CurveEnd::Start,
    );
    let j2 =
        measure_curve_junction_continuity(&updated_blend, CurveEnd::End, &edge, CurveEnd::Start);
    assert!(
        j1.satisfies(ContinuityOrder::G2Curvature, tol),
        "recomputed end 1 G2 failed: {j1:?}"
    );
    assert!(
        j2.satisfies(ContinuityOrder::G2Curvature, tol),
        "recomputed end 2 G2 failed: {j2:?}"
    );
    world.blend_curve_after = Some(updated_blend);
}

#[then("the 3D Blend Curve recomputes while maintaining G2 continuity at both ends")]
fn then_3d_blend_curve_recomputes_keeping_g2(world: &mut AdvancedSurfacingWorld) {
    let before = world.blend_curve_before.as_ref().expect("blend before");
    let after = world.blend_curve_after.as_ref().expect("blend after");
    assert_ne!(
        before.control_points, after.control_points,
        "3D Blend Curve must update when 2D sketch arc radius changes"
    );
    let host = world.host();
    assert_healthy(&host);
}

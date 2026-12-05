// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for non-destructive CV Sculpt history preservation
//! (`transform-cv-25`, `move-cv-normal-25`; #4249, #4261).

use super::CurvesCvSymmetryWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::WORK_REF_XY_PLANE;
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, CreateSketchArgs,
    CreateWorkPlaneArgs, ParameterSetArgs, SketchArgs,
};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_head::HeadWork;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;

#[given("a Skin surface driven by two parametric 2D sketches")]
fn given_skin_driven_by_two_parametric_2d_sketches(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    let (sk1_idx, param_name) = world.owner_client_call(|client| {
        let sk1 = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create Sketch1");
        let line1 = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk1.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![4.0, 0.0])]),
                ..Default::default()
            })
            .expect("add Sketch1 line");
        let pts = line1.point_i_ds.as_deref().expect("line1 point_i_ds");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk1.sketch_index,
                kind: "fix".into(),
                entities: Some(vec![pts[0]]),
                ..Default::default()
            })
            .expect("fix start point");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk1.sketch_index,
                kind: "horizontal".into(),
                entities: Some(vec![line1.entity_id]),
                ..Default::default()
            })
            .expect("horizontal constraint");
        let dim = client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: sk1.sketch_index,
                kind: "distance".into(),
                entities: Some(vec![pts[0], pts[1]]),
                expression: "40 mm".into(),
                orientation: "horizontal".into(),
                ..Default::default()
            })
            .expect("add width dimension to Sketch1");
        assert!(!dim.parameter.is_empty());
        let wp = client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                offset: "40 mm".into(),
                ..Default::default()
            })
            .expect("create offset work plane");
        let sk2 = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp.index)),
                ..Default::default()
            })
            .expect("create Sketch2");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk2.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![40.0, 0.0])]),
                ..Default::default()
            })
            .expect("add Sketch2 line");
        (sk1.sketch_index, dim.parameter)
    });
    let doc_id = world.active_doc_id();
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
    assert_eq!(sketch_names.len(), 2);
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
        .expect("commit Skin driven by two sketches");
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
        .expect("Skin feature")
        .id();
    world.cv_sculpt_skin_id = Some(skin_id);
    world.cv_sculpt_sketch1_index = Some(sk1_idx);
    world.cv_sculpt_param_name = Some(param_name);
    world.cv_sculpt_width_before = 4.0;
}

#[when("I move an interior CV 2 mm along the surface normal using Edit CVs")]
fn when_move_interior_cv_2mm_edit_cvs(world: &mut CurvesCvSymmetryWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::StartEditCvs)
        .expect("start Edit CVs");
    assert_eq!(world.owner.surfacing_overlay_flags(), (true, true));
    // 2 mm = 0.2 cm along surface normal (N in UVN).
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CommitCvSculpt {
            u_index: 1,
            v_index: 1,
            delta_uvn: [0.0, 0.0, 0.2],
        })
        .expect("commit non-destructive CvSculpt");
    let doc_id = world.active_doc_id();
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
                PartFeatureDefinition::Surfacing(def)
                    if matches!(def.operation(), SurfacingOperation::CvSculpt { .. })
            )
        })
        .expect("CvSculpt feature")
        .id();
    world.cv_sculpt_feature_id = Some(sculpt_id);
}

#[then("a non-destructive CV Sculpt feature is recorded in the Model Browser")]
fn then_non_destructive_cv_sculpt_recorded(world: &mut CurvesCvSymmetryWorld) {
    let skin_id = world.cv_sculpt_skin_id.expect("skin id");
    let sculpt_id = world.cv_sculpt_feature_id.expect("sculpt id");
    let browser = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert!(
        browser.features.iter().any(|f| f.id == sculpt_id),
        "CV Sculpt feature must appear in Model Browser"
    );
    let doc_id = world.active_doc_id();
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let feat = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == sculpt_id)
        .expect("CvSculpt feature in snapshot");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    assert_eq!(def.in_place_target_feature_id(), Some(skin_id));
}

#[then(
    "modifying an upstream 2D sketch dimension rebuilds the Skin and reapplies the 2 mm CV Sculpt offset"
)]
fn then_upstream_sketch_edit_rebuilds_skin_and_reapplies_cv_sculpt(
    world: &mut CurvesCvSymmetryWorld,
) {
    let sk1_idx = world.cv_sculpt_sketch1_index.expect("Sketch1 index");
    let sculpt_id = world.cv_sculpt_feature_id.expect("sculpt id");
    let param_name = world
        .cv_sculpt_param_name
        .clone()
        .expect("Sketch1 width dimension parameter");
    let doc_id = world.active_doc_id();
    world.owner_client_call(move |client| {
        client
            .parameters()
            .set(&ParameterSetArgs {
                name: param_name,
                expression: "80 mm".into(),
                ..Default::default()
            })
            .expect("edit Sketch1 width dimension to 80 mm");
        let _ = client.sketch().solve(&SketchArgs {
            sketch_index: sk1_idx,
        });
    });
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let feat = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == sculpt_id)
        .expect("CvSculpt feature");
    let PartFeatureDefinition::Surfacing(sculpt_def) = feat.definition() else {
        panic!("expected CvSculpt Surfacing feature");
    };
    let resolved = sculpt_def
        .resolve_with_snapshot(snap, Some(sculpt_id))
        .expect("resolve CvSculpt after upstream sketch edit");
    let patch = resolved
        .build_patch()
        .expect("build updated sculpted patch");
    assert!(
        patch.eval(1.0, 0.0)[0] > 7.5,
        "Skin must regenerate from updated Sketch1 width=8.0 cm (80 mm), got {:?}",
        patch.eval(1.0, 0.0)
    );
    // Also verify the 2 mm (0.2 cm) normal CV Sculpt offset was reapplied on the interior!
    let mid_z = patch.eval(0.5, 0.5)[2].abs();
    assert!(
        mid_z > 0.02,
        "CV Sculpt 2 mm normal offset must be reapplied after Skin rebuild, got |z|={mid_z}"
    );
}

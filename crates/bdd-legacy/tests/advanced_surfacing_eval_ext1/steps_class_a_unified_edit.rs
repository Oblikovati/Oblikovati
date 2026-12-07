// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Unified Surfacing Edit Feature & CV Sculpt scenarios
//! in `common-class-a-surface-tool.feature` (-25 and -26; Refs #4248, #4253, #4255, #4261).

use super::EvalExt1World;
use super::steps_class_a_unified::{active_doc_id, create_two_skin_sketches};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;

// --- Scenario 25: Edit Feature re-entry & Cancel ---

#[given("a committed Class-A surface feature in the Model Browser")]
fn given_committed_class_a_feature_in_browser(world: &mut EvalExt1World) {
    let _ = create_two_skin_sketches(world);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSkin)
        .expect("start Skin");
    for key in ["sketch:Sketch1", "sketch:Sketch2"] {
        world
            .owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()),
            )
            .expect("pick sketch");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingParamExpression {
                key: "crown".into(),
                expression: "1.0 cm".into(),
            },
        )
        .expect("set crown expression");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .expect("commit Skin");

    let doc = active_doc_id(world);
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let feat = session
        .snapshot()
        .work_geometry
        .features()
        .first()
        .expect("committed feature");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    world.unified.committed_feature_id = Some(feat.id());
    world.unified.committed_def_snapshot = Some((**def).clone());
}

#[when("I double-click the feature row or choose Edit Feature from its context menu")]
fn when_choose_edit_feature(world: &mut EvalExt1World) {
    let fid = world
        .unified
        .committed_feature_id
        .expect("committed feature id");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::EditSurfacingFeature(fid))
        .expect("reopen surfacing feature for edit");
}

#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
fn then_properties_panel_reopens_seeded(world: &mut EvalExt1World) {
    let fid = world
        .unified
        .committed_feature_id
        .expect("committed feature id");
    let state = world.owner.gui_command_state().expect("gui command state");
    assert_eq!(
        state.advanced_surfacing.active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin)
    );
    assert_eq!(
        state.advanced_surfacing.active_tool_editing_feature,
        Some(fid)
    );
    assert_eq!(state.advanced_surfacing.active_tool_picked_labels.len(), 2);
    assert_eq!(
        state
            .advanced_surfacing
            .active_tool_param_expressions
            .get("crown")
            .map(String::as_str),
        Some("1.0 cm")
    );
}

#[then("clicking Cancel restores the prior committed state unchanged")]
fn then_cancel_restores_prior_state(world: &mut EvalExt1World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "crown".into(),
            value: 9.0,
        })
        .expect("modify crown in edit session");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CancelSurfacingTool)
        .expect("cancel edit session");
    assert_eq!(world.owner.active_surfacing_tool(), None);

    let doc = active_doc_id(world);
    let fid = world
        .unified
        .committed_feature_id
        .expect("committed feature id");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let feat = session
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == fid)
        .expect("committed feature still present");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    assert_eq!(
        Some(&**def),
        world.unified.committed_def_snapshot.as_ref(),
        "Cancel must leave prior committed surfacing feature unchanged"
    );
}

// --- Scenario 26: Direct Edit CVs -> non-destructive CV Sculpt ---

#[given("a procedural surface feature driven by upstream curves")]
fn given_procedural_surface_driven_by_curves(world: &mut EvalExt1World) {
    let sk1 = create_two_skin_sketches(world);
    world.unified.driving_sketch_id = Some(sk1);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSkin)
        .expect("start Skin");
    for key in ["sketch:Sketch1", "sketch:Sketch2"] {
        world
            .owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()),
            )
            .expect("pick curve");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .expect("commit procedural Skin");
    let doc = active_doc_id(world);
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    world.unified.committed_feature_id = Some(session.snapshot().work_geometry.features()[0].id());
}

#[when("I pull an interior CV 1.5 mm along the surface normal using Edit CVs")]
fn when_pull_interior_cv_normal(world: &mut EvalExt1World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::StartEditCvs)
        .expect("start Edit CVs");
    assert_eq!(world.owner.surfacing_overlay_flags(), (true, true));
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CommitCvSculpt {
            u_index: 1,
            v_index: 1,
            delta_uvn: [0.0, 0.0, 0.15],
        })
        .expect("commit non-destructive CV Sculpt");
}

#[then(
    "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity"
)]
fn then_cv_sculpt_appended_preserving_associativity(world: &mut EvalExt1World) {
    let doc = active_doc_id(world);
    let skin_id = world
        .unified
        .committed_feature_id
        .expect("base skin feature id");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let features = session.snapshot().work_geometry.features();
    assert_eq!(
        features.len(),
        2,
        "expected Skin + CvSculpt in Model Browser"
    );
    let PartFeatureDefinition::Surfacing(def) = features[1].definition() else {
        panic!("expected CvSculpt Surfacing feature");
    };
    assert!(matches!(
        def.operation(),
        SurfacingOperation::CvSculpt { .. }
    ));
    assert_eq!(def.in_place_target_feature_id(), Some(skin_id));
    world.unified.cv_sculpt_feature_id = Some(features[1].id());
}

#[when("I modify an upstream driving curve")]
fn when_modify_upstream_driving_curve(world: &mut EvalExt1World) {
    let doc = active_doc_id(world);
    let sk1 = world.unified.driving_sketch_id.expect("driving sketch id");
    let skin_id = world
        .unified
        .committed_feature_id
        .expect("base skin feature id");
    let sculpt_id = world
        .unified
        .cv_sculpt_feature_id
        .expect("cv sculpt feature id");

    let mut snap = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .clone();
    let mut geom = snap.sketches.get(sk1).expect("Sketch1").geometry().clone();
    let pts: Vec<_> = geom.points().iter().map(|p| (p.id, p.position)).collect();
    for (pid, cur) in pts {
        geom.set_position(pid, [cur[0], cur[1] + 2.0])
            .expect("move driving sketch point");
    }
    snap.sketches
        .replace_geometry(sk1, geom)
        .expect("replace Sketch1 geometry");

    let features = snap.work_geometry.features();
    let PartFeatureDefinition::Surfacing(skin_def) = features[0].definition() else {
        panic!("expected Skin feature");
    };
    let PartFeatureDefinition::Surfacing(sculpt_def) = features[1].definition() else {
        panic!("expected CvSculpt feature");
    };
    let rebuilt_skin = skin_def
        .resolve_with_snapshot(&snap, Some(skin_id))
        .expect("rebuilt Skin")
        .build_patch()
        .expect("rebuilt Skin patch");
    let rebuilt_sculpt = sculpt_def
        .resolve_with_snapshot(&snap, Some(sculpt_id))
        .expect("rebuilt CvSculpt")
        .build_patch()
        .expect("rebuilt CvSculpt patch");
    world.patches = vec![rebuilt_skin, rebuilt_sculpt];
}

#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
fn then_procedural_rebuilds_and_cv_sculpt_reapplies(world: &mut EvalExt1World) {
    assert_eq!(world.patches.len(), 2);
    let base = &world.patches[0];
    let sculpted = &world.patches[1];
    assert!(
        base.eval(0.0, 0.0)[1] > 1.5 && sculpted.eval(0.0, 0.0)[1] > 1.5,
        "both base Skin and CV Sculpt must follow the moved upstream driving curve"
    );
    let base_mid = base.eval(0.5, 0.5);
    let sculpt_mid = sculpted.eval(0.5, 0.5);
    let delta = ((sculpt_mid[0] - base_mid[0]).powi(2)
        + (sculpt_mid[1] - base_mid[1]).powi(2)
        + (sculpt_mid[2] - base_mid[2]).powi(2))
    .sqrt();
    assert!(
        delta > 0.01,
        "CV Sculpt must reapply the local normal offset on top of the rebuilt base surface (delta={delta})"
    );
}

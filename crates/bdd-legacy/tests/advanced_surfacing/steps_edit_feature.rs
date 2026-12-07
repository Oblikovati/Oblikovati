// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenario 10 of `advanced-surfacing/integration.feature`
//! (Model Browser Edit Feature in-place reopening and downstream recomputation).

use super::AdvancedSurfacingWorld;
use super::owner_harness::add_dimensioned_line_sketch_on_owner;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::primary_surfaces::SkinCrownMode;

#[given(r#"a committed Skin feature "Skin1" and a committed 3D CV Curve "Crv1""#)]
fn given_committed_skin1_and_crv1(world: &mut AdvancedSurfacingWorld) {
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
            .expect("pick section");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit Skin1");

    // Commit a 3D CV Curve via live viewport clicks.
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateCvCurve)
        .expect("start CvCurve");
    for pt in [[0.0, 0.0], [2.0, 1.0], [4.0, 1.0], [6.0, 0.0]] {
        let placed = world
            .owner
            .click_model_with_modifiers(
                doc_id,
                [[pt[0], pt[1], 10.0], [0.0, 0.0, -1.0]],
                None,
                false,
            )
            .expect("place CV");
        assert!(placed);
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit Crv1");

    let browser = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    let skin_id = browser
        .features
        .iter()
        .find(|f| f.kind == "Skin" || f.name.starts_with("Skin"))
        .expect("Skin1 in Model Browser")
        .id;
    let curve_id = browser
        .features
        .iter()
        .rev()
        .find(|f| f.id != skin_id && browser.surfacing_edits.contains(&f.id))
        .expect("Crv1 in Model Browser")
        .id;
    assert!(browser.surfacing_edits.contains(&skin_id));
    assert!(browser.surfacing_edits.contains(&curve_id));
    world.edit_skin_id = Some(skin_id);
    world.edit_curve_id = Some(curve_id);

    // Add a downstream dependent Extend feature referencing Skin1.
    let skin_name = browser
        .features
        .iter()
        .find(|f| f.id == skin_id)
        .unwrap()
        .name
        .clone();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateExtendSurface)
        .expect("start dependent Extend");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(format!(
            "surface:{skin_name}"
        )))
        .expect("pick Skin1 for dependent Extend");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit dependent Extend");
    let dep_id = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .last()
        .expect("dependent feature")
        .id();
    world.edit_dependent_id = Some(dep_id);
}

#[when(
    r#"I double-click "Skin1" or choose Edit Feature from its context menu in the Model Browser"#
)]
fn when_edit_skin1_in_model_browser(world: &mut AdvancedSurfacingWorld) {
    let skin_id = world.edit_skin_id.expect("Skin1 id");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::EditSurfacingFeature(skin_id))
        .expect("Edit Feature on Skin1");
}

#[then(
    r#"the dockable Properties panel reopens seeded with "Skin1"'s stored section selections and Class-A options"#
)]
fn then_properties_panel_reopens_seeded_with_skin1(world: &mut AdvancedSurfacingWorld) {
    let skin_id = world.edit_skin_id.expect("Skin1 id");
    let state = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .advanced_surfacing;
    assert_eq!(
        state.active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin)
    );
    assert_eq!(state.active_tool_editing_feature, Some(skin_id));
    assert_eq!(
        state.active_tool_picked_labels.len(),
        2,
        "reopened Skin1 must preserve its 2 stored section selections"
    );
}

#[when("I change Crown Mode or Continuity and click OK")]
fn when_change_crown_mode_and_click_ok(world: &mut AdvancedSurfacingWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "crown".into(),
            value: 1.25,
        })
        .expect("update Skin1 crown height");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit in-place Skin1 edit");
}

#[then(r#""Skin1" and its downstream dependent features recompute in place"#)]
fn then_skin1_and_dependents_recompute_in_place(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let skin_id = world.edit_skin_id.expect("Skin1 id");
    let dep_id = world.edit_dependent_id.expect("dependent id");
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    // Ensure Skin1 was updated IN PLACE (same FeatureId, no duplicate Skin added).
    let skin_count = snap
        .work_geometry
        .features()
        .iter()
        .filter(|f| {
            matches!(
                f.definition(),
                PartFeatureDefinition::Surfacing(d) if matches!(d.operation(), SurfacingOperation::Skin { .. })
            )
        })
        .count();
    assert_eq!(skin_count, 1, "Edit Feature must update Skin1 in place");

    let skin_rec = snap.work_geometry.get(skin_id).expect("Skin1 record");
    let PartFeatureDefinition::Surfacing(skin_def) = skin_rec.definition() else {
        panic!("expected Skin1 Surfacing feature");
    };
    let SurfacingOperation::Skin { options, .. } = skin_def.operation() else {
        panic!("expected Skin operation");
    };
    assert!(
        matches!(
            options.as_ref().map(|o| o.crown),
            Some(SkinCrownMode::Proportional(v) | SkinCrownMode::Absolute(v)) if (v - 1.25).abs() < 1e-6
        ),
        "expected updated Skin1 crown of 1.25, got {:?}",
        options.as_ref().map(|o| o.crown)
    );

    // Downstream Extend feature referencing Skin1 resolves cleanly against updated Skin1.
    let dep_rec = snap.work_geometry.get(dep_id).expect("dependent record");
    let PartFeatureDefinition::Surfacing(dep_def) = dep_rec.definition() else {
        panic!("expected Surfacing dependent feature");
    };
    let resolved_dep = dep_def
        .resolve_with_snapshot(snap, Some(dep_id))
        .expect("downstream dependent feature must recompute cleanly");
    assert!(
        resolved_dep.build_patch().is_ok(),
        "recomputed downstream feature must produce valid NURBS patch"
    );
}

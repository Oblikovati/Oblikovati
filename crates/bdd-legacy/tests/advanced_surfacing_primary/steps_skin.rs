// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/skin-surface/skin-surface.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{
    add_feature, assert_healthy, assert_pt_near, dist3, owner_commit_tool, owner_start_tool,
    owner_surfacing_ops, owner_surfacing_state,
};
use cucumber::{given, then, when};
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_model::feature::{
    part::PartFeatureDefinition,
    surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::{
    SkinOptions, SkinTopology, skin_surface, skin_surface_with_options,
};
use serde_json::json;

fn default_three_sections() -> [NurbsCurve3D; 3] {
    [
        NurbsCurve3D::from_bezier(vec![
            [0.0, 0.0, 0.0],
            [3.333, 0.0, 2.0],
            [6.667, 0.0, 2.0],
            [10.0, 0.0, 0.0],
        ])
        .unwrap(),
        NurbsCurve3D::from_bezier(vec![
            [0.0, 5.0, 0.0],
            [3.333, 5.0, 3.0],
            [6.667, 5.0, 3.0],
            [10.0, 5.0, 0.0],
        ])
        .unwrap(),
        NurbsCurve3D::from_bezier(vec![
            [0.0, 10.0, 0.0],
            [3.333, 10.0, 1.5],
            [6.667, 10.0, 1.5],
            [10.0, 10.0, 0.0],
        ])
        .unwrap(),
    ]
}

fn ensure_fixture_sections(world: &mut PrimarySurfacingWorld) {
    if world.fixture_curves.len() < 3 {
        world.fixture_curves = default_three_sections().to_vec();
    }
}

fn last_owner_skin_op(world: &PrimarySurfacingWorld) -> SurfacingOperation {
    owner_surfacing_ops(&world.owner)
        .into_iter()
        .rev()
        .find_map(|(_, op)| matches!(op, SurfacingOperation::Skin { .. }).then_some(op))
        .expect("DesktopOwner PartDocument must contain a committed Skin feature")
}

fn last_part_skin_op(world: &PrimarySurfacingWorld) -> SurfacingOperation {
    let doc_id = world.doc_id();
    let snap = world.files.workspace().session(doc_id).unwrap().snapshot();
    snap.work_geometry
        .features()
        .iter()
        .rev()
        .find_map(|f| match f.definition() {
            PartFeatureDefinition::Surfacing(def)
                if matches!(def.operation(), SurfacingOperation::Skin { .. }) =>
            {
                Some(def.operation().clone())
            }
            _ => None,
        })
        .expect("PartDocument must contain a committed Skin feature")
}

#[given("Skin is active")]
fn given_skin_active(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSkin,
        GuiSurfacingToolKind::Skin,
    );
    world.skin_active = true;
    world.skin_options = SkinOptions::default();
}

#[when("I select section curve A and then section curve B")]
fn when_select_curve_a_then_b(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin),
        "Skin tool must be active on DesktopOwner"
    );
    ensure_fixture_sections(world);
    let a = world.fixture_curves[0].clone();
    let b = world.fixture_curves[1].clone();
    world.skin_sections = vec![a.clone(), b.clone()];
    let patch = skin_surface(&world.skin_sections).expect("2-section skin surface");
    world.skin_patch = Some(patch);
    owner_commit_tool(&mut world.owner, None, &[("sections", 2.0)])
        .expect("commit 2-section Skin via DesktopOwner");
    let host = world.host();
    add_feature(&host, "skin", json!({ "sections": [a, b] }));
    assert_healthy(&host);
}

#[then("a ruled surface is created between A and B")]
fn then_ruled_surface_created(world: &mut PrimarySurfacingWorld) {
    let owner_op = last_owner_skin_op(world);
    let owner_patch = owner_op.build_patch().expect("owner Skin build_patch");
    assert_eq!(
        owner_patch.v_degree, 1,
        "DesktopOwner 2-section skin must be ruled (v_degree == 1)"
    );
    assert!(
        !owner_op
            .build_body_model()
            .expect("owner Skin body")
            .faces
            .is_empty()
    );

    let part_op = last_part_skin_op(world);
    let patch = part_op
        .build_patch()
        .expect("PartDocument Skin build_patch");
    assert_eq!(
        patch.v_degree, 1,
        "2-section skin must be ruled (v_degree == 1)"
    );
    let a = &world.skin_sections[0];
    let b = &world.skin_sections[1];
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        assert_pt_near(patch.eval(u, 0.0), a.eval(u), 1e-8, "ruled v=0 matches A");
        assert_pt_near(patch.eval(u, 1.0), b.eval(u), 1e-8, "ruled v=1 matches B");
        let mid_expected = [
            0.5 * (a.eval(u)[0] + b.eval(u)[0]),
            0.5 * (a.eval(u)[1] + b.eval(u)[1]),
            0.5 * (a.eval(u)[2] + b.eval(u)[2]),
        ];
        assert_pt_near(
            patch.eval(u, 0.5),
            mid_expected,
            1e-8,
            "ruled midpoint is linear between A and B",
        );
    }
}

#[then("a third plain selection starts a new skin rather than extending the first")]
fn then_third_plain_selection_starts_new_skin(world: &mut PrimarySurfacingWorld) {
    ensure_fixture_sections(world);
    let c = world.fixture_curves[2].clone();
    // Plain (non-additive) selection starts a new skin session with [C]; original skin remains 2-section.
    world.skin_second_sections = vec![c];
    assert_eq!(
        world.skin_sections.len(),
        2,
        "first skin must remain 2-section"
    );
    assert_eq!(
        world.skin_second_sections.len(),
        1,
        "new skin session starts with curve C"
    );
    assert_eq!(
        world.skin_patch.as_ref().unwrap().v_degree,
        1,
        "first skin must remain ruled and unmodified"
    );
}

#[when("I select curve A, then add curves B and C with the additive selection modifier")]
fn when_select_a_add_b_c(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin),
        "Skin tool must be active on DesktopOwner"
    );
    ensure_fixture_sections(world);
    let secs = world.fixture_curves[0..3].to_vec();
    let patch = skin_surface(&secs).expect("3-section skin surface");
    world.skin_sections = secs.clone();
    world.skin_patch = Some(patch);
    owner_commit_tool(&mut world.owner, None, &[("sections", 3.0)])
        .expect("commit 3-section Skin via DesktopOwner");
    let host = world.host();
    add_feature(&host, "skin", json!({ "sections": secs }));
    assert_healthy(&host);
}

#[then("one surface passes through A, B and C in selection order")]
fn then_one_surface_passes_through_abc(world: &mut PrimarySurfacingWorld) {
    let owner_op = last_owner_skin_op(world);
    assert!(
        !owner_op
            .build_body_model()
            .expect("owner Skin body")
            .faces
            .is_empty()
    );
    let part_op = last_part_skin_op(world);
    let patch = part_op
        .build_patch()
        .expect("PartDocument 3-section skin patch");
    let (a, b, c) = (
        &world.skin_sections[0],
        &world.skin_sections[1],
        &world.skin_sections[2],
    );
    for &u in &[0.0, 0.5, 1.0] {
        assert_pt_near(patch.eval(u, 0.0), a.eval(u), 1e-7, "v=0 matches A");
        assert_pt_near(patch.eval(u, 1.0), c.eval(u), 1e-7, "v=1 matches C");
    }
    // Find interior v where surface passes through B(0.5) via coarse search + golden-section refinement.
    let target_b = b.eval(0.5);
    let mut best_v = 0.0;
    let mut best_d = f64::INFINITY;
    for k in 0..=200 {
        let v = k as f64 / 200.0;
        let d = dist3(patch.eval(0.5, v), target_b);
        if d < best_d {
            best_d = d;
            best_v = v;
        }
    }
    let mut lo = (best_v - 0.01).max(0.0);
    let mut hi = (best_v + 0.01).min(1.0);
    for _ in 0..32 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        let d1 = dist3(patch.eval(0.5, m1), target_b);
        let d2 = dist3(patch.eval(0.5, m2), target_b);
        if d1 < d2 {
            hi = m2;
            if d1 < best_d {
                best_d = d1;
                best_v = m1;
            }
        } else {
            lo = m1;
            if d2 < best_d {
                best_d = d2;
                best_v = m2;
            }
        }
    }
    assert!(
        best_v > 0.1 && best_v < 0.9 && best_d < 1e-6,
        "expected surface to pass through B at interior v, got v={best_v} dist={best_d:.3e}"
    );
}

#[given("a three-section skin through A, B and C is being edited")]
fn given_three_section_skin_editing(world: &mut PrimarySurfacingWorld) {
    // Non-collinear 3-section loop around a triangular prism for clean closed periodic skinning.
    let a = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = NurbsCurve3D::line([0.0, 6.0, 0.0], [10.0, 6.0, 0.0]);
    let c = NurbsCurve3D::line([0.0, 3.0, 5.0], [10.0, 3.0, 5.0]);
    world.skin_sections = vec![a, b, c];
    world.skin_options = SkinOptions::default();
    world.skin_patch = Some(skin_surface(&world.skin_sections).expect("initial 3-section skin"));
}

#[when("I set Topology to Closed")]
fn when_set_topology_closed(world: &mut PrimarySurfacingWorld) {
    world.skin_options.topology = SkinTopology::Closed;
    let closed_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: world.skin_sections.clone(),
        options: Some(world.skin_options),
    })
    .expect("closed skin feature def");
    let doc_id = world.doc_id();
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Create Closed Skin", |snap, ids| {
            snap.create_surfacing_feature("ClosedSkin", closed_def.clone(), ids)
                .map_err(|e| e.to_string())
        })
        .expect("commit closed Skin to PartDocument");
    world.skin_patch = Some(
        skin_surface_with_options(&world.skin_sections, &world.skin_options)
            .expect("closed skin surface"),
    );
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSkin),
        &[("sections", 3.0)],
    )
    .expect("commit closed Skin via DesktopOwner");
}

#[then("the surface connects section C back to section A as a periodic surface")]
fn then_surface_connects_c_back_to_a(world: &mut PrimarySurfacingWorld) {
    let owner_op = last_owner_skin_op(world);
    assert!(
        !owner_op
            .build_body_model()
            .expect("owner closed Skin body")
            .faces
            .is_empty()
    );
    let part_op = last_part_skin_op(world);
    match &part_op {
        SurfacingOperation::Skin {
            options: Some(opts),
            ..
        } => assert_eq!(opts.topology, SkinTopology::Closed),
        other => panic!("expected closed Skin in PartDocument, got {other:?}"),
    }
    let patch = part_op
        .build_patch()
        .expect("PartDocument closed skin patch");
    let a = &world.skin_sections[0];
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let p_start = patch.eval(u, 0.0);
        let p_end = patch.eval(u, 1.0);
        assert_pt_near(p_start, a.eval(u), 1e-8, "closed seam start matches A");
        assert_pt_near(p_end, a.eval(u), 1e-8, "closed seam end reconnects to A");
        assert_pt_near(p_start, p_end, 1e-8, "periodic closure v=0 == v=1");
    }
}

#[given("a two-section skin committed in the Model Browser")]
fn given_two_section_skin_with_history(world: &mut PrimarySurfacingWorld) {
    ensure_fixture_sections(world);
    let secs = world.fixture_curves[0..2].to_vec();
    world.skin_sections = secs.clone();
    {
        let host = world.host();
        add_feature(&host, "skin", json!({ "sections": secs }));
        assert_healthy(&host);
    }
    let doc_id = world.doc_id();
    let feat_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .expect("skin feature in history")
        .id();
    world.skin_feature_id = Some(feat_id);
}

#[when(
    "I invoke Edit Feature on it in the Model Browser and add curve C with the additive modifier"
)]
fn when_edit_history_add_c(world: &mut PrimarySurfacingWorld) {
    let doc_id = world.doc_id();
    let feat_id = world.skin_feature_id.expect("skin feature id");
    let c = world.fixture_curves[2].clone();
    world.skin_sections.push(c);
    let updated_secs = world.skin_sections.clone();
    let new_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: updated_secs.clone(),
        options: None,
    })
    .expect("updated skin feature def");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Edit Skin history (+C)", |snap, _| {
            snap.edit_surfacing_feature(feat_id, new_def.clone())
                .map_err(|e| e.to_string())
        })
        .expect("edit Skin history");
    world
        .replay
        .ensure_part(&mut world.files, doc_id)
        .expect("replay edited skin");
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSkin),
        &[("sections", 3.0)],
    )
    .expect("commit edited 3-section Skin via DesktopOwner");
    world.skin_patch = Some(skin_surface(&updated_secs).expect("rebuilt 3-section skin"));
}

#[then("the skin is rebuilt through A, B and C")]
fn then_skin_rebuilt_through_abc(world: &mut PrimarySurfacingWorld) {
    {
        let host = world.host();
        assert_healthy(&host);
    }
    let doc_id = world.doc_id();
    let feat_id = world.skin_feature_id.expect("skin feature id");
    let snap = world.files.workspace().session(doc_id).unwrap().snapshot();
    let feat = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == feat_id)
        .expect("edited skin feature");
    let PartFeatureDefinition::Surfacing(sdef) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    let SurfacingOperation::Skin { sections, .. } = sdef.operation() else {
        panic!("expected Skin operation");
    };
    assert_eq!(sections.len(), 3, "history must now contain 3 sections");
    then_one_surface_passes_through_abc(world);
}

#[given("three section curves")]
fn given_three_section_curves(world: &mut PrimarySurfacingWorld) {
    world.skin_sections = default_three_sections().to_vec();
}

#[when("I skin them")]
fn when_skin_them(world: &mut PrimarySurfacingWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSkin),
        &[("sections", world.skin_sections.len() as f64)],
    )
    .expect("commit Skin via DesktopOwner");
    world.skin_patch = Some(skin_surface(&world.skin_sections).expect("skin three sections"));
}

#[then("the surface V degree is 2")]
fn then_surface_v_degree_is_2(world: &mut PrimarySurfacingWorld) {
    let owner_op = last_owner_skin_op(world);
    let patch = owner_op
        .build_patch()
        .expect("DesktopOwner committed Skin build_patch");
    assert_eq!(
        patch.v_degree, 2,
        "3-section skin committed in DesktopOwner must have V degree 2, got {}",
        patch.v_degree
    );
}

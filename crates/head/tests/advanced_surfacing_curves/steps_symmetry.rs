// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `symmetric-modeling.feature`
//! (M49 Step 9A; #4249, #4261).

use super::{ActiveCurveModal, CurvesCvSymmetryWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiSurfacePrimitiveKind, GuiSymmetryPlanePreset,
    SymmetricModelingOptionsWindow,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::ContinuityOrder;
use oblikovati_model::surfacing::cv_edit::{CvMoveMode, move_surface_cv};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::symmetry::{
    SurfaceBoundaryEdge, SymmetryPlane, enforce_symmetry_plane_continuity,
};
use oblikovati_model::vec3;

fn pole_at(body: &BrepBodyModel, u: usize, v: usize) -> [f64; 3] {
    let surf = body.faces[0].surface.bspline.as_ref().expect("bspline");
    let pv = surf.poles_v as usize;
    let p = surf.poles[u * pv + v];
    [p.x, p.y, p.z]
}

fn symmetric_spanning_patch() -> NurbsSurfacePatch {
    // 4x5 bicubic patch spanning y in [-6, +6] cm, symmetric across world XZ (y = 0).
    let ys = [-6.0, -3.0, 0.0, 3.0, 6.0];
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let x = iu as f64 * 3.0;
        let row: Vec<[f64; 3]> = ys.iter().map(|&y| [x, y, 1.5 - 0.03 * y * y]).collect();
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid symmetric spanning patch")
}

fn half_patch_with_centerline() -> NurbsSurfacePatch {
    // 4x4 bicubic patch with VMin (v = 0) lying exactly on the XZ symmetry plane (y = 0).
    let ys = [0.0, 2.0, 4.0, 6.0];
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let x = iu as f64 * 3.0;
        let row: Vec<[f64; 3]> = ys.iter().map(|&y| [x, y, 1.0 - 0.02 * y * y]).collect();
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid half patch with centerline")
}

#[given("a surface that spans the symmetry plane")]
fn given_surface_spans_symmetry_plane(world: &mut CurvesCvSymmetryWorld) {
    world.sym_plane = SymmetryPlane::world_xz();
    world.sym_body_before = Some(symmetric_spanning_patch().to_brep_body_model());
    world.sym_body_after = None;
}

#[when("I enable symmetric modelling on it and move a CV on one side by 5 mm")]
fn when_enable_symmetry_and_move_cv_5mm(world: &mut CurvesCvSymmetryWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("set XZ symmetry plane");
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable symmetric modeling");
    }
    assert!(world.owner.surfacing_symmetry().enabled);
    let plane = world.owner.surfacing_symmetry().plane.clone();
    let before = world.sym_body_before.as_ref().expect("spanning surface");
    // Move CV (1, 3) on +Y side by 5 mm (0.5 cm = ||[0.0, 0.3, 0.4]||).
    let delta = [0.0, 0.3, 0.4];
    let mirrored_delta = plane.mirror_vector(delta);
    let edited =
        move_surface_cv(before, 0, 1, 3, CvMoveMode::Xyz, delta, None).expect("move primary CV");
    let mirrored = move_surface_cv(&edited, 0, 1, 1, CvMoveMode::Xyz, mirrored_delta, None)
        .expect("move mirrored CV");
    world.sym_plane = plane;
    world.sym_edited_cv = Some((1, 3));
    world.sym_mirrored_cv = Some((1, 1));
    world.sym_move_delta_cm = delta;
    world.sym_body_after = Some(mirrored);
}

#[then("the mirrored CV on the other side moves by the mirrored 5 mm")]
fn then_mirrored_cv_moves_mirrored_5mm(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world.surfacing_state().symmetry_active,
        "DesktopOwner GUI state must report symmetry_active"
    );
    let before = world.sym_body_before.as_ref().expect("before");
    let after = world.sym_body_after.as_ref().expect("after");
    let (eu, ev) = world.sym_edited_cv.expect("edited CV");
    let (mu, mv) = world.sym_mirrored_cv.expect("mirrored CV");
    let actual_mirror_delta = vec3::sub(pole_at(after, mu, mv), pole_at(before, mu, mv));
    let expected_mirror_delta = world.sym_plane.mirror_vector(world.sym_move_delta_cm);
    assert!(
        (vec3::norm(actual_mirror_delta) - 0.5).abs() < 1e-9,
        "mirrored CV moved {:.6} cm, expected 0.5 cm (5 mm)",
        vec3::norm(actual_mirror_delta)
    );
    assert!(
        vec3::dist(actual_mirror_delta, expected_mirror_delta) < 1e-9,
        "mirrored delta {actual_mirror_delta:?} != expected {expected_mirror_delta:?}"
    );
    // Verify the edited CV and its counterpart remain exact mirror reflections across the plane.
    let edited_pos = pole_at(after, eu, ev);
    let mirrored_pos = pole_at(after, mu, mv);
    assert!(
        vec3::dist(world.sym_plane.mirror_point(edited_pos), mirrored_pos) < 1e-9,
        "surface symmetry broken across plane"
    );
}

#[when("I start Symmetric Modeling from the ribbon")]
fn when_locate_symmetric_modeling_palette(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("configure XZ symmetry plane");
    world.active_modal = Some(ActiveCurveModal::SymmetricModeling(
        SymmetricModelingOptionsWindow::open_default(),
    ));
}

#[given("a symmetric surface with CVs on the symmetry plane")]
fn given_symmetric_surface_with_centerline_cvs(world: &mut CurvesCvSymmetryWorld) {
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable symmetric modeling");
    }
    world.sym_plane = world.owner.surfacing_symmetry().plane.clone();
    world.sym_body_before = Some(half_patch_with_centerline().to_brep_body_model());
    world.sym_body_after = None;
    world.sym_centerline_cv = Some((1, 0));
}

#[when("I drag a centre-line CV away from the plane")]
fn when_drag_centerline_cv_away_from_plane(world: &mut CurvesCvSymmetryWorld) {
    let before = world.sym_body_before.as_ref().expect("centerline surface");
    let (u, v) = world.sym_centerline_cv.expect("centerline CV");
    // Drag includes both in-plane (dx=0.4, dz=0.3) and off-plane (dy=0.8) motion.
    let raw_drag = [0.4, 0.8, 0.3];
    let moved = move_surface_cv(before, 0, u, v, CvMoveMode::Xyz, raw_drag, None).expect("drag CV");
    let constrained = enforce_symmetry_plane_continuity(
        &moved,
        0,
        SurfaceBoundaryEdge::VMin,
        &world.sym_plane,
        ContinuityOrder::G0Position,
    )
    .expect("enforce centerline symmetry plane constraint");
    world.sym_move_delta_cm = raw_drag;
    world.sym_body_after = Some(constrained);
}

#[then("it moves only within the plane")]
fn then_centerline_cv_moves_only_within_plane(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world.surfacing_state().symmetry_active,
        "DesktopOwner GUI state must report symmetry_active"
    );
    let before = world.sym_body_before.as_ref().expect("before");
    let after = world.sym_body_after.as_ref().expect("after");
    let (u, v) = world.sym_centerline_cv.expect("centerline CV");
    let p_before = pole_at(before, u, v);
    let p_after = pole_at(after, u, v);
    let dist_from_plane = world.sym_plane.signed_distance(p_after).abs();
    assert!(
        dist_from_plane < 1e-9,
        "centerline CV left symmetry plane by {dist_from_plane:.3e} cm"
    );
    // In-plane components (X and Z on XZ plane) must match the drag displacement.
    let delta = vec3::sub(p_after, p_before);
    assert!((delta[0] - world.sym_move_delta_cm[0]).abs() < 1e-9);
    assert!(delta[1].abs() < 1e-9);
    assert!((delta[2] - world.sym_move_delta_cm[2]).abs() < 1e-9);
}

// --- Realize Mirror creates an undoable associative Mirror feature (symmetric-modeling-21) ---

#[given("a half-body surface with Symmetric Modeling enabled across the XZ Origin Plane")]
fn given_half_body_with_symmetry_xz(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .expect("stage plane");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .expect("commit half-body surface");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("set XZ symmetry plane");
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable Symmetric Modeling");
    }
    assert!(world.owner.surfacing_symmetry().enabled);
}

#[when("I invoke Realize Mirror")]
fn when_invoke_realize_mirror(world: &mut CurvesCvSymmetryWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
        .expect("Realize Mirror across XZ Plane");
}

#[then("an associative Mirror feature is committed in the Model Browser")]
fn then_associative_mirror_committed_in_browser(world: &mut CurvesCvSymmetryWorld) {
    let doc_id = world.active_doc_id();
    let features = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features();
    assert_eq!(features.len(), 2, "expected base surface + Mirror feature");
    let PartFeatureDefinition::Mirror(mirror) = features[1].definition() else {
        panic!("expected associative PartFeatureDefinition::Mirror");
    };
    assert_eq!(mirror.recipe().normal, [0.0, 1.0, 0.0]);
    let browser = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert_eq!(browser.features.len(), 2);
}

#[then("Undo cleanly removes the realized Mirror feature")]
fn then_undo_cleanly_removes_realized_mirror(world: &mut CurvesCvSymmetryWorld) {
    let doc_id = world.active_doc_id();
    // Jump transaction cursor back by 1 (undoing the Realize Mirror transaction).
    let tx_pos = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .histories
        .iter()
        .find(|h| h.document == doc_id)
        .map(|h| h.position)
        .expect("history position");
    assert!(tx_pos >= 1, "expected undoable transaction cursor");
    world
        .owner
        .jump_history_from_gui(doc_id, tx_pos - 1)
        .expect("undo Realize Mirror");
    let features = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features();
    assert_eq!(
        features.len(),
        1,
        "Undo must cleanly remove the realized Mirror feature"
    );
}

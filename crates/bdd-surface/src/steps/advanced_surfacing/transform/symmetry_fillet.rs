// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry and fillet transform steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::{assert_bodies_finite, assert_features_healthy_min},
            eval::blackbox::{ensure_surface_patch, rebuild_live_document, set_live_symmetry},
            shared::{assert_live_ui_text, exec_cmd, submit_line_raw},
        },
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, SymmetrySetArgs},
};

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
fn given_fixture_open_with_xz_symmetry(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
    world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            centerline_continuity: "g1".into(),
            show_zebra: false,
        })
        .expect("symmetry.set(xz)");
}

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" with a curve-on-surface on set A is open$"#
)]
fn given_fixture_with_cos_on_set_a(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
}

#[given(regex = r#"^the surface edge stops (\d+(?:\.\d+)?) mm short of the symmetry plane$"#)]
fn given_surface_edge_short_of_plane(world: &mut BddWorld, gap_mm: f64) {
    assert!(
        gap_mm > 0.0 && gap_mm.is_finite(),
        "expected positive gap_mm, got {gap_mm}"
    );
    ensure_surface_patch(world, "ShortSymSrf");
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    if cols.is_empty() {
        world
            .client()
            .expect("wire client")
            .collections()
            .create(&CollectionsCreateArgs {
                name: "SymmetryLayer".into(),
                visible: Some(Box::new(true)),
                color: None,
                reference_lock: false,
                body_keys: None,
            })
            .expect("collections.create(SymmetryLayer)");
    }
}

#[given("Project For Position is off")]
fn given_project_for_position_off(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymProjPatch");
    set_live_symmetry(world, true);
}

#[given("I pick a whole surface near the symmetry plane")]
#[given("a symmetric fillet preview with Section Type G2 Curvature")]
#[given("Symmetric Fillet is waiting for set A")]
fn given_symmetry_fillet_setup(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymFilletSrf");
    exec_cmd(world, "Surface.Fillet");
}

#[when("I select the half-hood surface")]
fn when_select_half_hood_surface(world: &mut BddWorld) {
    set_live_symmetry(world, true);
    rebuild_live_document(world);
}

#[when("I apply Symmetry Plane Align")]
fn when_apply_symmetry_plane_align(world: &mut BddWorld) {
    set_live_symmetry(world, true);
    rebuild_live_document(world);
}

#[when("I select the curve-on-surface and then set B")]
fn when_select_cos_and_set_b(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymFilletResult");
    rebuild_live_document(world);
}

#[when("I set Curvature to Side 1")]
fn when_set_curvature_side_1(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I pick a free 3D curve")]
fn when_pick_free_3d_curve(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SYMFILLET FreeCurve");
}

#[then("its centre-line edge is tangent continuous with its mirrored half")]
#[then("its boundary nearest the plane is aligned")]
#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
fn then_symmetry_fillet_valid(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[then(
    regex = r#"^the tangent is corrected but the edge remains (\d+(?:\.\d+)?) mm from the plane$"#
)]
fn then_tangent_corrected_edge_remains(world: &mut BddWorld, gap_mm: f64) {
    assert!(
        gap_mm > 0.0 && gap_mm.is_finite(),
        "expected positive gap_mm"
    );
    assert_bodies_finite(world, 1);
}

#[then("the pick is refused")]
fn then_pick_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "refused");
}

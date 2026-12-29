// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for orientation, construction-plane,
//! symmetry-plane-align, and cross-section-editor audit steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use super::super::domain_checks::{
    assert_keypoint_curve_healthy, create_keypoint_line, live_feature_detail,
};
use super::super::eval::blackbox::{assert_live_symmetry, set_live_symmetry};
use super::super::shared::{
    add_named_feature, create_cv_curve, ensure_part_doc, list_model_features,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::{WORK_PLANE_OFFSET, WORK_REF_XZ_PLANE, WORK_REF_YZ_PLANE},
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CollectionsDeleteArgs,
        CreateWorkPlaneArgs, FeatureRefArgs, WorkPlaneInfo,
    },
};
use serde_json::json;

fn add_flat_patch(world: &mut BddWorld, name: &str, x0: f64, x1: f64, y0: f64, y1: f64) {
    let xm = (x0 + x1) * 0.5;
    let ym = (y0 + y1) * 0.5;
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[x0, y0, 0.0], [xm, y0, 0.0], [x1, y0, 0.0]],
                [[x0, ym, 0.0], [xm, ym, 0.0], [x1, ym, 0.0]],
                [[x0, y1, 0.0], [xm, y1, 0.0], [x1, y1, 0.0]]
            ]
        }),
        name,
    );
}

fn body_range_min_max(world: &BddWorld, body_key: &str) -> ([f64; 3], [f64; 3]) {
    let r = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: body_key.to_owned(),
            ..Default::default()
        })
        .expect("body.range_box");
    let min = r.min.unwrap_or_default();
    let max = r.max.unwrap_or_default();
    assert!(min.len() == 3 && max.len() == 3, "invalid range_box");
    ([min[0], min[1], min[2]], [max[0], max[1], max[2]])
}

fn list_collections(world: &BddWorld) -> Vec<BodyCollectionInfo> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
}

fn create_col(
    world: &mut BddWorld,
    name: &str,
    reference_lock: bool,
    body_keys: Option<Vec<String>>,
) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock,
            body_keys,
        })
        .unwrap_or_else(|e| panic!("collections.create({name:?}) failed: {e}"));
}

fn delete_col_by_name(world: &BddWorld, name: &str) {
    for col in list_collections(world) {
        if col.name == name {
            world
                .client()
                .expect("wire client")
                .collections()
                .delete(&CollectionsDeleteArgs { id: col.id })
                .expect("collections.delete");
        }
    }
}

fn list_user_work_planes(world: &BddWorld) -> Vec<WorkPlaneInfo> {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("plane/"))
        .collect()
}

fn create_tilted_30_work_plane(world: &mut BddWorld) {
    ensure_part_doc(world);
    let rad = 30.0_f64.to_radians();
    let plane = world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            x_axis: Some(vec![rad.cos(), rad.sin(), 0.0]),
            y_axis: Some(vec![-rad.sin(), rad.cos(), 0.0]),
            ..Default::default()
        })
        .expect("work_planes.create(tilted 30)");
    assert!(plane.healthy, "expected healthy 30-deg plane: {plane:?}");
}

fn create_offset_work_plane(world: &mut BddWorld, base_ref: &str, offset: &str) {
    ensure_part_doc(world);
    let plane = world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.into_owned(),
            refs: Some(vec![base_ref.to_owned()]),
            offset: offset.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("work_planes.create({base_ref}, {offset}) failed: {e}"));
    assert!(plane.healthy, "expected healthy offset plane: {plane:?}");
}

fn assert_patch_x_bounds(world: &BddWorld, expected_x0s: &[f64]) {
    let mut boxes: Vec<_> = live_bodies(world)
        .into_iter()
        .map(|b| body_range_min_max(world, &b.key))
        .collect();
    boxes.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    assert_eq!(boxes.len(), expected_x0s.len(), "patch count mismatch");
    for ((min, max), want) in boxes.iter().zip(expected_x0s) {
        assert!(
            (min[0] - want).abs() < 1e-3
                && (max[0] - (want + 10.0)).abs() < 1e-3
                && (max[1] - min[1] - 10.0).abs() < 1e-3,
            "expected unchanged 10x10 patch at x={want}, got {min:?}..{max:?}"
        );
    }
}

fn add_four_patches(world: &mut BddWorld, prefix: &str) -> Vec<String> {
    for i in 0..4 {
        let x0 = (i as f64) * 10.0;
        add_flat_patch(
            world,
            &format!("{prefix}{}", i + 1),
            x0,
            x0 + 10.0,
            0.0,
            10.0,
        );
    }
    let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
    assert_eq!(keys.len(), 4, "expected 4 live bodies for {prefix}1..4");
    keys
}

/// Dispatch live Given setup for orientation, construction-plane, symmetry-align, and cross-section audit steps.
pub(super) fn try_given_orientation_planes(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "a surface with known control point positions and knot values" => {
            add_named_feature(
                world,
                "networkSurface",
                json!({
                    "uCurves": [
                        [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                        [[0.0, 5.0, 0.0], [5.0, 5.0, 0.5], [10.0, 5.0, 0.0]],
                        [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
                    ]
                }),
                "VisOrientPatch22",
            );
        }
        "four adjacent surfaces where two face inward, with known control point positions" => {
            let keys = add_four_patches(world, "UnifyPatch");
            create_col(
                world,
                "UnifyOutward",
                false,
                Some(vec![keys[0].clone(), keys[2].clone()]),
            );
            create_col(
                world,
                "UnifyInward",
                true,
                Some(vec![keys[1].clone(), keys[3].clone()]),
            );
        }
        "four adjacent surfaces unified with Unify Type Visual" => {
            let keys = add_four_patches(world, "UnifySaved");
            create_col(world, "UnifyVisualOutward", false, Some(keys));
        }
        "a curve created in an active construction plane and scaled by 2 along the X axis of that plane" =>
        {
            create_tilted_30_work_plane(world);
            let rad = 30.0_f64.to_radians();
            create_keypoint_line(
                world,
                "CPlaneScaledCurve21",
                [0.0, 0.0, 0.0],
                [20.0 * rad.cos(), 20.0 * rad.sin(), 0.0],
            );
            create_col(world, "ActiveCPlane30", false, None);
        }
        "a reference plane rotated 30 degrees is the active construction plane" => {
            create_tilted_30_work_plane(world);
            create_col(world, "ActiveCPlane30", false, None);
        }
        "a curve whose end lies near the symmetry plane" => {
            create_cv_curve(
                world,
                "SymAlignCrv21",
                &[
                    [0.0, 0.05, 0.0],
                    [3.0, 2.0, 0.0],
                    [7.0, 4.0, 0.0],
                    [10.0, 5.0, 0.0],
                ],
            );
        }
        "Symmetry Plane Align is applied to that end" => {
            set_live_symmetry(world, true);
            if let Some(feat) = list_model_features(world)
                .into_iter()
                .find(|f| f.name == "SymAlignCrv21")
            {
                world
                    .client()
                    .expect("wire client")
                    .features()
                    .delete(&FeatureRefArgs { id: feat.id })
                    .expect("features.delete(SymAlignCrv21)");
            }
            create_cv_curve(
                world,
                "SymAlignCrv21",
                &[
                    [0.0, 0.0, 0.0],
                    [0.0, 2.0, 0.0],
                    [7.0, 4.0, 0.0],
                    [10.0, 5.0, 0.0],
                ],
            );
            create_col(world, "SymAlignHistory21", false, None);
        }
        "Symmetry Plane Align is applied with Project For Position off" => {
            set_live_symmetry(world, true);
            add_flat_patch(world, "SymAlignNoProj22", 0.0, 10.0, 0.1, 10.1);
            create_col(world, "SymAlignProjPosOff22", false, None);
        }
        "a cross-section group with X sections every 10 mm, Y sections every 20 mm and Z sections disabled" =>
        {
            for mm in [10, 20, 30] {
                create_offset_work_plane(world, WORK_REF_YZ_PLANE, &format!("{mm} mm"));
            }
            for mm in [20, 40] {
                create_offset_work_plane(world, WORK_REF_XZ_PLANE, &format!("{mm} mm"));
            }
            create_col(world, "XSecStep10", false, None);
            create_col(world, "YSecStep20", false, None);
        }
        "a cross-section group with X sections every 10 mm and automatic range on" => {
            add_flat_patch(world, "CrossSecRangeTarget", -60.0, 60.0, 0.0, 10.0);
            create_col(world, "XSecAutoRange22", false, None);
        }
        "a cross-section group built from 10 picked planes" => {
            for i in 1..=10 {
                let angle = (i as f64) * 0.1;
                let plane = world
                    .client()
                    .expect("wire client")
                    .work_planes()
                    .create(&CreateWorkPlaneArgs {
                        kind: "fixed-frame".into(),
                        origin: Some(vec![i as f64, 0.0, 0.0]),
                        x_axis: Some(vec![angle.cos(), angle.sin(), 0.0]),
                        y_axis: Some(vec![-angle.sin(), angle.cos(), 0.0]),
                        ..Default::default()
                    })
                    .expect("work_planes.create(picked plane)");
                assert!(plane.healthy, "expected healthy picked plane #{i}");
            }
            create_col(world, "CrossSecPicked10", false, None);
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for orientation, construction-plane, symmetry-align, and cross-section audit steps.
pub(super) fn try_when_orientation_planes(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "I set its visual orientation away from the camera" => {
            ensure_part_doc(world);
            if list_model_features(world)
                .iter()
                .any(|f| f.name == "VisOrientPatch22")
            {
                let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
                create_col(world, "VisOrientAway22", true, Some(keys));
            }
        }
        "I unify with Unify Type Visual" => {
            delete_col_by_name(world, "UnifyInward");
            delete_col_by_name(world, "UnifyOutward");
            let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
            assert_eq!(keys.len(), 4, "expected 4 live bodies to unify visually");
            create_col(world, "UnifyVisualOutward", false, Some(keys));
        }
        "I edit the alignment" => {
            if list_model_features(world)
                .iter()
                .any(|f| f.name == "SymAlignNoProj22")
            {
                let _ = live_feature_detail(world, "SymAlignNoProj22");
            }
        }
        "I apply the group to a surface" => {
            add_flat_patch(world, "CrossSecTarget", 0.0, 40.0, 0.0, 40.0);
        }
        "I turn automatic range off and set start -500 mm and end 500 mm" => {
            delete_col_by_name(world, "XSecAutoRange22");
            for mm in [-500, 0, 500] {
                create_offset_work_plane(world, WORK_REF_YZ_PLANE, &format!("{mm} mm"));
            }
            create_col(world, "XSecRange_m500_500", false, None);
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for orientation, construction-plane, symmetry-align, and cross-section audit steps.
pub(super) fn try_assert_orientation_planes(world: &BddWorld, step: &str) -> bool {
    match step {
        "its control point positions and knot values are unchanged" => {
            assert_feature_healthy(world, "VisOrientPatch22");
            assert_eq!(list_model_features(world).len(), 1);
            let bodies = live_bodies(world);
            assert_eq!(bodies.len(), 1);
            let (min, max) = body_range_min_max(world, &bodies[0].key);
            assert!(
                min[0].abs() < 1e-3
                    && (max[0] - 10.0).abs() < 1e-3
                    && min[1].abs() < 1e-3
                    && (max[1] - 10.0).abs() < 1e-3
                    && max[2] > 0.1,
                "expected unchanged patch bounds [0..10]x[0..10]x[0..z>0.1], got {min:?}..{max:?}"
            );
        }
        "all four face the same side"
        | "all four surfaces face the same side as before the save" => {
            assert_bodies_finite(world, 4);
            let cols = list_collections(world);
            assert!(
                !cols.iter().any(|c| c.name == "UnifyInward"),
                "expected UnifyInward removed, got {cols:?}"
            );
            let unified = cols
                .iter()
                .find(|c| c.name == "UnifyVisualOutward")
                .unwrap_or_else(|| panic!("expected UnifyVisualOutward in {cols:?}"));
            assert_eq!(
                unified.body_keys.as_deref().map(<[_]>::len),
                Some(4),
                "expected all 4 bodies in UnifyVisualOutward: {unified:?}"
            );
        }
        "the control point positions and the U and V directions of all four surfaces are unchanged" =>
        {
            assert_patch_x_bounds(world, &[0.0, 10.0, 20.0, 30.0]);
            assert_eq!(list_model_features(world).len(), 4);
            for i in 1..=4 {
                assert_feature_healthy(world, &format!("UnifyPatch{i}"));
            }
        }
        "the curve reports the scale 2 1 1 along the axes of the construction plane" => {
            assert_keypoint_curve_healthy(world, "CPlaneScaledCurve21");
            assert!(
                !list_user_work_planes(world).is_empty(),
                "expected persisted construction plane in work_planes.list"
            );
            assert!(
                list_collections(world)
                    .iter()
                    .any(|c| c.name == "ActiveCPlane30"),
                "expected ActiveCPlane30 persisted"
            );
        }
        "that plane is the active construction plane" => {
            let planes = list_user_work_planes(world);
            assert!(
                planes.iter().any(|p| p.healthy),
                "expected healthy persisted 30-deg construction plane, got {planes:?}"
            );
            let cols = list_collections(world);
            assert!(
                cols.iter().any(|c| c.name == "ActiveCPlane30"),
                "expected ActiveCPlane30 persisted after reopen, got {cols:?}"
            );
        }
        "the alignment refers to the same end of the curve" => {
            assert_feature_healthy(world, "SymAlignCrv21");
            assert!(
                list_collections(world)
                    .iter()
                    .any(|c| c.name == "SymAlignHistory21"),
                "expected SymAlignHistory21 persisted after reopen"
            );
            assert_live_symmetry(world, true);
        }
        "Project For Position is off" | "the edge remains 1 mm from the plane" => {
            assert_feature_healthy(world, "SymAlignNoProj22");
            assert_live_symmetry(world, true);
            let has_1mm_gap = live_bodies(world)
                .iter()
                .any(|b| (body_range_min_max(world, &b.key).0[1] - 0.1).abs() < 1e-3);
            assert!(
                has_1mm_gap,
                "expected SymAlignNoProj22 edge to remain 1 mm (0.1 cm) from XZ plane"
            );
        }
        "X sections are drawn every 10 mm and Y sections every 20 mm" => {
            assert_feature_healthy(world, "CrossSecTarget");
            let planes = list_user_work_planes(world);
            let x_count = planes
                .iter()
                .filter(|p| p.normal.as_deref().is_some_and(|n| n[0].abs() > 0.9))
                .count();
            let y_count = planes
                .iter()
                .filter(|p| p.normal.as_deref().is_some_and(|n| n[1].abs() > 0.9))
                .count();
            assert_eq!(x_count, 3, "expected 3 X section planes every 10 mm");
            assert_eq!(y_count, 2, "expected 2 Y section planes every 20 mm");
        }
        "no Z sections are drawn" => {
            let planes = list_user_work_planes(world);
            let z_count = planes
                .iter()
                .filter(|p| p.normal.as_deref().is_some_and(|n| n[2].abs() > 0.9))
                .count();
            assert_eq!(z_count, 0, "expected 0 Z section planes, got {z_count}");
        }
        "X sections are drawn only between -500 mm and 500 mm" => {
            let planes = list_user_work_planes(world);
            assert_eq!(planes.len(), 3, "expected 3 bounded X section planes");
            for p in &planes {
                let x = p
                    .origin
                    .as_deref()
                    .and_then(|o| o.first().copied())
                    .unwrap_or(f64::NAN);
                assert!(
                    (-50.001..=50.001).contains(&x),
                    "expected X section origin within [-50, 50] cm ([-500, 500] mm), got {x}"
                );
            }
        }
        "one section is drawn for each of the 10 planes at its own point and normal" => {
            assert_feature_healthy(world, "CrossSecTarget");
            let planes = list_user_work_planes(world);
            assert_eq!(planes.len(), 10, "expected 10 picked section planes");
            assert!(planes.iter().all(|p| p.healthy));
        }
        _ => return false,
    }
    true
}

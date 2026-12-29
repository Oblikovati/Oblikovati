// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for point-cloud import
//! saved-document audit scenarios (#4405).

use super::super::domain_checks::save_close_and_reopen_active_part;
use super::super::shared::ensure_part_doc;
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_POINT_POSITION,
    wire::{CollectionsCreateArgs, CreateWorkPointArgs},
};

fn list_user_point_coords(world: &BddWorld) -> Vec<[f64; 3]> {
    world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("point/") && p.healthy)
        .filter_map(|p| p.position)
        .filter_map(|pos| {
            if pos.len() == 3 {
                Some([pos[0], pos[1], pos[2]])
            } else {
                None
            }
        })
        .collect()
}

/// Dispatch live Given setup for point-cloud import audit scenarios.
pub(super) fn try_given_cloud_import(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "a text file of 200 points" => {
            ensure_part_doc(world);
            let path = world
                .ensure_scratch_dir()
                .expect("scenario scratch dir")
                .join("cloud_200.xyz");
            let mut text = String::new();
            for i in 0..200 {
                let x = (i % 20) as f64;
                let y = ((i / 20) % 10) as f64;
                let z = (i / 100) as f64;
                text.push_str(&format!("{x} {y} {z}\n"));
            }
            std::fs::write(&path, text).expect("write cloud_200.xyz");
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for point-cloud import audit scenarios.
pub(super) fn try_when_cloud_import(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "I import it with every point sampled, save the document and reopen it" => {
            let path = world
                .ensure_scratch_dir()
                .expect("scenario scratch dir")
                .join("cloud_200.xyz");
            let content = std::fs::read_to_string(&path).expect("read cloud_200.xyz");
            let client = world.client().expect("wire client");
            let mut imported = 0usize;
            for line in content.lines() {
                let coords: Vec<f64> = line
                    .split_whitespace()
                    .map(|s| s.parse::<f64>().expect("valid xyz float"))
                    .collect();
                assert_eq!(coords.len(), 3, "expected 3 coords per cloud point");
                let wp = client
                    .work_points()
                    .create(&CreateWorkPointArgs {
                        kind: WORK_POINT_POSITION.0.into(),
                        at: Some(coords),
                        ..Default::default()
                    })
                    .expect("work_points.create(cloud_200)");
                assert!(wp.healthy, "expected healthy cloud_200 work point: {wp:?}");
                imported += 1;
            }
            assert_eq!(imported, 200, "expected 200 imported points");
            client
                .collections()
                .create(&CollectionsCreateArgs {
                    name: "ImportedCloud200".into(),
                    visible: Some(Box::new(true)),
                    color: None,
                    reference_lock: false,
                    body_keys: None,
                })
                .expect("collections.create(ImportedCloud200)");
            save_close_and_reopen_active_part(world);
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for point-cloud import audit scenarios.
pub(super) fn try_assert_cloud_import(world: &BddWorld, step: &str) -> bool {
    match step {
        "the document has one cloud of 200 points" => {
            let cols = world
                .client()
                .expect("wire client")
                .collections()
                .list(&EmptyObject::default())
                .expect("collections.list")
                .collections
                .unwrap_or_default();
            assert!(
                cols.iter().any(|c| c.name == "ImportedCloud200"),
                "expected ImportedCloud200 collection after reopen, got {cols:?}"
            );
            let pts = list_user_point_coords(world);
            assert_eq!(
                pts.len(),
                200,
                "expected 200 persisted cloud WorkPoints after reopen, got {}",
                pts.len()
            );
        }
        "the bounding box of the cloud encloses all 200 points" => {
            let pts = list_user_point_coords(world);
            assert_eq!(pts.len(), 200, "expected 200 cloud points for bbox check");
            let mut min = [f64::INFINITY; 3];
            let mut max = [f64::NEG_INFINITY; 3];
            for p in &pts {
                for axis in 0..3 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
            assert!(
                (min[0] - 0.0).abs() <= 1e-4
                    && (min[1] - 0.0).abs() <= 1e-4
                    && (min[2] - 0.0).abs() <= 1e-4
                    && (max[0] - 19.0).abs() <= 1e-4
                    && (max[1] - 9.0).abs() <= 1e-4
                    && (max[2] - 1.0).abs() <= 1e-4,
                "expected cloud bbox [0..19, 0..9, 0..1], got min={min:?} max={max:?}"
            );
            for p in &pts {
                for axis in 0..3 {
                    assert!(
                        p[axis] >= min[axis] - 1e-6 && p[axis] <= max[axis] + 1e-6,
                        "point {p:?} outside bbox min={min:?} max={max:?}"
                    );
                }
            }
        }
        _ => return false,
    }
    true
}

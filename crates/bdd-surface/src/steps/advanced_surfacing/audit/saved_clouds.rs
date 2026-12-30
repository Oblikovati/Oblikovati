// SPDX-License-Identifier: GPL-2.0-only
//! A point cloud from a text file, which must stay in the document without that file (#4405).

use super::super::{
    domain_checks::save_close_and_reopen_active_part, geometry_probe::Point3,
    shared::ensure_part_doc,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::Point,
    wire::{AttachPointCloudArgs, NearestPointArgs},
};
use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

const CLOUD: &str = "ScanCloud";
const POINT_COUNT: usize = 200;
/// Largest distance in cm between a point of the file and a point of the cloud.
const POINT_CM: f64 = 1e-6;

/// Point `index` of the file in mm: 10 rows of 20 points with an uneven height.
fn file_point(index: usize) -> Point3 {
    let height = (index * 7 % 11) as f64;
    [(index % 20) as f64, (index / 20) as f64, height]
}

/// Attach the points `places` in cm to the open part as the point cloud `name`.
///
/// # Example
/// `attach_cloud(world, "SparseCloud", &[[0.0; 3], [8.0, 0.0, 0.0]]);`
pub(crate) fn attach_cloud(world: &mut BddWorld, name: &str, places: &[Point3]) {
    ensure_part_doc(world);
    let line = |place: &Point3| place.map(|value| (value * 10.0).to_string()).join(" ");
    let lines: Vec<String> = places.iter().map(line).collect();
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(format!("{name}.xyz"));
    std::fs::write(&path, lines.join("\n")).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
    attach_file(world, name, &path);
}

fn attach_file(world: &BddWorld, name: &str, path: &Path) {
    let args = AttachPointCloudArgs {
        name: name.into(),
        full_file_name: path.to_string_lossy().into_owned(),
    };
    let client = world.client().expect("wire client");
    let cloud = client.point_clouds().attach(&args);
    cloud.unwrap_or_else(|e| panic!("pointClouds.attach({args:?}): {e}"));
}

fn cloud_file(world: &mut BddWorld) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join("scan.xyz")
}

#[given("a text file of 200 points")]
fn given_point_file(world: &mut BddWorld) {
    let mut text = String::new();
    for [x, y, z] in (0..POINT_COUNT).map(file_point) {
        writeln!(text, "{x} {y} {z}").expect("write to a string");
    }
    let path = cloud_file(world);
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
}

/// The reopen has no source file, thus the points can come only from the document.
#[when("I import it with every point sampled, save the document and reopen it")]
fn when_import_save_and_reopen(world: &mut BddWorld) {
    ensure_part_doc(world);
    let path = cloud_file(world);
    attach_file(world, CLOUD, &path);
    std::fs::remove_file(&path).unwrap_or_else(|e| panic!("remove {path:?}: {e}"));
    save_close_and_reopen_active_part(world);
}

#[then("the document has one cloud of 200 points")]
fn then_one_cloud(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let clouds = client
        .point_clouds()
        .list(&EmptyObject::default())
        .expect("pointClouds.list");
    let clouds = clouds.point_clouds.unwrap_or_default();
    let counts: Vec<i64> = clouds.iter().map(|c| c.total_point_count).collect();
    assert_eq!(counts, [POINT_COUNT as i64], "points of each cloud");
}

/// Each point of the file is a point of the cloud, thus the box of the cloud has all of them.
#[then("the bounding box of the cloud encloses all 200 points")]
fn then_cloud_has_each_point(world: &mut BddWorld) {
    let distances = (0..POINT_COUNT).map(|index| distance_to_cloud(world, file_point(index)));
    let worst = distances.fold(0.0, f64::max);
    assert!(
        worst <= POINT_CM,
        "a point of the file is {worst} cm from the cloud"
    );
}

/// Distance in cm from a point of the file in mm to the cloud.
fn distance_to_cloud(world: &BddWorld, at: Point3) -> f64 {
    let [x, y, z] = at.map(|value| value / 10.0);
    let args = NearestPointArgs {
        cloud: CLOUD.into(),
        point: Point { x, y, z },
    };
    let client = world.client().expect("wire client");
    let hit = client.point_clouds().nearest_point(&args);
    let hit = hit.unwrap_or_else(|e| panic!("pointClouds.nearestPoint({args:?}): {e}"));
    assert!(hit.found, "expected a point of the cloud near {at:?} mm");
    hit.distance
}

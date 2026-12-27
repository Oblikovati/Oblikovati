// SPDX-License-Identifier: GPL-2.0-only
//! Save the scans in the document: the settings in the section `pointClouds`, and the content of
//! each scan file once in `resources`.

use super::{
    cloud::{Crop, PointCloud, Scan},
    collection::PointClouds,
    samples::{Samples, decode},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::types::PointCloudDisplayMode;
use oblikovati_foundation::{DocumentResource, ResourceContents};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeMap;

const SECTION: &str = "pointClouds";
const RESOURCES: &str = "resources";
const RESOURCE_KIND: &str = "PointCloudScan";

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredCloud {
    name: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    resource_id: String,
    visible: bool,
    #[serde(default)]
    display_mode: String,
    scale: f64,
    transform: [f64; 16],
    #[serde(default)]
    max_points: usize,
    #[serde(default)]
    crops: Vec<StoredCrop>,
}

#[derive(Deserialize, Serialize)]
struct StoredCrop {
    name: String,
    active: bool,
    min: [f64; 3],
    max: [f64; 3],
}

/// Write the section and its resources. A document that never had a scan stays as it is.
pub(crate) fn write_point_clouds(
    package: &mut RawDocumentPackage,
    clouds: &PointClouds,
) -> Result<(), PackageCodecError> {
    let root = package.root_mut();
    root.remove(SECTION);
    if clouds.list().is_empty() {
        return Ok(());
    }
    let resources = root.entry(RESOURCES.into());
    let resources = resources.or_insert_with(|| Mapping::new().into());
    let resources = resources.as_mapping_mut().ok_or_else(|| {
        PackageCodecError::new(format!("section {RESOURCES:?}: expected a mapping"))
    })?;
    let stored = clouds.list().iter().map(|cloud| store(cloud, resources));
    let stored: Vec<StoredCloud> = stored.collect();
    let section = serde_yaml_ng::to_value(stored).map_err(refused)?;
    root.insert(SECTION.into(), section);
    Ok(())
}

fn store(cloud: &PointCloud, resources: &mut Mapping) -> StoredCloud {
    let crops = cloud.crops.iter().map(|crop| StoredCrop {
        name: crop.name.clone(),
        active: crop.active,
        min: crop.min,
        max: crop.max,
    });
    StoredCloud {
        name: cloud.name.clone(),
        source: cloud.scan.source.clone(),
        resource_id: store_scan(cloud, resources),
        visible: cloud.visible,
        display_mode: cloud.mode.0.to_string(),
        scale: cloud.placement.scale,
        transform: cloud.placement.cells,
        max_points: cloud.budget,
        crops: crops.collect(),
    }
}

/// The names of the clouds are unique, thus also their resources.
fn store_scan(cloud: &PointCloud, resources: &mut Mapping) -> String {
    if cloud.scan.bytes.is_empty() {
        return String::new();
    }
    let mut id = format!("{RESOURCE_KIND}/{}", cloud.name);
    while resources.contains_key(id.as_str()) {
        id.push('\'');
    }
    let entries: [(Value, Value); 4] = [
        ("type".into(), RESOURCE_KIND.into()),
        ("encoding".into(), "base64".into()),
        ("origin".into(), cloud.scan.source.as_str().into()),
        ("value".into(), STANDARD.encode(&cloud.scan.bytes).into()),
    ];
    let resource = Mapping::from_iter(entries);
    resources.insert(id.as_str().into(), resource.into());
    id
}

/// Read the section. The scans move out of `resources` and `preserved`, so that the copies for
/// undo do not hold them again.
pub(crate) fn restore_point_clouds(
    preserved: &mut RawDocumentPackage,
    resources: &mut BTreeMap<String, DocumentResource>,
) -> Result<PointClouds, PackageCodecError> {
    let section = preserved.root_mut().remove(SECTION);
    let Some(section) = section.filter(|section| !section.is_null()) else {
        return Ok(PointClouds::default());
    };
    let stored: Vec<StoredCloud> = serde_yaml_ng::from_value(section).map_err(refused)?;
    let mut clouds = Vec::new();
    for stored in stored {
        let bytes = take_scan(&stored.resource_id, preserved, resources);
        clouds.push(restore(stored, bytes).map_err(PackageCodecError::new)?);
    }
    Ok(PointClouds::restored(clouds))
}

fn take_scan(
    id: &str,
    preserved: &mut RawDocumentPackage,
    resources: &mut BTreeMap<String, DocumentResource>,
) -> Vec<u8> {
    let saved = preserved.root_mut().get_mut(RESOURCES);
    if let Some(saved) = saved.and_then(Value::as_mapping_mut) {
        saved.remove(id);
    }
    match resources.remove(id).map(|resource| resource.contents) {
        Some(ResourceContents::Binary(bytes)) => bytes,
        Some(ResourceContents::Utf8(text)) => text.into_bytes(),
        Some(ResourceContents::Embedded) | None => Vec::new(),
    }
}

/// A scan that cannot be read must not close the way to the part: the cloud then has no points
/// and the cause, and it keeps its settings and the content of the file.
fn restore(stored: StoredCloud, bytes: Vec<u8>) -> Result<PointCloud, String> {
    let scan = decode_stored_scan(stored.source, bytes);
    let mut cloud = PointCloud::new(stored.name, scan);
    cloud.visible = stored.visible;
    cloud.budget = stored.max_points;
    cloud.set_scale(stored.scale)?;
    cloud.set_cells(stored.transform)?;
    if !stored.display_mode.is_empty() {
        let mode = stored.display_mode.to_ascii_lowercase();
        cloud.set_mode(PointCloudDisplayMode(mode.into()))?;
    }
    cloud.crops = stored.crops.into_iter().map(restore_crop).collect();
    cloud.recount();
    Ok(cloud)
}

fn decode_stored_scan(source: String, bytes: Vec<u8>) -> Scan {
    let decoded = if bytes.is_empty() {
        Err("the document has no content of the scan file".to_owned())
    } else {
        decode(&source, &bytes)
    };
    let (samples, issue) = match decoded {
        Ok(samples) => (samples, None),
        Err(cause) => (Samples::default(), Some(cause)),
    };
    Scan {
        source,
        bytes,
        samples,
        issue,
    }
}

fn restore_crop(stored: StoredCrop) -> Crop {
    Crop {
        name: stored.name,
        active: stored.active,
        min: stored.min,
        max: stored.max,
    }
}

fn refused(cause: serde_yaml_ng::Error) -> PackageCodecError {
    PackageCodecError::new(format!("section {SECTION:?}: {cause}"))
}

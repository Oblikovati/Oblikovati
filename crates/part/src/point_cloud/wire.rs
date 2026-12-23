// SPDX-License-Identifier: GPL-2.0-only
//! The `pointClouds.*` methods of a part, without the ones that need a file or a work plane.

use super::{
    cloud::{Crop, PointCloud},
    collection::PointClouds,
};
use crate::features::{
    wire_ext::{decode_json, encode_json},
    wire_helpers::wire_err,
};
use oblikovati_api::{
    types::{Matrix, Point},
    wire::*,
};
use oblikovati_foundation::DomainError;

type Reply = Result<String, DomainError>;

/// Answer a question; `None` for a method that changes the clouds.
pub(super) fn query(clouds: &PointClouds, method: &str, json: &str) -> Option<Reply> {
    Some(match method {
        METHOD_POINT_CLOUDS_LIST => list(clouds),
        METHOD_POINT_CLOUDS_GET => get(clouds, json),
        METHOD_POINT_CLOUDS_LIST_CROPS => list_crops(clouds, json),
        METHOD_POINT_CLOUDS_TO_MODEL_SPACE => to_model_space(clouds, json),
        METHOD_POINT_CLOUDS_FROM_MODEL_SPACE => from_model_space(clouds, json),
        METHOD_POINT_CLOUDS_NEAREST_POINT => nearest_point(clouds, json),
        _ => return None,
    })
}

/// Change the clouds; `None` for a method that this module does not have.
pub(super) fn edit(clouds: &mut PointClouds, method: &str, json: &str) -> Option<Reply> {
    Some(match method {
        METHOD_POINT_CLOUDS_DELETE => delete(clouds, json),
        METHOD_POINT_CLOUDS_SET_VISIBLE => set_visible(clouds, json),
        METHOD_POINT_CLOUDS_SET_TRANSFORM => set_transform(clouds, json),
        METHOD_POINT_CLOUDS_SET_SCALE => set_scale(clouds, json),
        METHOD_POINT_CLOUDS_SET_DENSITY => set_density(clouds, json),
        METHOD_POINT_CLOUDS_SET_DISPLAY_MODE => set_display_mode(clouds, json),
        METHOD_POINT_CLOUDS_ADD_CROP => add_crop(clouds, json),
        METHOD_POINT_CLOUDS_DELETE_CROP => delete_crop(clouds, json),
        METHOD_POINT_CLOUDS_SET_CROP_ACTIVE => set_crop_active(clouds, json),
        _ => return None,
    })
}

fn list(clouds: &PointClouds) -> Reply {
    encode_json(&ListPointCloudsResult {
        point_clouds: Some(clouds.list().iter().map(cloud_info).collect()),
    })
}

fn get(clouds: &PointClouds, json: &str) -> Reply {
    let args: PointCloudNameArgs = decode_json(METHOD_POINT_CLOUDS_GET, json)?;
    encode_json(&cloud_info(find(
        clouds,
        METHOD_POINT_CLOUDS_GET,
        &args.name,
    )?))
}

fn list_crops(clouds: &PointClouds, json: &str) -> Reply {
    let args: ListPointCloudCropsArgs = decode_json(METHOD_POINT_CLOUDS_LIST_CROPS, json)?;
    let cloud = find(clouds, METHOD_POINT_CLOUDS_LIST_CROPS, &args.cloud)?;
    let crops = cloud.crops.iter().map(|crop| crop_info(&args.cloud, crop));
    encode_json(&ListPointCloudCropsResult {
        crops: Some(crops.collect()),
    })
}

fn to_model_space(clouds: &PointClouds, json: &str) -> Reply {
    let args: PointCloudSpaceArgs = decode_json(METHOD_POINT_CLOUDS_TO_MODEL_SPACE, json)?;
    let cloud = find(clouds, METHOD_POINT_CLOUDS_TO_MODEL_SPACE, &args.name)?;
    encode_json(&PointCloudSpaceResult {
        point: to_point(cloud.placement.to_model(cells(args.point))),
        ok: true,
    })
}

fn from_model_space(clouds: &PointClouds, json: &str) -> Reply {
    let args: PointCloudSpaceArgs = decode_json(METHOD_POINT_CLOUDS_FROM_MODEL_SPACE, json)?;
    let cloud = find(clouds, METHOD_POINT_CLOUDS_FROM_MODEL_SPACE, &args.name)?;
    let point = cloud.placement.from_model(cells(args.point));
    encode_json(&PointCloudSpaceResult {
        point: to_point(point.unwrap_or_default()),
        ok: point.is_some(),
    })
}

/// Crops and the density change only the display, thus the search uses the full scan.
fn nearest_point(clouds: &PointClouds, json: &str) -> Reply {
    let args: NearestPointArgs = decode_json(METHOD_POINT_CLOUDS_NEAREST_POINT, json)?;
    let cloud = find(clouds, METHOD_POINT_CLOUDS_NEAREST_POINT, &args.cloud)?;
    let wanted = cells(args.point);
    let positions = cloud.scan.samples.positions.iter();
    let near = positions.map(|at| {
        let at = cloud.placement.to_model(*at);
        (at, crate::vec3::dist(at, wanted))
    });
    let near = near.min_by(|a, b| a.1.total_cmp(&b.1));
    let (point, distance) = near.unwrap_or_default();
    encode_json(&NearestPointResult {
        point: to_point(point),
        distance,
        found: near.is_some(),
    })
}

fn delete(clouds: &mut PointClouds, json: &str) -> Reply {
    let args: PointCloudNameArgs = decode_json(METHOD_POINT_CLOUDS_DELETE, json)?;
    encode_json(&DeletePointCloudResult {
        deleted: clouds.delete(&args.name),
        name: args.name,
    })
}

fn set_visible(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_VISIBLE;
    let args: SetPointCloudVisibleArgs = decode_json(method, json)?;
    change(clouds, method, &args.name, |cloud| {
        cloud.visible = args.visible;
        Ok(())
    })
}

fn set_transform(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_TRANSFORM;
    let args: SetPointCloudTransformArgs = decode_json(method, json)?;
    change(clouds, method, &args.name, |cloud| {
        cloud.set_cells(args.transform.cells)
    })
}

fn set_scale(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_SCALE;
    let args: SetPointCloudScaleArgs = decode_json(method, json)?;
    change(clouds, method, &args.name, |cloud| {
        cloud.set_scale(args.scale)
    })
}

fn set_density(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_DENSITY;
    let args: SetPointCloudDensityArgs = decode_json(method, json)?;
    let count = args.maximum_point_count;
    change(clouds, method, &args.name, |cloud| {
        let refused = |_| format!("maximumPointCount {count}: expected zero or a larger number");
        cloud.budget = usize::try_from(count).map_err(refused)?;
        Ok(())
    })
}

fn set_display_mode(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_DISPLAY_MODE;
    let args: SetPointCloudDisplayModeArgs = decode_json(method, json)?;
    change(clouds, method, &args.name, |cloud| {
        cloud.set_mode(args.display_mode)
    })
}

fn add_crop(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_ADD_CROP;
    let args: AddPointCloudCropArgs = decode_json(method, json)?;
    let added = clouds.change(&args.cloud, |cloud| {
        cloud.add_crop(cells(args.min), cells(args.max))
    });
    let (crop, _) = added.map_err(|cause| wire_err(method, cause))?;
    encode_json(&crop_info(&args.cloud, &crop))
}

fn delete_crop(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_DELETE_CROP;
    let args: PointCloudCropArgs = decode_json(method, json)?;
    let deleted = clouds.change(&args.cloud, |cloud| {
        let before = cloud.crops.len();
        cloud.crops.retain(|crop| crop.name != args.crop);
        Ok(cloud.crops.len() < before)
    });
    let (deleted, _) = deleted.map_err(|cause| wire_err(method, cause))?;
    encode_json(&DeletePointCloudCropResult {
        crop: args.crop,
        deleted,
    })
}

fn set_crop_active(clouds: &mut PointClouds, json: &str) -> Reply {
    let method = METHOD_POINT_CLOUDS_SET_CROP_ACTIVE;
    let args: SetPointCloudCropActiveArgs = decode_json(method, json)?;
    let changed = clouds.change(&args.cloud, |cloud| {
        let crop = cloud.crops.iter_mut().find(|crop| crop.name == args.crop);
        let crop = crop.ok_or_else(|| {
            format!(
                "crop {:?}: expected a crop of point cloud {:?}",
                args.crop, args.cloud
            )
        })?;
        crop.active = args.active;
        Ok(crop.clone())
    });
    let (crop, _) = changed.map_err(|cause| wire_err(method, cause))?;
    encode_json(&crop_info(&args.cloud, &crop))
}

fn change(
    clouds: &mut PointClouds,
    method: &str,
    name: &str,
    edit: impl FnOnce(&mut PointCloud) -> Result<(), String>,
) -> Reply {
    let changed = clouds.change(name, edit);
    let ((), cloud) = changed.map_err(|cause| wire_err(method, cause))?;
    encode_json(&cloud_info(cloud))
}

fn find<'a>(
    clouds: &'a PointClouds,
    method: &str,
    name: &str,
) -> Result<&'a PointCloud, DomainError> {
    clouds.get(name).map_err(|cause| wire_err(method, cause))
}

pub(super) fn cloud_info(cloud: &PointCloud) -> PointCloudInfo {
    PointCloudInfo {
        name: cloud.name.clone(),
        source: cloud.scan.source.clone(),
        visible: cloud.visible,
        display_mode: cloud.mode.clone(),
        scale: cloud.placement.scale,
        transform: Matrix {
            cells: cloud.placement.cells,
        },
        total_point_count: cloud.scan.samples.positions.len() as i64,
        displayed_point_count: cloud.displayed_count() as i64,
        maximum_point_count: cloud.budget as i64,
    }
}

fn crop_info(cloud: &str, crop: &Crop) -> PointCloudCropInfo {
    PointCloudCropInfo {
        cloud: cloud.to_owned(),
        crop: crop.name.clone(),
        active: crop.active,
        min: to_point(crop.min),
        max: to_point(crop.max),
    }
}

fn cells(point: Point) -> [f64; 3] {
    [point.x, point.y, point.z]
}

fn to_point([x, y, z]: [f64; 3]) -> Point {
    Point { x, y, z }
}

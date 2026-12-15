// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `pointClouds.*` (17 methods).
use super::point_cloud_math::{
    distance, fit_least_squares_plane, from_model_space, identity_matrix, parse_ascii_points,
    point_in_box, to_model_space,
};
use crate::wire_extensions::WorkspaceWireDocAccess;
use oblikovati_api::{
    Error,
    types::{
        Matrix, POINT_CLOUD_DISPLAY_MODE_DEFAULT, POINT_CLOUD_DISPLAY_MODE_INTENSITY,
        POINT_CLOUD_DISPLAY_MODE_RGB, Point, PointCloudDisplayMode,
    },
    wire::*,
};
use std::{collections::BTreeMap, path::Path};

/// All `pointClouds.*` wire methods.
pub const POINT_CLOUD_METHODS: [&str; 17] = [
    METHOD_POINT_CLOUDS_ADD_CROP,
    METHOD_POINT_CLOUDS_ATTACH,
    METHOD_POINT_CLOUDS_DELETE,
    METHOD_POINT_CLOUDS_DELETE_CROP,
    METHOD_POINT_CLOUDS_FIT_PLANE,
    METHOD_POINT_CLOUDS_FROM_MODEL_SPACE,
    METHOD_POINT_CLOUDS_GET,
    METHOD_POINT_CLOUDS_LIST,
    METHOD_POINT_CLOUDS_LIST_CROPS,
    METHOD_POINT_CLOUDS_NEAREST_POINT,
    METHOD_POINT_CLOUDS_SET_CROP_ACTIVE,
    METHOD_POINT_CLOUDS_SET_DENSITY,
    METHOD_POINT_CLOUDS_SET_DISPLAY_MODE,
    METHOD_POINT_CLOUDS_SET_SCALE,
    METHOD_POINT_CLOUDS_SET_TRANSFORM,
    METHOD_POINT_CLOUDS_SET_VISIBLE,
    METHOD_POINT_CLOUDS_TO_MODEL_SPACE,
];

#[derive(Clone, Debug)]
pub(super) struct PointCloudCropRecord {
    pub(super) name: String,
    pub(super) active: bool,
    pub(super) min: Point,
    pub(super) max: Point,
}

#[derive(Clone, Debug)]
pub(crate) struct PointCloudRecord {
    pub(super) name: String,
    pub(super) source: String,
    pub(super) visible: bool,
    pub(super) display_mode: PointCloudDisplayMode,
    pub(super) scale: f64,
    pub(super) transform: Matrix,
    pub(super) points: Vec<[f64; 3]>,
    pub(super) maximum_point_count: i64,
    pub(super) crops: Vec<PointCloudCropRecord>,
    pub(super) next_crop_index: usize,
}

impl PointCloudRecord {
    fn displayed_model_points(&self) -> Vec<[f64; 3]> {
        let active_crops: Vec<&PointCloudCropRecord> =
            self.crops.iter().filter(|c| c.active).collect();
        let mut out = Vec::new();
        for &p in &self.points {
            let mp = to_model_space(&self.transform, self.scale, p);
            if active_crops.is_empty()
                || active_crops
                    .iter()
                    .all(|crop| point_in_box(mp, crop.min, crop.max))
            {
                out.push(mp);
            }
        }
        if self.maximum_point_count > 0 {
            let limit = self.maximum_point_count as usize;
            if out.len() > limit {
                out.truncate(limit);
            }
        }
        out
    }

    fn to_wire(&self) -> PointCloudInfo {
        let displayed = self.displayed_model_points().len() as i64;
        PointCloudInfo {
            name: self.name.clone(),
            source: self.source.clone(),
            visible: self.visible,
            display_mode: self.display_mode.clone(),
            scale: self.scale,
            transform: self.transform,
            total_point_count: self.points.len() as i64,
            displayed_point_count: displayed,
            maximum_point_count: self.maximum_point_count,
        }
    }
}

pub(crate) fn dispatch(
    files: &dyn WorkspaceWireDocAccess,
    docs: &mut BTreeMap<u64, Vec<PointCloudRecord>>,
    plane_counter: &mut usize,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let doc_id = files.active_part_document()?;
    let clouds = docs.entry(doc_id).or_default();
    match method {
        METHOD_POINT_CLOUDS_ATTACH => {
            attach(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_POINT_CLOUDS_LIST => crate::host::encode_wire_reply(&ListPointCloudsResult {
            point_clouds: Some(clouds.iter().map(PointCloudRecord::to_wire).collect()),
        }),
        METHOD_POINT_CLOUDS_GET => {
            let args: PointCloudNameArgs = crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud(clouds, &args.name, method)?;
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_DELETE => {
            let args: PointCloudNameArgs = crate::host::decode_wire_arguments(method, request)?;
            let before = clouds.len();
            clouds.retain(|c| c.name != args.name);
            crate::host::encode_wire_reply(&DeletePointCloudResult {
                name: args.name,
                deleted: clouds.len() != before,
            })
        }
        METHOD_POINT_CLOUDS_SET_VISIBLE => {
            let args: SetPointCloudVisibleArgs =
                crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud_mut(clouds, &args.name, method)?;
            pc.visible = args.visible;
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_SET_TRANSFORM => {
            let args: SetPointCloudTransformArgs =
                crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud_mut(clouds, &args.name, method)?;
            pc.transform = args.transform;
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_SET_SCALE => {
            let args: SetPointCloudScaleArgs = crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud_mut(clouds, &args.name, method)?;
            if !args.scale.is_finite() || args.scale <= 0.0 {
                return Err(Error(format!(
                    "pointClouds.setScale: scale must be positive, got {}",
                    args.scale
                )));
            }
            pc.scale = args.scale;
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_SET_DENSITY => {
            let args: SetPointCloudDensityArgs =
                crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud_mut(clouds, &args.name, method)?;
            pc.maximum_point_count = args.maximum_point_count.max(0);
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_SET_DISPLAY_MODE => {
            let args: SetPointCloudDisplayModeArgs =
                crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud_mut(clouds, &args.name, method)?;
            if args.display_mode != POINT_CLOUD_DISPLAY_MODE_DEFAULT
                && args.display_mode != POINT_CLOUD_DISPLAY_MODE_RGB
                && args.display_mode != POINT_CLOUD_DISPLAY_MODE_INTENSITY
            {
                return Err(Error(format!(
                    "pointClouds.setDisplayMode: invalid mode {:?}; expected default|rgb|intensity",
                    args.display_mode.0
                )));
            }
            pc.display_mode = args.display_mode;
            crate::host::encode_wire_reply(&pc.to_wire())
        }
        METHOD_POINT_CLOUDS_TO_MODEL_SPACE => {
            let args: PointCloudSpaceArgs = crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud(clouds, &args.name, method)?;
            let m = to_model_space(
                &pc.transform,
                pc.scale,
                [args.point.x, args.point.y, args.point.z],
            );
            crate::host::encode_wire_reply(&PointCloudSpaceResult {
                point: Point {
                    x: m[0],
                    y: m[1],
                    z: m[2],
                },
                ok: true,
            })
        }
        METHOD_POINT_CLOUDS_FROM_MODEL_SPACE => {
            let args: PointCloudSpaceArgs = crate::host::decode_wire_arguments(method, request)?;
            let pc = find_cloud(clouds, &args.name, method)?;
            match from_model_space(
                &pc.transform,
                pc.scale,
                [args.point.x, args.point.y, args.point.z],
            ) {
                Some(local) => crate::host::encode_wire_reply(&PointCloudSpaceResult {
                    point: Point {
                        x: local[0],
                        y: local[1],
                        z: local[2],
                    },
                    ok: true,
                }),
                None => crate::host::encode_wire_reply(&PointCloudSpaceResult {
                    point: Point {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    ok: false,
                }),
            }
        }
        METHOD_POINT_CLOUDS_ADD_CROP => {
            add_crop(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_POINT_CLOUDS_LIST_CROPS => {
            list_crops(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_POINT_CLOUDS_DELETE_CROP => {
            delete_crop(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_POINT_CLOUDS_SET_CROP_ACTIVE => {
            set_crop_active(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_POINT_CLOUDS_FIT_PLANE => fit_plane(
            clouds,
            plane_counter,
            crate::host::decode_wire_arguments(method, request)?,
        ),
        METHOD_POINT_CLOUDS_NEAREST_POINT => {
            nearest_point(clouds, crate::host::decode_wire_arguments(method, request)?)
        }
        _ => Err(Error(format!("pointClouds: unsupported method {method:?}"))),
    }
}

fn attach(
    clouds: &mut Vec<PointCloudRecord>,
    args: AttachPointCloudArgs,
) -> Result<Vec<u8>, Error> {
    let path_str = args.full_file_name.trim();
    if path_str.is_empty() {
        return Err(Error(
            "pointClouds.attach: fullFileName must not be empty".into(),
        ));
    }
    let raw = std::fs::read(path_str)
        .map_err(|cause| Error(format!("pointClouds.attach: reading {path_str:?}: {cause}")))?;
    let points = parse_ascii_points(&raw);
    let base_name = if !args.name.trim().is_empty() {
        args.name.trim().to_string()
    } else {
        Path::new(path_str)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| "PointCloud".into())
    };
    let mut name = base_name.clone();
    let mut suffix = 2usize;
    while clouds.iter().any(|c| c.name == name) {
        name = format!("{base_name}{suffix}");
        suffix += 1;
    }
    let record = PointCloudRecord {
        name,
        source: path_str.into(),
        visible: true,
        display_mode: POINT_CLOUD_DISPLAY_MODE_DEFAULT,
        scale: 1.0,
        transform: identity_matrix(),
        points,
        maximum_point_count: 0,
        crops: Vec::new(),
        next_crop_index: 1,
    };
    let info = record.to_wire();
    clouds.push(record);
    crate::host::encode_wire_reply(&info)
}

fn add_crop(
    clouds: &mut [PointCloudRecord],
    args: AddPointCloudCropArgs,
) -> Result<Vec<u8>, Error> {
    let pc = find_cloud_mut(clouds, &args.cloud, METHOD_POINT_CLOUDS_ADD_CROP)?;
    let crop_name = format!("Crop{}", pc.next_crop_index);
    pc.next_crop_index += 1;
    let min = Point {
        x: args.min.x.min(args.max.x),
        y: args.min.y.min(args.max.y),
        z: args.min.z.min(args.max.z),
    };
    let max = Point {
        x: args.min.x.max(args.max.x),
        y: args.min.y.max(args.max.y),
        z: args.min.z.max(args.max.z),
    };
    let crop = PointCloudCropRecord {
        name: crop_name,
        active: true,
        min,
        max,
    };
    let info = crop_to_wire(&args.cloud, &crop);
    pc.crops.push(crop);
    crate::host::encode_wire_reply(&info)
}

fn list_crops(
    clouds: &[PointCloudRecord],
    args: ListPointCloudCropsArgs,
) -> Result<Vec<u8>, Error> {
    let pc = find_cloud(clouds, &args.cloud, METHOD_POINT_CLOUDS_LIST_CROPS)?;
    let crops = pc
        .crops
        .iter()
        .map(|c| crop_to_wire(&args.cloud, c))
        .collect();
    crate::host::encode_wire_reply(&ListPointCloudCropsResult { crops: Some(crops) })
}

fn delete_crop(
    clouds: &mut [PointCloudRecord],
    args: PointCloudCropArgs,
) -> Result<Vec<u8>, Error> {
    let pc = find_cloud_mut(clouds, &args.cloud, METHOD_POINT_CLOUDS_DELETE_CROP)?;
    let before = pc.crops.len();
    pc.crops.retain(|c| c.name != args.crop);
    crate::host::encode_wire_reply(&DeletePointCloudCropResult {
        crop: args.crop,
        deleted: pc.crops.len() != before,
    })
}

fn set_crop_active(
    clouds: &mut [PointCloudRecord],
    args: SetPointCloudCropActiveArgs,
) -> Result<Vec<u8>, Error> {
    let pc = find_cloud_mut(clouds, &args.cloud, METHOD_POINT_CLOUDS_SET_CROP_ACTIVE)?;
    let Some(crop) = pc.crops.iter_mut().find(|c| c.name == args.crop) else {
        return Err(Error(format!(
            "pointClouds.setCropActive: cloud {:?} has no crop {:?}",
            args.cloud, args.crop
        )));
    };
    crop.active = args.active;
    let info = crop_to_wire(&args.cloud, crop);
    crate::host::encode_wire_reply(&info)
}

fn fit_plane(
    clouds: &[PointCloudRecord],
    plane_counter: &mut usize,
    args: FitPointCloudPlaneArgs,
) -> Result<Vec<u8>, Error> {
    let pc = find_cloud(clouds, &args.cloud, METHOD_POINT_CLOUDS_FIT_PLANE)?;
    let pts = pc.displayed_model_points();
    let (origin, normal) = fit_least_squares_plane(&pts).ok_or_else(|| {
        Error(format!(
            "pointClouds.fitPlane: cloud {:?} needs at least 3 displayed points",
            args.cloud
        ))
    })?;
    *plane_counter += 1;
    let work_plane = format!("Work Plane {}", *plane_counter);
    crate::host::encode_wire_reply(&FitPointCloudPlaneResult {
        work_plane,
        origin,
        normal,
    })
}

fn nearest_point(clouds: &[PointCloudRecord], args: NearestPointArgs) -> Result<Vec<u8>, Error> {
    let pc = find_cloud(clouds, &args.cloud, METHOD_POINT_CLOUDS_NEAREST_POINT)?;
    let pts = pc.displayed_model_points();
    let query = [args.point.x, args.point.y, args.point.z];
    let mut best: Option<([f64; 3], f64)> = None;
    for p in pts {
        let d = distance(query, p);
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((p, d));
        }
    }
    match best {
        Some((p, dist)) => crate::host::encode_wire_reply(&NearestPointResult {
            point: Point {
                x: p[0],
                y: p[1],
                z: p[2],
            },
            distance: dist,
            found: true,
        }),
        None => crate::host::encode_wire_reply(&NearestPointResult {
            point: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            distance: 0.0,
            found: false,
        }),
    }
}

fn crop_to_wire(cloud: &str, crop: &PointCloudCropRecord) -> PointCloudCropInfo {
    PointCloudCropInfo {
        cloud: cloud.into(),
        crop: crop.name.clone(),
        active: crop.active,
        min: crop.min,
        max: crop.max,
    }
}

fn find_cloud<'a>(
    clouds: &'a [PointCloudRecord],
    name: &str,
    method: &str,
) -> Result<&'a PointCloudRecord, Error> {
    clouds
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| Error(format!("{method}: no point cloud named {name:?}")))
}

fn find_cloud_mut<'a>(
    clouds: &'a mut [PointCloudRecord],
    name: &str,
    method: &str,
) -> Result<&'a mut PointCloudRecord, Error> {
    clouds
        .iter_mut()
        .find(|c| c.name == name)
        .ok_or_else(|| Error(format!("{method}: no point cloud named {name:?}")))
}

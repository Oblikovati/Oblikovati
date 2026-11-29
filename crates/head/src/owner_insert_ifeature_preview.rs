// SPDX-License-Identifier: GPL-2.0-only
//! Translucent preview geometry and package lookup helpers for Insert iFeature (#3918).
use oblikovati_automation::{
    ExtractedSizeParameter, IFeaturePackage, catalog_ifeature_package, parse_ifeature_length_cm,
    read_ifeature_file,
};
use oblikovati_gui::GuiInsertIFeatureSizeRow;
use oblikovati_model::sketch::SketchPlane;
use oblikovati_viewport::ViewportTriangle;
use std::path::Path;

const PREVIEW_FILL: [f32; 4] = [0.18, 0.80, 0.48, 0.45];
const PREVIEW_PLANE_INDICATOR: [f32; 4] = [0.13, 0.77, 0.37, 0.65];

pub(super) struct FacePlacementFrame {
    pub(super) plane: SketchPlane,
    pub(super) center_uv: [f64; 2],
    pub(super) span_cm: [f64; 2],
    pub(super) host_thickness_cm: f64,
}

pub(super) fn load_ifeature_package(package_path: &str) -> Result<IFeaturePackage, String> {
    if let Some(name) = package_path.strip_prefix("catalog:") {
        return catalog_ifeature_package(name)
            .ok_or_else(|| format!("unknown catalog iFeature {name:?}"));
    }
    read_ifeature_file(Path::new(package_path))
}

pub(super) fn resolve_ifeature_display_name(package_path: &str) -> String {
    if let Some(name) = package_path.strip_prefix("catalog:") {
        return name.to_owned();
    }
    Path::new(package_path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| package_path.to_owned())
}

pub(super) fn to_automation_size_params(
    rows: &[GuiInsertIFeatureSizeRow],
) -> Vec<ExtractedSizeParameter> {
    rows.iter()
        .map(|row| ExtractedSizeParameter {
            name: row.name.clone(),
            value: row.value.clone(),
            limit: row.limit.clone(),
            prompt: row.prompt.clone(),
        })
        .collect()
}

pub(super) fn build_preview_triangles(
    frame: &FacePlacementFrame,
    params: &[GuiInsertIFeatureSizeRow],
) -> Vec<ViewportTriangle> {
    let is_boss = params
        .iter()
        .any(|row| row.name.eq_ignore_ascii_case("Diameter"))
        && !params
            .iter()
            .any(|row| row.name.eq_ignore_ascii_case("Length"));
    if is_boss {
        let diameter_cm = param_length_or(params, "Diameter", 2.54).max(0.1);
        let height_cm = param_length_or(params, "Height", 1.27).max(0.05);
        build_boss_preview_triangles(frame, diameter_cm, height_cm)
    } else {
        let length_cm = param_length_or(params, "Length", 1.5).max(0.1);
        let width_cm = param_length_or(params, "Width", 1.0).max(0.1);
        let depth_cm = param_length_or(params, "Depth", 0.5).max(0.05);
        build_pocket_preview_triangles(frame, length_cm, width_cm, depth_cm)
    }
}

fn param_length_or(params: &[GuiInsertIFeatureSizeRow], name: &str, fallback_cm: f64) -> f64 {
    params
        .iter()
        .find(|row| row.name.eq_ignore_ascii_case(name))
        .and_then(|row| parse_ifeature_length_cm(&row.value).ok())
        .unwrap_or(fallback_cm)
}

fn build_pocket_preview_triangles(
    frame: &FacePlacementFrame,
    length_cm: f64,
    width_cm: f64,
    depth_cm: f64,
) -> Vec<ViewportTriangle> {
    let recipe = frame.plane.recipe();
    let (origin, x, y, n) = (
        recipe.origin,
        recipe.x_axis,
        recipe.y_axis,
        frame.plane.normal(),
    );
    let [cu, cv] = frame.center_uv;
    let to_world = |u: f64, v: f64, w: f64| -> [f32; 3] {
        [
            (origin[0] + x[0] * (cu + u) + y[0] * (cv + v) + n[0] * w) as f32,
            (origin[1] + x[1] * (cu + u) + y[1] * (cv + v) + n[1] * w) as f32,
            (origin[2] + x[2] * (cu + u) + y[2] * (cv + v) + n[2] * w) as f32,
        ]
    };
    let (hx, hy, lift, z_bot) = (length_cm * 0.5, width_cm * 0.5, 0.015, -depth_cm);
    let t0 = to_world(-hx, -hy, lift);
    let t1 = to_world(hx, -hy, lift);
    let t2 = to_world(hx, hy, lift);
    let t3 = to_world(-hx, hy, lift);
    let b0 = to_world(-hx, -hy, z_bot);
    let b1 = to_world(hx, -hy, z_bot);
    let b2 = to_world(hx, hy, z_bot);
    let b3 = to_world(-hx, hy, z_bot);
    let mut out = Vec::with_capacity(12);
    push_quad(&mut out, [t0, t1, t2, t3], PREVIEW_PLANE_INDICATOR);
    push_quad(&mut out, [b0, b3, b2, b1], PREVIEW_FILL);
    push_quad(&mut out, [t0, b0, b1, t1], PREVIEW_FILL);
    push_quad(&mut out, [t1, b1, b2, t2], PREVIEW_FILL);
    push_quad(&mut out, [t2, b2, b3, t3], PREVIEW_FILL);
    push_quad(&mut out, [t3, b3, b0, t0], PREVIEW_FILL);
    out
}

fn build_boss_preview_triangles(
    frame: &FacePlacementFrame,
    diameter_cm: f64,
    height_cm: f64,
) -> Vec<ViewportTriangle> {
    let recipe = frame.plane.recipe();
    let (origin, x, y, n) = (
        recipe.origin,
        recipe.x_axis,
        recipe.y_axis,
        frame.plane.normal(),
    );
    let [cu, cv] = frame.center_uv;
    let to_world = |u: f64, v: f64, w: f64| -> [f32; 3] {
        [
            (origin[0] + x[0] * (cu + u) + y[0] * (cv + v) + n[0] * w) as f32,
            (origin[1] + x[1] * (cu + u) + y[1] * (cv + v) + n[1] * w) as f32,
            (origin[2] + x[2] * (cu + u) + y[2] * (cv + v) + n[2] * w) as f32,
        ]
    };
    let r = diameter_cm * 0.5;
    let segs = 16usize;
    let mut out = Vec::with_capacity(segs * 4);
    let c_bot = to_world(0.0, 0.0, 0.015);
    let c_top = to_world(0.0, 0.0, height_cm);
    for i in 0..segs {
        let a0 = std::f64::consts::TAU * (i as f64) / (segs as f64);
        let a1 = std::f64::consts::TAU * ((i + 1) as f64) / (segs as f64);
        let b0 = to_world(r * a0.cos(), r * a0.sin(), 0.015);
        let b1 = to_world(r * a1.cos(), r * a1.sin(), 0.015);
        let t0 = to_world(r * a0.cos(), r * a0.sin(), height_cm);
        let t1 = to_world(r * a1.cos(), r * a1.sin(), height_cm);
        out.push(ViewportTriangle {
            positions: [c_bot, b0, b1],
            normals: None,
            color: PREVIEW_PLANE_INDICATOR,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [c_top, t0, t1],
            normals: None,
            color: PREVIEW_FILL,
            face_index: None,
        });
        push_quad(&mut out, [b0, b1, t1, t0], PREVIEW_FILL);
    }
    out
}

fn push_quad(out: &mut Vec<ViewportTriangle>, pts: [[f32; 3]; 4], color: [f32; 4]) {
    out.push(ViewportTriangle {
        positions: [pts[0], pts[1], pts[2]],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [pts[0], pts[2], pts[3]],
        normals: None,
        color,
        face_index: None,
    });
}

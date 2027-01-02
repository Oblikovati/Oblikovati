// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification and surfacing evaluation helpers for CV edits, pivot transforms,
//! and symmetry-plane mirroring (#4249).

use super::{TransientBrepRegistry, certify_shape};
use crate::surfacing::{
    ObjectPivot, SurfacingTransform, SymmetryPlane, mirror_brep_body_across_plane,
    transform_brep_body,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::{brep_bnd_lib::BRepBndLib, brep_gprop::BRepGProp};
use oblikovati_api::wire::BrepCreateFromDefinitionResult;

/// Certified surface area, volume, and tight bounding box of a transient B-Rep body (database units `cm`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacingBodyMetrics {
    pub surface_area: f64,
    pub volume: f64,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
}

/// The area of a body. An integration that does not reach its accuracy is an error, because an area
/// of zero would make two different bodies look equal.
pub(super) fn surface_area(shape: &Shape) -> Result<f64, String> {
    let mut properties = GProps::new();
    BRepGProp::surface_properties(shape, &mut properties, true, false)
        .map_err(|cause| format!("surface area: expected a converged integration, got {cause}"))?;
    let area = properties.mass().abs();
    let expected = || format!("surface area {area}: expected a finite number");
    area.is_finite().then_some(area).ok_or_else(expected)
}

impl TransientBrepRegistry {
    /// Certify a live transient B-Rep handle with `BRepCheckAnalyzer`.
    /// Example: `registry.certify_handle(handle)?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn certify_handle(&self, handle: i64) -> Result<(), String> {
        let shape = self.shape(handle)?;
        certify_shape(shape, &format!("transient body handle {handle}"))
    }

    /// Compute certified surface area, volume, and tight axis-aligned bounds for `handle`.
    /// Example: `let metrics = registry.surfacing_metrics(handle)?;`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn surfacing_metrics(&self, handle: i64) -> Result<SurfacingBodyMetrics, String> {
        let shape = self.shape(handle)?;
        let surface_area = surface_area(shape)?;
        let volume = shape_volume(shape);
        let (bbox_min, bbox_max) = finite_bounds(shape, handle)?;
        Ok(SurfacingBodyMetrics {
            surface_area,
            volume,
            bbox_min,
            bbox_max,
        })
    }

    /// Apply a `SurfacingTransform` about `pivot` to a definition-backed handle and certify the resulting B-Rep.
    /// Example: `registry.apply_surfacing_transform_to_model(handle, &pivot, transform)?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn apply_surfacing_transform_to_model(
        &mut self,
        handle: i64,
        pivot: &ObjectPivot,
        transform: SurfacingTransform,
    ) -> Result<BrepCreateFromDefinitionResult, String> {
        let source = self.definition_for_handle(handle)?.clone();
        let transformed = transform_brep_body(&source, pivot, transform)?;
        self.create_from_model_definition(&transformed)
    }

    /// Mirror a definition-backed handle across `plane` and build a certified mirrored B-Rep handle.
    /// Example: `registry.mirror_model_across_plane(handle, &SymmetryPlane::world_xz())?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn mirror_model_across_plane(
        &mut self,
        handle: i64,
        plane: &SymmetryPlane,
    ) -> Result<BrepCreateFromDefinitionResult, String> {
        let source = self.definition_for_handle(handle)?.clone();
        let mirrored = mirror_brep_body_across_plane(&source, plane)?;
        self.create_from_model_definition(&mirrored)
    }
}

fn shape_volume(shape: &Shape) -> f64 {
    let mut vprops = GProps::new();
    if BRepGProp::volume_properties(shape, &mut vprops, true, false, false).is_ok() {
        let m = vprops.mass();
        if m.is_finite() { m.abs() } else { 0.0 }
    } else {
        0.0
    }
}

fn finite_bounds(shape: &Shape, handle: i64) -> Result<([f64; 3], [f64; 3]), String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|cause| format!("transient body {handle} bounds: {cause}"))?;
    let limits = bounds
        .get()
        .map_err(|cause| format!("transient body {handle} bounds extent: {cause}"))?;
    if limits.iter().any(|v| !v.is_finite()) {
        return Err(format!(
            "transient body {handle} bounds {limits:?}: expected finite coordinates"
        ));
    }
    Ok((
        [limits[0], limits[1], limits[2]],
        [limits[3], limits[4], limits[5]],
    ))
}

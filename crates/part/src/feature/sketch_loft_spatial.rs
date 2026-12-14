// SPDX-License-Identifier: GPL-2.0-only
//! Planar and 3D spatial sketch section, center-line, and read-footprint resolution for `SketchLoftDefinition` (#4190).
use super::{
    FeatureReadKey, ResolvedLoftCenterLine, ResolvedLoftCircle, SketchLoftCenterLine,
    SketchLoftSection,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::work_geometry::WorkGeometryEvaluation,
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    spatial_sketch::SpatialSketch,
};
use std::collections::BTreeSet;

/// Append linked parent 2D sketch read keys for a spatial sketch consumed by Loft.
pub(super) fn extend_spatial_reads(
    snapshot: &DocumentSnapshot,
    spatial: &SpatialSketch,
    keys: &mut BTreeSet<FeatureReadKey>,
    unattributed: &mut bool,
) {
    crate::feature::sketch_sweep::spatial::extend_spatial_reads(
        snapshot,
        spatial,
        keys,
        unattributed,
    );
}

pub(super) fn extend_source_sketch_reads(
    snapshot: &DocumentSnapshot,
    source: DocumentSketchId,
    keys: &mut BTreeSet<FeatureReadKey>,
    unattributed: &mut bool,
) -> Result<(), String> {
    if let Ok(sketch) = snapshot.sketches.get(source) {
        keys.extend(sketch.read_footprint().keys());
        *unattributed |= sketch.read_footprint().has_unattributed_reads();
        return Ok(());
    }
    if let Some(spatial_sk) = snapshot.sketches.spatial(source) {
        extend_spatial_reads(snapshot, spatial_sk, keys, unattributed);
        return Ok(());
    }
    Err(format!(
        "Loft source sketch {source:?}: expected an existing 2D or 3D sketch"
    ))
}

pub(super) fn resolve_section(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    section: SketchLoftSection,
) -> Result<ResolvedLoftCircle, String> {
    if let Some(spatial_sk) = snapshot.sketches.spatial(section.sketch) {
        return circle_in_part(spatial_sk, section);
    }
    let source = snapshot
        .require_converged_sketch_with_datums(section.sketch, datums)
        .map_err(|cause| cause.to_string())?;
    planar_circle_in_part(&source, section)
}

pub(super) fn resolve_center_line(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    path: SketchLoftCenterLine,
) -> Result<ResolvedLoftCenterLine, String> {
    if let Some(spatial_sk) = snapshot.sketches.spatial(path.sketch) {
        return path_in_part(spatial_sk, path);
    }
    let source = snapshot
        .require_converged_sketch_with_datums(path.sketch, datums)
        .map_err(|cause| cause.to_string())?;
    planar_path_in_part(&source, path)
}

/// Resolve a non-construction `SpatialSketchCircle` into a Loft circle section in Part space.
pub(super) fn circle_in_part(
    spatial: &SpatialSketch,
    section: SketchLoftSection,
) -> Result<ResolvedLoftCircle, String> {
    let circle = spatial.circle(section.circle).ok_or_else(|| {
        format!(
            "Loft section {section:?}: missing 3D circle in {:?}",
            spatial.id()
        )
    })?;
    if circle.construction {
        return Err(format!(
            "Loft section {section:?}: expected a regular 3D circle"
        ));
    }
    Ok(ResolvedLoftCircle {
        source: section,
        center: circle.center,
        normal: circle.normal,
        x_direction: circle.x_axis,
        radius: circle.radius,
    })
}

/// Resolve a non-construction `SpatialSketchLine` into a Loft Center Line in Part space.
pub(super) fn path_in_part(
    spatial: &SpatialSketch,
    path: SketchLoftCenterLine,
) -> Result<ResolvedLoftCenterLine, String> {
    let sid = spatial.id();
    let line = spatial
        .line(path.line)
        .ok_or_else(|| format!("Loft center line {path:?}: missing 3D line in {sid:?}"))?;
    if line.construction {
        return Err(format!(
            "Loft center line {path:?}: expected a regular 3D straight line"
        ));
    }
    let (a, b) = spatial
        .line_endpoints(line)
        .ok_or_else(|| format!("Loft center line {path:?}: missing 3D endpoints in {sid:?}"))?;
    Ok(ResolvedLoftCenterLine {
        source: path,
        endpoints: [a, b],
    })
}

fn planar_circle_in_part(
    source: &ResolvedDocumentSketch<'_>,
    section: SketchLoftSection,
) -> Result<ResolvedLoftCircle, String> {
    let geometry = source.sketch.geometry();
    require_regular_entity(geometry, section.circle, "Loft section", "circle")?;
    let circle = geometry.circle(section.circle).map_err(|c| c.to_string())?;
    let center = geometry.point(circle.center).map_err(|c| c.to_string())?;
    let center_3d = source
        .plane
        .to_model(center.position)
        .map_err(|c| c.to_string())?;
    Ok(ResolvedLoftCircle {
        source: section,
        center: center_3d,
        normal: source.plane.normal(),
        x_direction: source.plane.recipe().x_axis,
        radius: circle.radius,
    })
}

fn require_regular_entity(
    geometry: &oblikovati_sketch::Sketch2D,
    id: oblikovati_sketch::SketchEntityId,
    subject: &str,
    expected: &str,
) -> Result<(), String> {
    if geometry.is_construction(id).map_err(|c| c.to_string())? {
        return Err(format!("{subject} {id:?}: expected a regular {expected}"));
    }
    Ok(())
}

fn planar_path_in_part(
    source: &ResolvedDocumentSketch<'_>,
    path: SketchLoftCenterLine,
) -> Result<ResolvedLoftCenterLine, String> {
    let geometry = source.sketch.geometry();
    if geometry
        .is_construction(path.line)
        .map_err(|c| c.to_string())?
    {
        return Err(format!(
            "Loft center line {path:?}: expected a regular straight curve"
        ));
    }
    let line = geometry.line(path.line).map_err(|c| c.to_string())?;
    let p0 = project_endpoint(source, line.endpoints[0])?;
    let p1 = project_endpoint(source, line.endpoints[1])?;
    Ok(ResolvedLoftCenterLine {
        source: path,
        endpoints: [p0, p1],
    })
}

fn project_endpoint(
    source: &ResolvedDocumentSketch<'_>,
    endpoint: crate::sketch::SketchEntityId,
) -> Result<[f64; 3], String> {
    let point = source
        .sketch
        .geometry()
        .point(endpoint)
        .map_err(|c| c.to_string())?;
    source
        .plane
        .to_model(point.position)
        .map_err(|c| c.to_string())
}

// SPDX-License-Identifier: GPL-2.0-only
//! Spatial 3D sketch section, center-line, and read-footprint resolution for `SketchLoftDefinition` (#4190).
use super::{
    FeatureReadKey, ResolvedLoftCenterLine, ResolvedLoftCircle, SketchLoftCenterLine,
    SketchLoftSection,
};
use crate::{history::DocumentSnapshot, spatial_sketch::SpatialSketch};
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

/// Resolve a non-construction `SpatialSketchCircle` into a Loft circle section in Part space.
pub(super) fn circle_in_part(
    spatial: &SpatialSketch,
    section: SketchLoftSection,
) -> Result<ResolvedLoftCircle, String> {
    let circle = spatial.circle(section.circle).ok_or_else(|| {
        format!(
            "Loft section {section:?}: expected a circle entity in 3D sketch {:?}",
            spatial.id()
        )
    })?;
    if circle.construction {
        return Err(format!(
            "Loft section {section:?}: expected a regular (non-construction) 3D circle"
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
    let line = spatial.line(path.line).ok_or_else(|| {
        format!(
            "Loft center line {path:?}: expected a line entity in 3D sketch {:?}",
            spatial.id()
        )
    })?;
    if line.construction {
        return Err(format!(
            "Loft center line {path:?}: expected a regular (non-construction) 3D straight line"
        ));
    }
    let (a, b) = spatial.line_endpoints(line).ok_or_else(|| {
        format!(
            "Loft center line {path:?}: missing 3D endpoints in sketch {:?}",
            spatial.id()
        )
    })?;
    Ok(ResolvedLoftCenterLine {
        source: path,
        endpoints: [a, b],
    })
}

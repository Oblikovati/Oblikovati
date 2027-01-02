// SPDX-License-Identifier: GPL-2.0-only
//! Project Corliss 2D planar and 3D spatial sketches into document-owned sketch models.

use super::super::PackageCodecError;
use super::super::inventor_spatial::{
    project_inventor_point_and_line_sketch, read_inventor_spatial_lines_and_points,
};
use super::inventor_error;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    identity::RecipeIdAllocator,
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions},
    units::UnitsOfMeasure,
};
use corliss::model::part::{Part, Sketch};
use std::collections::BTreeMap;

const POINT_MERGE_TOLERANCE: f64 = 1e-6;

pub(super) fn project_planar_sketches(
    part: &Part<'_>,
    doc_sketches: &mut DocumentSketches,
    sketch_ids: &mut RecipeIdAllocator,
    entity_ids: &mut RecipeIdAllocator,
    unsupported: &mut Vec<String>,
) -> Result<BTreeMap<String, DocumentSketchId>, PackageCodecError> {
    let mut by_name = BTreeMap::new();
    for source in part.sketches() {
        if let Some((name, id)) =
            project_one_planar_sketch(&source, doc_sketches, sketch_ids, entity_ids, unsupported)?
        {
            by_name.insert(name, id);
        }
    }
    Ok(by_name)
}

fn project_one_planar_sketch(
    source: &Sketch,
    doc_sketches: &mut DocumentSketches,
    sketch_ids: &mut RecipeIdAllocator,
    entity_ids: &mut RecipeIdAllocator,
    unsupported: &mut Vec<String>,
) -> Result<Option<(String, DocumentSketchId)>, PackageCodecError> {
    let name = planar_sketch_name(source);
    let Some(plane) = extract_sketch_plane(source, &name, unsupported) else {
        return Ok(None);
    };
    let geometry = build_sketch_geometry(source, &name, entity_ids, unsupported)?;
    let id = DocumentSketchId(allocate_id(sketch_ids, "sketch")?);
    doc_sketches
        .add(id, &name, plane, geometry)
        .map_err(|error| inventor_error(format!("Inventor sketch {name:?}: {error}")))?;
    Ok(Some((name, id)))
}

fn planar_sketch_name(source: &Sketch) -> String {
    source
        .name
        .clone()
        .unwrap_or_else(|| format!("Sketch{}", source.index))
}

pub(super) fn project_spatial_sketches(
    bytes: &[u8],
    units: &UnitsOfMeasure,
    doc_sketches: &mut DocumentSketches,
    sketch_ids: &mut RecipeIdAllocator,
    entity_ids: &mut RecipeIdAllocator,
) -> Result<(), PackageCodecError> {
    let sources = read_inventor_spatial_lines_and_points(bytes).map_err(inventor_error)?;
    for source in &sources {
        let id = DocumentSketchId(allocate_id(sketch_ids, "spatial sketch")?);
        let projected = project_inventor_point_and_line_sketch(id, source, units, entity_ids)
            .map_err(inventor_error)?;
        doc_sketches
            .add_spatial(projected)
            .map_err(|error| inventor_error(format!("Inventor spatial sketch: {error}")))?;
    }
    Ok(())
}

fn extract_sketch_plane(
    source: &Sketch,
    name: &str,
    unsupported: &mut Vec<String>,
) -> Option<SketchPlane> {
    let Some(m) = source.matrix else {
        unsupported.push(format!("sketch {name:?}: missing placement matrix"));
        return Some(SketchPlane::xy());
    };
    let origin = [m[0][3], m[1][3], m[2][3]];
    let x_axis = [m[0][0], m[1][0], m[2][0]];
    let y_axis = [m[0][1], m[1][1], m[2][1]];
    SketchPlane::from_directions(origin, x_axis, y_axis, SketchPlaneOptions::default())
        .map_err(|e| unsupported.push(format!("sketch {name:?}: invalid placement frame: {e}")))
        .ok()
}

fn build_sketch_geometry(
    source: &Sketch,
    name: &str,
    entity_ids: &mut RecipeIdAllocator,
    unsupported: &mut Vec<String>,
) -> Result<Sketch2D, PackageCodecError> {
    let mut geometry = Sketch2D::default();
    let mut points = Vec::<(SketchEntityId, [f64; 2])>::new();
    for pt in &source.points {
        find_or_insert_point(&mut geometry, &mut points, pt.pos, entity_ids)?;
    }
    add_lines(&mut geometry, &mut points, source, entity_ids)?;
    add_circles(&mut geometry, &mut points, source, entity_ids)?;
    add_arcs(&mut geometry, &mut points, source, entity_ids, unsupported)?;
    record_unsupported_sketch_items(source, name, unsupported);
    Ok(geometry)
}

fn add_lines(
    geometry: &mut Sketch2D,
    points: &mut Vec<(SketchEntityId, [f64; 2])>,
    source: &Sketch,
    entity_ids: &mut RecipeIdAllocator,
) -> Result<(), PackageCodecError> {
    for line in &source.lines {
        add_single_line(
            geometry,
            points,
            (line.index, line.start, line.end, line.reference),
            entity_ids,
        )?;
    }
    Ok(())
}

fn add_single_line(
    geometry: &mut Sketch2D,
    points: &mut Vec<(SketchEntityId, [f64; 2])>,
    (index, start_pos, end_pos, reference): (usize, [f64; 2], [f64; 2], bool),
    entity_ids: &mut RecipeIdAllocator,
) -> Result<(), PackageCodecError> {
    let start = find_or_insert_point(geometry, points, start_pos, entity_ids)?;
    let end = find_or_insert_point(geometry, points, end_pos, entity_ids)?;
    if start == end {
        return Ok(());
    }
    let id = SketchEntityId(allocate_id(entity_ids, "line")?);
    let err = |error| inventor_error(format!("Inventor line {index}: {error}"));
    geometry.add_line(id, [start, end]).map_err(err)?;
    if reference {
        geometry.set_curve_construction(&[id], true).map_err(err)?;
    }
    Ok(())
}

fn add_circles(
    geometry: &mut Sketch2D,
    points: &mut Vec<(SketchEntityId, [f64; 2])>,
    source: &Sketch,
    entity_ids: &mut RecipeIdAllocator,
) -> Result<(), PackageCodecError> {
    for circle in &source.circles {
        let Some(radius) = circle.radius.filter(|r| r.is_finite() && *r > 0.0) else {
            continue;
        };
        let center = find_or_insert_point(geometry, points, circle.center, entity_ids)?;
        let id = SketchEntityId(allocate_id(entity_ids, "circle")?);
        geometry.add_circle(id, center, radius).map_err(|error| {
            inventor_error(format!("Inventor circle {}: {error}", circle.index))
        })?;
    }
    Ok(())
}

fn add_arcs(
    geometry: &mut Sketch2D,
    points: &mut Vec<(SketchEntityId, [f64; 2])>,
    source: &Sketch,
    entity_ids: &mut RecipeIdAllocator,
    unsupported: &mut Vec<String>,
) -> Result<(), PackageCodecError> {
    for arc in &source.arcs {
        let center = find_or_insert_point(geometry, points, arc.center, entity_ids)?;
        let start = find_or_insert_point(geometry, points, arc.start, entity_ids)?;
        let end = find_or_insert_point(geometry, points, arc.end, entity_ids)?;
        let id = SketchEntityId(allocate_id(entity_ids, "arc")?);
        if let Err(error) = geometry.add_arc(id, center, [start, end], true) {
            unsupported.push(format!("arc {}: {error}", arc.index));
        }
    }
    Ok(())
}

fn record_unsupported_sketch_items(source: &Sketch, name: &str, unsupported: &mut Vec<String>) {
    let counts = [
        ("ellipses", source.ellipses.len()),
        ("splines", source.splines.len()),
        ("texts", source.texts.len()),
        ("patterns", source.patterns.len()),
        ("constraints", source.constraints.len()),
        ("dimensions", source.dimensions.len()),
    ];
    for (kind, count) in counts {
        if count > 0 {
            unsupported.push(format!("sketch {name:?}: {count} {kind}"));
        }
    }
}

fn find_or_insert_point(
    geometry: &mut Sketch2D,
    points: &mut Vec<(SketchEntityId, [f64; 2])>,
    pos: [f64; 2],
    entity_ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, PackageCodecError> {
    if let Some((id, _)) = points.iter().find(|(_, existing)| {
        (existing[0] - pos[0]).abs() <= POINT_MERGE_TOLERANCE
            && (existing[1] - pos[1]).abs() <= POINT_MERGE_TOLERANCE
    }) {
        return Ok(*id);
    }
    let id = SketchEntityId(allocate_id(entity_ids, "point")?);
    geometry
        .add_point(id, pos)
        .map_err(|error| inventor_error(format!("Inventor sketch point {pos:?}: {error}")))?;
    points.push((id, pos));
    Ok(id)
}

fn allocate_id(ids: &mut RecipeIdAllocator, kind: &str) -> Result<u64, PackageCodecError> {
    ids.allocate()
        .map_err(|error| inventor_error(format!("Inventor {kind} ID allocation: {error}")))
}

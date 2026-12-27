// SPDX-License-Identifier: GPL-2.0-only
//! Read point and line records from Inventor spatial sketches without changing the source.

use std::collections::BTreeMap;

#[cfg(not(target_arch = "wasm32"))]
use corliss::{
    Document, DocumentKind,
    grammar::{DecodeStatus, DecodedNode, FieldValue},
    model::{Model, Part, view::floats},
};

#[cfg(not(target_arch = "wasm32"))]
const POINT_3D: u32 = 0xCE52_DF3E;
#[cfg(not(target_arch = "wasm32"))]
const LINE_3D: u32 = 0x8EF0_6C89;

/// A point and its segment-local identity in an Inventor document.
#[derive(Clone, Debug, PartialEq)]
pub struct InventorSpatialPoint {
    pub node: usize,
    pub position_cm: [f64; 3],
}

/// A line whose endpoints reference points in the same spatial sketch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventorSpatialLine {
    pub node: usize,
    pub endpoints: [usize; 2],
}

/// The recognized point and line records of one spatial sketch.
#[derive(Clone, Debug, PartialEq)]
pub struct InventorSpatialSketch {
    pub node: usize,
    pub name: Option<String>,
    pub points: Vec<InventorSpatialPoint>,
    pub lines: Vec<InventorSpatialLine>,
}

/// Read recognized spatial points and lines without interpreting other sketch entity types.
/// Example: `let sketches = read_inventor_spatial_lines_and_points(&bytes)?;`.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_inventor_spatial_lines_and_points(
    bytes: &[u8],
) -> Result<Vec<InventorSpatialSketch>, String> {
    let document =
        Document::from_bytes(bytes).map_err(|error| format!("Inventor document: {error}"))?;
    if document.kind() != Some(DocumentKind::Part) {
        return Err(format!(
            "Inventor document kind {:?}: expected a part",
            document.kind()
        ));
    }
    let model = Model::load(&document).map_err(|error| format!("Inventor part model: {error}"))?;
    let part = Part::new(&model).map_err(|error| format!("Inventor part: {error}"))?;
    collect_spatial_geometry(&part)
}

/// Read recognized spatial points and lines without interpreting other sketch entity types.
/// Example: `let sketches = read_inventor_spatial_lines_and_points(&bytes)?;`.
#[cfg(target_arch = "wasm32")]
pub fn read_inventor_spatial_lines_and_points(
    _bytes: &[u8],
) -> Result<Vec<InventorSpatialSketch>, String> {
    Err(
        "Inventor document import: unsupported on wasm32 until upstream corliss adopts web-time"
            .into(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn collect_spatial_geometry(part: &Part<'_>) -> Result<Vec<InventorSpatialSketch>, String> {
    let mut sketches = BTreeMap::<usize, InventorSpatialSketch>::new();
    for (node, geometry) in part.view().nodes() {
        if matches!(geometry.type_id.0, POINT_3D | LINE_3D) {
            append_sketch_node(part, &mut sketches, node, geometry)?;
        }
    }
    for sketch in sketches.values() {
        validate_endpoints(sketch)?;
    }
    Ok(sketches.into_values().collect())
}

#[cfg(not(target_arch = "wasm32"))]
fn append_sketch_node(
    part: &Part<'_>,
    sketches: &mut BTreeMap<usize, InventorSpatialSketch>,
    node: usize,
    geometry: &DecodedNode,
) -> Result<(), String> {
    require_complete_node(geometry, node)?;
    let Some(owner) = spatial_owner(geometry, node)? else {
        return Ok(());
    };
    require_sketch_owner(part, node, owner)?;
    let sketch = sketches
        .entry(owner)
        .or_insert_with(|| new_spatial_sketch(part, owner));
    append_geometry(sketch, geometry, node)
}

#[cfg(not(target_arch = "wasm32"))]
fn new_spatial_sketch(part: &Part<'_>, owner: usize) -> InventorSpatialSketch {
    InventorSpatialSketch {
        node: owner,
        name: part.name(owner),
        points: Vec::new(),
        lines: Vec::new(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn spatial_owner(geometry: &DecodedNode, node: usize) -> Result<Option<usize>, String> {
    match geometry.get("sketch") {
        Some(FieldValue::Ref(owner, _)) => Ok(owner.index()),
        value => Err(format!(
            "Inventor spatial node {node} sketch reference {value:?}: expected a node reference"
        )),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn require_complete_node(geometry: &DecodedNode, node: usize) -> Result<(), String> {
    if geometry.status != DecodeStatus::Full {
        return Err(format!(
            "Inventor spatial node {node}: expected complete decoding, got {:?}",
            geometry.status
        ));
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn require_sketch_owner(part: &Part<'_>, node: usize, owner: usize) -> Result<(), String> {
    if part.view().node(owner).is_none() {
        return Err(format!(
            "Inventor spatial node {node} owner {owner}: expected an existing sketch node"
        ));
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn append_geometry(
    sketch: &mut InventorSpatialSketch,
    geometry: &DecodedNode,
    node: usize,
) -> Result<(), String> {
    if geometry.type_id.0 == POINT_3D {
        sketch.points.push(read_spatial_point(geometry, node)?);
    } else {
        sketch.lines.push(read_spatial_line(geometry, node)?);
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_spatial_point(geometry: &DecodedNode, node: usize) -> Result<InventorSpatialPoint, String> {
    let values = floats(geometry, "pos");
    let position_cm: [f64; 3] = values.try_into().map_err(|values: Vec<f64>| {
        format!("Inventor spatial point {node} position {values:?}: expected three coordinates")
    })?;
    if !position_cm.iter().all(|value| value.is_finite()) {
        return Err(format!(
            "Inventor spatial point {node} position {position_cm:?}: expected finite coordinates"
        ));
    }
    Ok(InventorSpatialPoint { node, position_cm })
}

#[cfg(not(target_arch = "wasm32"))]
fn read_spatial_line(geometry: &DecodedNode, node: usize) -> Result<InventorSpatialLine, String> {
    let Some(FieldValue::List(points)) = geometry.get("points") else {
        return Err(format!(
            "Inventor spatial line {node}: expected a point reference list"
        ));
    };
    if points.elements.len() != 2 {
        return Err(format!(
            "Inventor spatial line {node} has {} endpoints: expected two",
            points.elements.len()
        ));
    }
    let first = endpoint_reference(&points.elements[0], node)?;
    let second = endpoint_reference(&points.elements[1], node)?;
    Ok(InventorSpatialLine {
        node,
        endpoints: [first, second],
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn endpoint_reference(fields: &[corliss::grammar::Field], node: usize) -> Result<usize, String> {
    match fields {
        [field] => match field.value {
            FieldValue::Ref(reference, _) => reference.index(),
            _ => None,
        },
        _ => None,
    }
    .ok_or_else(|| format!("Inventor spatial line {node} endpoint {fields:?}: expected one non-null point reference"))
}

fn validate_endpoints(sketch: &InventorSpatialSketch) -> Result<(), String> {
    for line in &sketch.lines {
        for endpoint in line.endpoints {
            if !sketch.points.iter().any(|point| point.node == endpoint) {
                return Err(format!(
                    "Inventor spatial line {} endpoint {endpoint}: expected a point in sketch {}",
                    line.node, sketch.node
                ));
            }
        }
    }
    Ok(())
}

/// Project recognized Inventor points and lines with document-reserved entity identities.
/// Example: `project_inventor_point_and_line_sketch(id, &source, &units, &mut ids)?`.
/// This does not establish that the source sketch has no other entity types.
pub fn project_inventor_point_and_line_sketch(
    id: crate::document_sketch::DocumentSketchId,
    source: &InventorSpatialSketch,
    units: &crate::units::UnitsOfMeasure,
    ids: &mut crate::identity::RecipeIdAllocator,
) -> Result<crate::spatial_sketch::SpatialSketch, String> {
    validate_endpoints(source)?;
    let mut mapping = BTreeMap::new();
    let points = project_spatial_points(&source.points, units, &mut mapping, ids)?;
    let lines = project_spatial_lines(&source.lines, &mut mapping, ids)?;
    crate::spatial_sketch::SpatialSketch::from_point_line_coords(
        id,
        source.name.clone(),
        points,
        lines,
    )
}

fn project_spatial_points(
    source_points: &[InventorSpatialPoint],
    units: &crate::units::UnitsOfMeasure,
    mapping: &mut BTreeMap<usize, crate::sketch::SketchEntityId>,
    ids: &mut crate::identity::RecipeIdAllocator,
) -> Result<Vec<(crate::sketch::SketchEntityId, [f64; 3])>, String> {
    source_points
        .iter()
        .map(|point| {
            let id = reserve_node(mapping, point.node, ids)?;
            Ok((id, point.position_cm.map(|c| c / units.working_scale())))
        })
        .collect()
}

type SpatialLineEntry = (
    crate::sketch::SketchEntityId,
    [crate::sketch::SketchEntityId; 2],
);

fn project_spatial_lines(
    source_lines: &[InventorSpatialLine],
    mapping: &mut BTreeMap<usize, crate::sketch::SketchEntityId>,
    ids: &mut crate::identity::RecipeIdAllocator,
) -> Result<Vec<SpatialLineEntry>, String> {
    source_lines
        .iter()
        .map(|line| {
            let endpoints = [
                mapped_point(mapping, line.endpoints[0])?,
                mapped_point(mapping, line.endpoints[1])?,
            ];
            let id = reserve_node(mapping, line.node, ids)?;
            Ok((id, endpoints))
        })
        .collect()
}

fn reserve_node(
    mapping: &mut BTreeMap<usize, crate::sketch::SketchEntityId>,
    node: usize,
    ids: &mut crate::identity::RecipeIdAllocator,
) -> Result<crate::sketch::SketchEntityId, String> {
    if mapping.contains_key(&node) {
        return Err(format!(
            "Inventor geometry node {node}: expected a unique node identity"
        ));
    }
    let id = crate::sketch::SketchEntityId(ids.allocate().map_err(|error| {
        format!("Inventor geometry node {node}: expected an available document entity ID: {error}")
    })?);
    mapping.insert(node, id);
    Ok(id)
}

fn mapped_point(
    mapping: &BTreeMap<usize, crate::sketch::SketchEntityId>,
    node: usize,
) -> Result<crate::sketch::SketchEntityId, String> {
    mapping.get(&node).copied().ok_or_else(|| {
        format!("Inventor endpoint node {node}: expected a point in the same spatial sketch")
    })
}

#[cfg(test)]
#[path = "inventor_spatial_tests.rs"]
mod tests;

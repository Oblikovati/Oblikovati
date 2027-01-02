// SPDX-License-Identifier: GPL-2.0-only
//! The fillet and the chamfer of `sketch.addEntity`. They use the corner tools of the sketch.

use super::{sketch::sketch_err, sketch_entity_input::size_cm};
use oblikovati_api::wire::{AddSketchEntityArgs, AddSketchEntityResult};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchToolKind, SketchToolSlice};
use std::collections::BTreeMap;

/// Blend the corner of the two referenced lines.
pub(super) fn add_corner(
    doc: &mut PartDocument,
    geometry: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let blend = apply_corner_tool(doc, geometry, args)?;
    Ok(AddSketchEntityResult {
        entity_id: blend,
        kind: args.kind.clone(),
        point_i_ds: Some(blend_points(geometry, SketchEntityId(blend))?),
        ..Default::default()
    })
}

fn apply_corner_tool(
    doc: &mut PartDocument,
    geometry: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<u64, DomainError> {
    let tool = match args.kind.as_str() {
        "fillet" => SketchToolKind::Fillet,
        _ => SketchToolKind::Chamfer,
    };
    let values = corner_values(doc, args)?;
    let (made, _) = doc.edit_sketches_and_parameters(|_, parameters, ids, _| {
        SketchToolSlice::new(tool).edit_sketch(&values, geometry, parameters, ids, None)
    })?;
    made.first()
        .copied()
        .ok_or_else(|| sketch_err(format!("{}: expected a new blend curve", args.kind)))
}

fn corner_values(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<BTreeMap<String, PanelValue>, DomainError> {
    let refs = corner_refs(args)?;
    let lines = PanelValue::Selection(refs.iter().map(u64::to_string).collect());
    let mut values = BTreeMap::from([("entities".to_owned(), lines)]);
    size_cm(doc, "radius", &args.radius)?;
    values.insert("primary".into(), PanelValue::Text(args.radius.clone()));
    // An empty second distance is equal to the first.
    if args.kind == "chamfer" && !args.distance2.trim().is_empty() {
        size_cm(doc, "distance2", &args.distance2)?;
        values.insert("secondary".into(), PanelValue::Text(args.distance2.clone()));
    }
    Ok(values)
}

fn corner_refs(args: &AddSketchEntityArgs) -> Result<&[u64], DomainError> {
    let refs = args.entity_refs.as_deref().unwrap_or_default();
    if refs.len() != 2 {
        let expected = "expected the ids of the two curves that meet at the corner";
        return Err(sketch_err(format!(
            "{} entityRefs {refs:?}: {expected}",
            args.kind
        )));
    }
    Ok(refs)
}

fn blend_points(geometry: &Sketch2D, blend: SketchEntityId) -> Result<Vec<u64>, DomainError> {
    if let Ok(line) = geometry.line(blend) {
        return Ok(line.endpoints.map(|point| point.0).to_vec());
    }
    let arc = geometry.arc(blend).map_err(sketch_err)?;
    Ok([arc.center, arc.start, arc.end]
        .map(|point| point.0)
        .to_vec())
}

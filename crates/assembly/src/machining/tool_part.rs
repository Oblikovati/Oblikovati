// SPDX-License-Identifier: GPL-2.0-only
//! The tool of an assembly feature as evaluated parts in the frame of the assembly.

use super::{
    sketch_tool::SketchSource,
    step::{DressUp, PlacedTool, Work},
};
use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    eval::EvaluatedOccurrence,
    positioning::vector::{any_across, cross},
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

pub(super) type ToolBuild = Result<Arc<EvaluatedPart>, String>;

/// The inputs of a tool. The same inputs give the same tool.
struct MadeFrom {
    op: StoredAssemblyFeatureOp,
    sketch: Option<SketchSource>,
}

impl MadeFrom {
    fn is_same(&self, other: &Self) -> bool {
        let sketches_agree = match (&self.sketch, &other.sketch) {
            (Some(one), Some(two)) => one.is_same(two),
            (None, None) => true,
            _ => false,
        };
        sketches_agree && self.op == other.op
    }

    fn tool(&self) -> ToolBuild {
        match &self.sketch {
            Some(sketch) => sketch.tool(&self.op),
            None => solid(&self.op),
        }
    }
}

/// The evaluated tool of each feature.
#[derive(Default)]
pub(super) struct ToolParts(BTreeMap<u64, (MadeFrom, Arc<EvaluatedPart>)>);

impl ToolParts {
    /// The work of the feature in the frame of the assembly.
    pub(super) fn work_of(
        &mut self,
        feature: u64,
        op: &StoredAssemblyFeatureOp,
        (doc, placed): (&AssemblyDocument, &[EvaluatedOccurrence]),
    ) -> Result<Work, String> {
        if let Some(work) = dress_up(op) {
            return Ok(work);
        }
        let tools = match op {
            StoredAssemblyFeatureOp::ProxyCut { source, .. } => proxy(*source, placed)?,
            _ => vec![in_assembly(&self.made(feature, op, doc)?)],
        };
        Ok(Work::Tools {
            operation: operation(op).to_owned(),
            tools,
        })
    }

    fn made(
        &mut self,
        feature: u64,
        op: &StoredAssemblyFeatureOp,
        doc: &AssemblyDocument,
    ) -> ToolBuild {
        let made_from = MadeFrom {
            op: op.clone(),
            sketch: SketchSource::of(doc, op)?,
        };
        if let Some((last, part)) = self.0.get(&feature)
            && last.is_same(&made_from)
        {
            return Ok(Arc::clone(part));
        }
        let part = made_from.tool()?;
        let _ = self.0.insert(feature, (made_from, Arc::clone(&part)));
        Ok(part)
    }
}

fn dress_up(op: &StoredAssemblyFeatureOp) -> Option<Work> {
    let (change, references) = dress_up_parts(op)?;
    // A key names the part and not the placed component, thus each copy of the part has it.
    let keys: BTreeSet<&String> = references.iter().map(|(_, key)| key).collect();
    Some(Work::DressUp {
        change,
        references: keys.into_iter().cloned().collect(),
    })
}

fn dress_up_parts(op: &StoredAssemblyFeatureOp) -> Option<(DressUp, &[(u64, String)])> {
    use StoredAssemblyFeatureOp as Op;
    Some(match op {
        Op::Fillet { radius, edges } => (DressUp::Fillet { radius: *radius }, edges),
        Op::Chamfer { distance, edges } => (
            DressUp::Chamfer {
                distance: *distance,
            },
            edges,
        ),
        Op::MoveFace { faces, translation } => (
            DressUp::MoveFaces {
                translation: *translation,
            },
            faces,
        ),
        _ => return None,
    })
}

fn operation(op: &StoredAssemblyFeatureOp) -> &str {
    match op {
        StoredAssemblyFeatureOp::BoxCut { operation, .. }
        | StoredAssemblyFeatureOp::Extrude { operation, .. }
        | StoredAssemblyFeatureOp::Revolve { operation, .. }
        | StoredAssemblyFeatureOp::Sweep { operation, .. }
        | StoredAssemblyFeatureOp::ProxyCut { operation, .. } => operation,
        _ => "difference",
    }
}

fn in_assembly(part: &Arc<EvaluatedPart>) -> PlacedTool {
    PlacedTool {
        part: Arc::clone(part),
        pose: IDENTITY,
    }
}

/// Another component is the tool, at its present place.
fn proxy(source: u64, placed: &[EvaluatedOccurrence]) -> Result<Vec<PlacedTool>, String> {
    let parts = placed.iter();
    let parts = parts.filter(|occurrence| occurrence.occurrence_path.first() == Some(&source));
    let tools: Vec<_> = parts
        .map(|occurrence| PlacedTool {
            part: Arc::clone(&occurrence.part),
            pose: occurrence.world_transform,
        })
        .collect();
    match tools.is_empty() {
        true => Err(format!(
            "tool component {source}: expected an active component with a part"
        )),
        false => Ok(tools),
    }
}

fn solid(op: &StoredAssemblyFeatureOp) -> ToolBuild {
    match op {
        StoredAssemblyFeatureOp::BoxCut {
            tool_min, tool_max, ..
        } => {
            let size = std::array::from_fn(|axis| tool_max[axis] - tool_min[axis]);
            block(*tool_min, size)
        }
        StoredAssemblyFeatureOp::Hole {
            origin,
            axis,
            diameter,
            depth,
        } => cylinder((*origin, *axis), *diameter / 2.0, *depth),
        _ => Err("the tool of a feature: expected a box cut or a hole".into()),
    }
}

fn block(corner: [f64; 3], [x, y, z]: [f64; 3]) -> ToolBuild {
    let mut outline = Sketch2D::default();
    let corners = [[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]];
    for (id, at) in (1..).zip(corners) {
        let added = outline.add_point(SketchEntityId(id), at);
        added.map_err(|cause| cause.to_string())?;
    }
    for (id, ends) in (5..).zip([[1, 2], [2, 3], [3, 4], [4, 1]]) {
        let added = outline.add_line(SketchEntityId(id), ends.map(SketchEntityId));
        added.map_err(|cause| cause.to_string())?;
    }
    extruded((corner, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), outline, z)
}

/// The cylinder goes from `center` along the unit vector `axis`.
fn cylinder((center, axis): ([f64; 3], [f64; 3]), radius: f64, depth: f64) -> ToolBuild {
    let mut outline = Sketch2D::default();
    let middle = SketchEntityId(1);
    let added = outline.add_point(middle, [0.0, 0.0]);
    let added = added.and_then(|()| outline.add_circle(SketchEntityId(2), middle, radius));
    added.map_err(|cause| cause.to_string())?;
    let across = any_across(axis);
    extruded((center, across, cross(axis, across)), outline, depth)
}

/// The tool is an ordinary part, thus it has the exact geometry of an extrusion.
fn extruded(
    (origin, x, y): ([f64; 3], [f64; 3], [f64; 3]),
    outline: Sketch2D,
    depth: f64,
) -> ToolBuild {
    let id = DocumentId::new(1).map_err(|cause| cause.to_string())?;
    let mut part = PartDocument::new(id, "Tool");
    let plane = SketchPlane::new(origin, x, y, Default::default());
    let plane = plane.map_err(|cause| cause.to_string())?;
    let added = part.add_sketch("Outline", plane, outline);
    let _ = added.map_err(|cause| cause.to_string())?;
    let args = json!({"sketchIndex": 0, "distance": format!("{depth} cm")});
    evaluated(part, "extrude", args)
}

/// Add the one feature of the tool, and evaluate the tool.
#[allow(clippy::arc_with_non_send_sync)]
pub(super) fn evaluated(mut part: PartDocument, kind: &str, args: Value) -> ToolBuild {
    let mut service = PartEvaluationService::new();
    let request = json!({"kind": kind, "args": args}).to_string();
    let added =
        PartFeatureSlice::dispatch_wire(&mut part, &mut service, METHOD_FEATURES_ADD, &request);
    let _ = added.map_err(|cause| cause.to_string())?;
    let evaluated = service.evaluate(&mut part);
    evaluated.map(Arc::new).map_err(|cause| cause.to_string())
}

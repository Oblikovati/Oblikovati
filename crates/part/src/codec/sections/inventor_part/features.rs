// SPDX-License-Identifier: GPL-2.0-only
//! Project supported Corliss part features (extrusions) into document feature sequences.

use super::super::PackageCodecError;
use super::inventor_error;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    feature::{
        AuthoredFeature, FeatureId, FeatureSequence,
        sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
        work_geometry::DatumLength,
        work_plane::WorkPlaneDefinition,
    },
    identity::RecipeIdAllocator,
    sketch::{Sketch2D, SketchEntityId},
};
use corliss::model::part::{FeatureExtent, FeatureExtrusion, FeatureKind, FeatureOperation, Part};
use std::collections::BTreeMap;

struct FeatureProjectionCtx<'a> {
    doc_sketches: &'a DocumentSketches,
    sketch_by_name: &'a BTreeMap<String, DocumentSketchId>,
    program: &'a mut FeatureSequence<WorkPlaneDefinition>,
    feature_ids: &'a mut RecipeIdAllocator,
    unsupported: &'a mut Vec<String>,
}

pub(super) fn project_part_features(
    part: &Part<'_>,
    doc_sketches: &DocumentSketches,
    sketch_by_name: &BTreeMap<String, DocumentSketchId>,
    program: &mut FeatureSequence<WorkPlaneDefinition>,
    feature_ids: &mut RecipeIdAllocator,
    unsupported: &mut Vec<String>,
) -> Result<(), PackageCodecError> {
    let mut ctx = FeatureProjectionCtx {
        doc_sketches,
        sketch_by_name,
        program,
        feature_ids,
        unsupported,
    };
    for feature in part.features() {
        let name = feature
            .name
            .clone()
            .unwrap_or_else(|| format!("Feature{}", feature.index));
        match &feature.kind {
            FeatureKind::Extrusion(ext) => project_extrusion(&name, ext, &mut ctx)?,
            _ => ctx
                .unsupported
                .push(format!("feature {name:?} ({})", feature.kind.type_name())),
        }
    }
    Ok(())
}

fn project_extrusion(
    name: &str,
    ext: &FeatureExtrusion,
    ctx: &mut FeatureProjectionCtx<'_>,
) -> Result<(), PackageCodecError> {
    record_unsupported_extrusion_options(name, ext, ctx.unsupported);
    let Some(sketch_id) = resolve_profile_sketch(name, ext, ctx.sketch_by_name, ctx.unsupported)
    else {
        return Ok(());
    };
    let Some(prism) = build_extrusion_prism(name, ext, sketch_id, ctx)? else {
        return Ok(());
    };
    append_extrusion_feature(name, prism, ctx.program, ctx.feature_ids)
}

fn build_extrusion_prism(
    name: &str,
    ext: &FeatureExtrusion,
    sketch_id: DocumentSketchId,
    ctx: &mut FeatureProjectionCtx<'_>,
) -> Result<Option<SketchPrismDefinition>, PackageCodecError> {
    let placed = ctx
        .doc_sketches
        .get(sketch_id)
        .map_err(|e| inventor_error(format!("Inventor extrusion {name:?}: {e}")))?;
    let Some(selection) = build_closed_loop_selection(placed.geometry()) else {
        ctx.unsupported
            .push(format!("extrusion {name:?}: no closed profile loop"));
        return Ok(None);
    };
    let normal = placed
        .plane(None)
        .map_err(|e| inventor_error(format!("Inventor extrusion {name:?}: {e}")))?
        .normal();
    let Some(disp) = compute_displacement(name, ext, normal, ctx.unsupported) else {
        return Ok(None);
    };
    SketchPrismDefinition::new(sketch_id, selection, disp)
        .map(Some)
        .map_err(|e| inventor_error(format!("Inventor extrusion {name:?}: {e}")))
}

fn append_extrusion_feature(
    name: &str,
    prism: SketchPrismDefinition,
    program: &mut FeatureSequence<WorkPlaneDefinition>,
    feature_ids: &mut RecipeIdAllocator,
) -> Result<(), PackageCodecError> {
    let reads = prism.source_reads();
    let id = FeatureId(
        feature_ids
            .allocate()
            .map_err(|e| inventor_error(format!("Inventor feature {name:?} ID: {e}")))?,
    );
    program
        .append(AuthoredFeature::new(
            id,
            name,
            WorkPlaneDefinition::SketchPrism(Box::new(prism)),
            reads,
        ))
        .map(|_| ())
        .map_err(|e| inventor_error(format!("Inventor extrusion {name:?}: {e}")))
}

fn resolve_profile_sketch(
    name: &str,
    ext: &FeatureExtrusion,
    sketch_by_name: &BTreeMap<String, DocumentSketchId>,
    unsupported: &mut Vec<String>,
) -> Option<DocumentSketchId> {
    let sketch_name = ext
        .profile
        .as_ref()
        .and_then(|profile| profile.sketch.as_deref())?;
    let found = sketch_by_name.get(sketch_name).copied();
    if found.is_none() {
        unsupported.push(format!(
            "extrusion {name:?}: profile sketch {sketch_name:?} not found"
        ));
    }
    found
}

fn compute_displacement(
    name: &str,
    ext: &FeatureExtrusion,
    fallback_normal: [f64; 3],
    unsupported: &mut Vec<String>,
) -> Option<[DatumLength; 3]> {
    let distance = ext.distance.as_ref().and_then(|param| param.value)?;
    if !distance.is_finite() || distance.abs() <= crate::tolerances::SINGULARITY_TOL {
        unsupported.push(format!(
            "extrusion {name:?}: non-positive distance {distance}"
        ));
        return None;
    }
    let raw_dir = ext
        .direction
        .as_deref()
        .and_then(|v| <[f64; 3]>::try_from(v).ok())
        .unwrap_or(fallback_normal);
    let len = (raw_dir[0] * raw_dir[0] + raw_dir[1] * raw_dir[1] + raw_dir[2] * raw_dir[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        unsupported.push(format!(
            "extrusion {name:?}: degenerate direction {raw_dir:?}"
        ));
        return None;
    }
    let sign = if ext.flipped == Some(true) { -1.0 } else { 1.0 };
    let scale = sign * distance / len;
    Some([
        DatumLength::Constant(raw_dir[0] * scale),
        DatumLength::Constant(raw_dir[1] * scale),
        DatumLength::Constant(raw_dir[2] * scale),
    ])
}

fn record_unsupported_extrusion_options(
    name: &str,
    ext: &FeatureExtrusion,
    unsupported: &mut Vec<String>,
) {
    let ok_op = matches!(
        ext.operation,
        None | Some(FeatureOperation::Join) | Some(FeatureOperation::NewSolid)
    );
    if !ok_op {
        unsupported.push(format!("extrusion {name:?}: operation {:?}", ext.operation));
    }
    if !matches!(ext.extent, None | Some(FeatureExtent::Distance)) {
        unsupported.push(format!("extrusion {name:?}: extent {:?}", ext.extent));
    }
    let has_taper = ext
        .taper
        .as_ref()
        .and_then(|p| p.value)
        .is_some_and(|v| v.abs() > crate::tolerances::DIRECTION_TOL);
    if has_taper {
        unsupported.push(format!("extrusion {name:?}: non-zero taper"));
    }
    if ext.symmetric == Some(true) || ext.direction_b.is_some() {
        unsupported.push(format!(
            "extrusion {name:?}: symmetric or two-direction extent"
        ));
    }
}

fn build_closed_loop_selection(geometry: &Sketch2D) -> Option<SketchPrismSelection> {
    let lines: Vec<_> = geometry
        .lines()
        .iter()
        .filter(|line| !geometry.is_construction(line.id).unwrap_or(false))
        .map(|line| (line.id, line.endpoints))
        .collect();
    if let Some(outer) = chain_closed_line_loop(&lines) {
        return Some(SketchPrismSelection {
            outer,
            holes: vec![],
        });
    }
    let circle = geometry
        .circles()
        .iter()
        .find(|c| !geometry.is_construction(c.id).unwrap_or(false))?;
    let curve = SketchDirectedCurve {
        curve: circle.id,
        reversed: false,
    };
    Some(SketchPrismSelection {
        outer: vec![curve],
        holes: vec![],
    })
}

fn chain_closed_line_loop(
    lines: &[(SketchEntityId, [SketchEntityId; 2])],
) -> Option<Vec<SketchDirectedCurve>> {
    let &(first_id, [start, mut current]) = lines.first()?;
    let mut used = vec![false; lines.len()];
    used[0] = true;
    let mut loop_curves = vec![SketchDirectedCurve {
        curve: first_id,
        reversed: false,
    }];
    while current != start {
        let next = lines
            .iter()
            .enumerate()
            .find(|(idx, (_, ends))| !used[*idx] && (ends[0] == current || ends[1] == current));
        let (idx, &(id, ends)) = next?;
        used[idx] = true;
        let reversed = ends[1] == current;
        current = if reversed { ends[0] } else { ends[1] };
        loop_curves.push(SketchDirectedCurve {
            curve: id,
            reversed,
        });
    }
    (loop_curves.len() >= 3).then_some(loop_curves)
}

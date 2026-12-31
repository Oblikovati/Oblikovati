// SPDX-License-Identifier: GPL-2.0-only
//! A free curve as the target of Symmetry Plane Align (#4405).
use super::{
    super::{
        source_args::{SourceArgs, finalize_from_sources},
        symmetric_fillet::bounds_a_face,
    },
    CURVE_END, EDGE, ENDS, TARGET,
};
use crate::{
    feature::surfacing_feature::{
        SurfacingEvalOptions, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        spec::prelude::*,
        wire_surfacing_refs::{ResolvedCurveInput, resolve_curve_input},
    },
    surfacing::{align_rebuild::SymmetryAlign, blend_curve::CurveEnd},
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;

/// The API name of an end.
pub(in super::super) const fn end_name(end: CurveEnd) -> &'static str {
    match end {
        CurveEnd::Start => ENDS[0].1,
        CurveEnd::End => ENDS[1].1,
    }
}

/// The curve that `target` names. An edge of a surface is not a curve that can change alone.
pub(super) fn free_curve(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    target: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let curve = resolve_curve_input(doc, eval, target, label)?;
    let part = eval.evaluate(doc)?;
    let reference = curve.geom_ref.as_ref();
    match reference.is_some_and(|it| bounds_a_face(&part, it)) {
        true => Err(wire_err(
            label,
            "a surface or a free curve, got an edge of a surface: select the surface, and give \
             the side in edgeKey",
        )),
        false => Ok(curve),
    }
}

/// Align one end of `curve`, in the place of the curve.
pub(super) fn add_aligned_curve(
    part: (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
    curve: ResolvedCurveInput,
    (align, plane): (SymmetryAlign, SurfacingGeometryRef),
) -> AddedFeature {
    refuse_side(source)?;
    let refs = curve_refs(curve.geom_ref, plane);
    let op = SurfacingOperation::SymmetryAlignCurve {
        base_curve: curve.curve,
        end: read_end(source)?,
        align,
    };
    let options = (None, SurfacingEvalOptions::default());
    finalize_from_sources(part, source.kind, op, refs, options)
}

fn curve_refs(
    curve: Option<SurfacingGeometryRef>,
    plane: SurfacingGeometryRef,
) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: curve.into_iter().collect(),
        face_refs: vec![plane],
        ..Default::default()
    }
}

/// A curve has ends and no sides.
fn refuse_side(source: SourceArgs<'_>) -> Result<(), DomainError> {
    refuse_given(source, EDGE, "no side", "a curve")
}

fn read_end(source: SourceArgs<'_>) -> Result<Option<CurveEnd>, DomainError> {
    if source.text(CURVE_END).is_none() {
        return Ok(None);
    }
    let name = source.choice(CURVE_END, &ENDS)?;
    let ends = [CurveEnd::Start, CurveEnd::End];
    Ok(ends.into_iter().find(|end| end_name(*end) == name))
}

/// A surface has sides and no ends.
pub(super) fn refuse_end(source: SourceArgs<'_>) -> Result<(), DomainError> {
    refuse_given(source, CURVE_END, "no end", "a surface")
}

fn refuse_given(
    source: SourceArgs<'_>,
    key: &str,
    expected: &str,
    target: &str,
) -> Result<(), DomainError> {
    match source.text(key) {
        None => Ok(()),
        Some(given) => Err(wire_err(
            format!("{} {given:?}", source.label(key)),
            format!("{expected}, because {TARGET} is {target}"),
        )),
    }
}

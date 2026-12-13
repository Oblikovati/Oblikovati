// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for modify and refine
//! surfacing slices (`SurfaceFillet`, `Trim`, `Extend`, `AlignSurface`, `RebuildSurface`,
//! `FairSurface`).

use super::edits::{edit_scalar_cm, rebuild_surfacing};
use crate::{
    feature::{
        extend_surface::{ExtendSurfaceDefinition, ExtendSurfaceExtent},
        surface_trim::{SurfaceTrimDefinition, SurfaceTrimSide},
        surfacing_feature::SurfacingOperation,
    },
    features::spec::prelude::*,
    surfacing::{align_rebuild::AlignSurfaceOptions, trim_extend::TrimKeepRegion},
};

pub(super) fn fillet_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::SurfaceFillet { spec } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Radius", "cm", spec.radius)]
}

pub(super) fn fillet_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "surfaceFillet.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("surfaceFillet.edit", "SurfaceFillet definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::SurfaceFillet { spec } = &mut op {
        spec.radius = val;
    }
    rebuild_surfacing(s, op, "surfaceFillet.edit")
}

pub(super) fn trim_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::Surfacing(s) => surfacing_trim_scalars(s.operation()),
        PartFeatureDefinition::SurfaceTrim(t) => {
            let code = if t.recipe().remove_side == SurfaceTrimSide::Positive {
                0.0
            } else {
                1.0
            };
            vec![scalar(0, "Remove Side", "ul", code)]
        }
        _ => Vec::new(),
    }
}

fn surfacing_trim_scalars(op: &SurfacingOperation) -> Vec<FeatureScalar> {
    let SurfacingOperation::TrimSurface { keep, .. } = op else {
        return Vec::new();
    };
    let code = match keep {
        TrimKeepRegion::KeepInside => 0.0,
        TrimKeepRegion::KeepOutside => 1.0,
        TrimKeepRegion::Divide => 2.0,
    };
    vec![scalar(0, "Trim Mode", "ul", code)]
}

pub(super) fn trim_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let code = edit_scalar_cm(doc, req, "trim.edit")?.round() as i64;
    match current {
        PartFeatureDefinition::Surfacing(s) => edit_trim_surfacing(s, code),
        PartFeatureDefinition::SurfaceTrim(t) => edit_native_trim(t),
        _ => Err(wire_err("trim.edit", "Trim definition")),
    }
}

fn edit_trim_surfacing(
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
    code: i64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::TrimSurface { keep, .. } = &mut op {
        *keep = match code {
            0 => TrimKeepRegion::KeepInside,
            2 => TrimKeepRegion::Divide,
            _ => TrimKeepRegion::KeepOutside,
        };
    }
    rebuild_surfacing(s, op, "trim.edit")
}

fn edit_native_trim(t: &SurfaceTrimDefinition) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = t.recipe();
    recipe.remove_side = recipe.remove_side.opposite();
    let def = SurfaceTrimDefinition::from_recipe(recipe).map_err(|e| wire_err("trim.edit", e))?;
    Ok(PartFeatureDefinition::SurfaceTrim(Box::new(def)))
}

pub(super) fn extend_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::Surfacing(s) => match s.operation() {
            SurfacingOperation::ExtendSurface { distance, .. } => {
                vec![scalar(0, "Distance", "cm", distance.unwrap_or(1.0))]
            }
            _ => Vec::new(),
        },
        PartFeatureDefinition::ExtendSurface(e) => {
            let d = e.recipe().extent.distance_cm().unwrap_or(1.0);
            vec![scalar(0, "Distance", "cm", d)]
        }
        _ => Vec::new(),
    }
}

pub(super) fn extend_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "extend.edit")?;
    match current {
        PartFeatureDefinition::Surfacing(s) => edit_extend_surfacing(s, val),
        PartFeatureDefinition::ExtendSurface(e) => edit_native_extend(e, val),
        _ => Err(wire_err("extend.edit", "Extend definition")),
    }
}

fn edit_extend_surfacing(
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::ExtendSurface {
        distance, percent, ..
    } = &mut op
    {
        (*distance, *percent) = (Some(val), None);
    }
    rebuild_surfacing(s, op, "extend.edit")
}

fn edit_native_extend(
    e: &ExtendSurfaceDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = e.recipe();
    recipe.extent = ExtendSurfaceExtent::Distance(val);
    let def =
        ExtendSurfaceDefinition::from_recipe(recipe).map_err(|err| wire_err("extend.edit", err))?;
    Ok(PartFeatureDefinition::ExtendSurface(Box::new(def)))
}

pub(super) fn align_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::AlignSurface { options, .. } = s.operation() else {
        return Vec::new();
    };
    let scale = options.map_or(1.0, |o| o.tangent_scale);
    vec![scalar(0, "Tangent Scale", "ul", scale)]
}

pub(super) fn align_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "alignSurface.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("alignSurface.edit", "AlignSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::AlignSurface { options, .. } = &mut op {
        let opts = options.get_or_insert_with(AlignSurfaceOptions::default);
        opts.tangent_scale = val;
    }
    rebuild_surfacing(s, op, "alignSurface.edit")
}

pub(super) fn rebuild_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::RebuildSurface { u_spans, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Spans U", "ul", *u_spans as f64)]
}

pub(super) fn rebuild_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let spans = (edit_scalar_cm(doc, req, "rebuildSurface.edit")?.round() as usize).max(1);
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("rebuildSurface.edit", "RebuildSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::RebuildSurface { u_spans, .. } = &mut op {
        *u_spans = spans;
    }
    rebuild_surfacing(s, op, "rebuildSurface.edit")
}

pub(super) fn fair_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::FairSurface {
        smoothing_factor, ..
    } = s.operation()
    else {
        return Vec::new();
    };
    vec![scalar(0, "Smoothing Factor", "ul", *smoothing_factor)]
}

pub(super) fn fair_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "fairSurface.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("fairSurface.edit", "FairSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::FairSurface {
        smoothing_factor, ..
    } = &mut op
    {
        *smoothing_factor = val;
    }
    rebuild_surfacing(s, op, "fairSurface.edit")
}

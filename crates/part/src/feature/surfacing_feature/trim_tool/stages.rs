// SPDX-License-Identifier: GPL-2.0-only
//! The regions and the later stages of a surface trim (#4405).
use crate::feature::surfacing_feature::{
    SurfaceTrimTool, SurfacingGeometryRef, SurfacingOperation, eval::eval_trim_body,
    inputs_resolve::resolve_curve_ref_before, resolve::ResolveCtx,
    resolve_pieces::refresh_trim_surface, resolve_work_plane_ref,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel,
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{
            RegionPin, TrimKeepRegion, TrimLine, require_short_projection, trim_body_at_pins,
        },
    },
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// One more trim on the result of the trims before it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrimStage {
    pub tools: Vec<SurfaceTrimTool>,
    pub pins: Vec<RegionPin>,
}

/// What a trim has in addition to its tool and the side that it keeps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct TrimRegions {
    /// The regions of the first trim; they replace the side that the trim keeps.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pins: Vec<RegionPin>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<TrimStage>,
    /// How far a curve can be from the surface in cm; zero is no limit.
    #[serde(skip_serializing_if = "is_zero")]
    pub limit_projection: f64,
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

impl TrimRegions {
    pub(in crate::feature::surfacing_feature) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl SurfaceTrimTool {
    fn line(&self) -> TrimLine<'_> {
        match self {
            Self::UvLoop { uv_loop } => TrimLine::Loop(uv_loop),
            Self::Curve3D { curve, direction } => TrimLine::Curve {
                curve,
                direction: *direction,
            },
            Self::Plane { origin, normal } => TrimLine::Plane {
                origin: *origin,
                normal: *normal,
            },
        }
    }

    fn require_limit(&self, body: &BrepBodyModel, limit: f64) -> Result<(), String> {
        match self {
            Self::Curve3D { curve, direction } if limit > 0.0 => {
                let curve = (curve, *direction);
                require_short_projection(body, curve, limit).map_err(|cause| cause.to_string())
            }
            _ => Ok(()),
        }
    }
}

/// The surface after all trims of the operation; nothing for another operation.
pub(in crate::feature::surfacing_feature) fn eval_trim(
    operation: &SurfacingOperation,
) -> Option<Result<BrepBodyModel, String>> {
    let SurfacingOperation::TrimSurface {
        base_surface,
        base_body,
        tool,
        keep,
        regions,
    } = operation
    else {
        return None;
    };
    let source = (base_surface, base_body.as_deref());
    let made = first_trim(source, (tool, *keep), regions);
    Some(made.and_then(|body| with_stages(body, regions)))
}

fn first_trim(
    (surface, body): (&NurbsSurfacePatch, Option<&BrepBodyModel>),
    (tool, keep): (&SurfaceTrimTool, TrimKeepRegion),
    regions: &TrimRegions,
) -> Result<BrepBodyModel, String> {
    let sheet = body.map_or_else(|| Cow::Owned(surface.to_brep_body_model()), Cow::Borrowed);
    tool.require_limit(&sheet, regions.limit_projection)?;
    match regions.pins.is_empty() {
        true => eval_trim_body(surface, body, tool, keep),
        false => trim_at(&sheet, std::slice::from_ref(tool), &regions.pins),
    }
}

fn with_stages(mut body: BrepBodyModel, regions: &TrimRegions) -> Result<BrepBodyModel, String> {
    for (number, stage) in (2..).zip(&regions.stages) {
        let limit = |tool: &SurfaceTrimTool| tool.require_limit(&body, regions.limit_projection);
        let within = stage.tools.iter().try_for_each(limit);
        let made = within.and_then(|()| trim_at(&body, &stage.tools, &stage.pins));
        body = made.map_err(|cause| format!("trim stage {number}: {cause}"))?;
    }
    Ok(body)
}

fn trim_at(
    body: &BrepBodyModel,
    tools: &[SurfaceTrimTool],
    pins: &[RegionPin],
) -> Result<BrepBodyModel, String> {
    let lines: Vec<_> = tools.iter().map(SurfaceTrimTool::line).collect();
    trim_body_at_pins(body, &lines, pins).map_err(|cause| cause.to_string())
}

/// The references of the cutting tools. The planes are in one list and the curves in the other, and
/// each list starts with the first trim. Only the tool of the first trim can have no reference.
#[derive(Debug, PartialEq)]
pub(crate) struct ToolReferences<'a> {
    pub(crate) first: Option<&'a SurfacingGeometryRef>,
    pub(crate) stages: Vec<Vec<&'a SurfacingGeometryRef>>,
}

impl<'a> ToolReferences<'a> {
    /// Example: `let references = ToolReferences::new(&regions, (&planes, &curves))?;`
    pub(crate) fn new(
        regions: &TrimRegions,
        (planes, curves): (&'a [SurfacingGeometryRef], &'a [SurfacingGeometryRef]),
    ) -> Result<Self, String> {
        let later = regions.stages.iter().flat_map(|stage| &stage.tools);
        let (later_planes, later_curves): (Vec<_>, Vec<_>) = later.partition(|tool| is_plane(tool));
        let (first_plane, mut planes) = first_and_later(planes, later_planes.len())?;
        let (first_curve, mut curves) = first_and_later(curves, later_curves.len())?;
        let mut next = |tool: &SurfaceTrimTool| match is_plane(tool) {
            true => planes.next(),
            false => curves.next(),
        };
        let stages = regions.stages.iter();
        let stages = stages.map(|stage| stage.tools.iter().filter_map(&mut next).collect());
        Ok(Self {
            first: first_plane.or(first_curve),
            stages: stages.collect(),
        })
    }
}

fn is_plane(tool: &SurfaceTrimTool) -> bool {
    matches!(tool, SurfaceTrimTool::Plane { .. })
}

type References<'a> = std::slice::Iter<'a, SurfacingGeometryRef>;

/// The reference before the last `later` ones, and those.
fn first_and_later(
    all: &[SurfacingGeometryRef],
    later: usize,
) -> Result<(Option<&SurfacingGeometryRef>, References<'_>), String> {
    let own = all.len().checked_sub(later);
    let own = own.ok_or("a reference for each cutting tool of the trim stages")?;
    let (own, later) = all.split_at(own);
    Ok((own.last(), later.iter()))
}

/// Move the surface and the cutting tools of a trim to the places that their sources have now.
pub(in crate::feature::surfacing_feature) fn refresh_trim(
    operation: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let SurfacingOperation::TrimSurface {
        base_surface,
        base_body,
        tool,
        regions,
        ..
    } = operation
    else {
        return Ok(());
    };
    refresh_trim_surface(base_surface, base_body, ctx)?;
    refresh_tools(tool, regions, ctx)
}

fn refresh_tools(
    first: &mut SurfaceTrimTool,
    regions: &mut TrimRegions,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let lists = (&ctx.refs.face_refs[..], &ctx.refs.sketch_curve_refs[..]);
    let references = ToolReferences::new(regions, lists)?;
    if let Some(reference) = references.first {
        refresh_tool(first, reference, ctx)?;
    }
    for (stage, references) in regions.stages.iter_mut().zip(references.stages) {
        for (tool, reference) in stage.tools.iter_mut().zip(references) {
            refresh_tool(tool, reference, ctx)?;
        }
    }
    Ok(())
}

fn refresh_tool(
    tool: &mut SurfaceTrimTool,
    reference: &SurfacingGeometryRef,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match tool {
        SurfaceTrimTool::Curve3D { curve, .. } => {
            *curve = resolve_curve_ref_before(ctx.snapshot, reference, ctx.self_id)?;
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            (*origin, *normal) = resolve_work_plane_ref(ctx.snapshot, reference)?;
        }
        SurfaceTrimTool::UvLoop { .. } => {}
    }
    Ok(())
}

#[cfg(test)]
#[path = "stages_tests.rs"]
mod tests;

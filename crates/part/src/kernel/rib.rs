// SPDX-License-Identifier: GPL-2.0-only
//! Certified Rib evaluation on top of Martensite solid construction and Boolean fuse.
mod geometry;

pub(super) use geometry::extrude_polygon;

use super::rib_to_next::{fill_to_body, point_distance_to_shape};
use crate::feature::{
    FeatureId,
    part::PartFeatureFailure,
    sketch_prism::PrismBoolean,
    sketch_rib::{ResolvedSketchRib, RibDirection},
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure,
    EvaluationFailureKind, EvaluationPhase, NamedSolid, PrismResolution,
};
use geometry::{
    AIR_GAP_EPS, BOUNDS_EPS, build_normal_rib, build_parallel_rib, extract_open_polyline,
    plane_to_world, point_in_bounds, polyline_midpoint, shape_bounds,
};
use martensite_tkbrep::topods::Shape;

const VOLUME_EPS: f64 = 1e-6;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate an open-profile Rib and fuse it into a live named target solid.
    pub(crate) fn evaluate_named_rib(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchRib<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        require_zero_draft(feature, input.draft)?;
        let target_shape = body
            .native_shape(self.history, self.document)
            .map_err(|m| rib_failure(feature, m))?;
        let tool_shape =
            build_rib_tool_shape(target_shape, &input).map_err(|m| rib_failure(feature, m))?;
        let result = self.join_rib_tool(feature, body, tool_shape)?;
        self.verify_and_return(body, result)
    }

    fn join_rib_tool(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        tool_shape: Shape,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let res = rib_body_resolution(body);
        let topo =
            BlendNamedTopology::from_derived(self.history, self.document, feature, tool_shape, res)
                .map_err(|m| rib_failure(feature, m))?;
        let base_vol = body
            .volume(self.history, self.document)
            .map_err(|m| rib_failure(feature, m))?;
        let result = self.apply_rib_join(feature, body, topo)?;
        self.verify_rib_added_volume(feature, &result, base_vol)?;
        Ok(result)
    }

    fn apply_rib_join(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        topo: BlendNamedTopology,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let tool = topo
            .sweep_boolean_tool(h, d)
            .map_err(|m| rib_failure(feature, m))?;
        let named = body
            .boolean_tools(h, d, vec![tool], PrismBoolean::Join, "rib")
            .map_err(|cause| rib_failure(feature, cause.to_string()))?
            .name_topology(h, d, feature)
            .map_err(|m| rib_failure(feature, m))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    fn verify_rib_added_volume(
        &self,
        feature: FeatureId,
        result: &NamedSolid,
        base_volume: f64,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let volume = result
            .volume(self.history, self.document)
            .map_err(|m| rib_failure(feature, m))?;
        if volume <= base_volume + VOLUME_EPS {
            return Err(rib_failure(
                feature,
                "rib did not add material to the target solid".into(),
            ));
        }
        Ok(())
    }
}

fn require_zero_draft(
    feature: FeatureId,
    draft: f64,
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    // The wall of the tool is straight, so a draft would have no effect on the result.
    if draft == 0.0 {
        return Ok(());
    }
    let angle = draft.to_degrees();
    let msg = format!("draft {angle} deg: expected zero; the kernel makes walls without a draft");
    Err(rib_failure(feature, msg))
}

fn rib_body_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

fn build_rib_tool_shape(
    target_shape: &Shape,
    input: &ResolvedSketchRib<'_>,
) -> Result<Shape, String> {
    let bounds = shape_bounds(target_shape)?;
    let (points_2d, points_3d) = validate_rib_profile(target_shape, bounds, input)?;
    let plane = input.sketch.plane;
    let (mut tool_shape, sweep) = match input.direction {
        RibDirection::ParallelToSketchPlane => {
            build_parallel_rib(plane, &points_2d, &points_3d, bounds, input)?
        }
        RibDirection::NormalToSketchPlane => build_normal_rib(plane, &points_2d, bounds, input)?,
    };
    if input.depth.is_none() || input.to_next {
        tool_shape = fill_to_body(&tool_shape, target_shape, &sweep)?;
    }
    Ok(tool_shape)
}

type RibProfilePolylines = (Vec<[f64; 2]>, Vec<[f64; 3]>);

fn validate_rib_profile(
    target_shape: &Shape,
    bounds: [f64; 6],
    input: &ResolvedSketchRib<'_>,
) -> Result<RibProfilePolylines, String> {
    let plane = input.sketch.plane;
    let pts_2d = extract_open_polyline(input.sketch.sketch.geometry(), input.profile_curves)?;
    let pts_3d: Vec<[f64; 3]> = pts_2d.iter().map(|pt| plane_to_world(plane, *pt)).collect();
    require_profile_spans_air(target_shape, bounds, &pts_3d)?;
    Ok((pts_2d, pts_3d))
}

fn require_profile_spans_air(
    target_shape: &Shape,
    bounds: [f64; 6],
    pts_3d: &[[f64; 3]],
) -> Result<(), String> {
    if pts_3d
        .iter()
        .any(|pt| !point_in_bounds(*pt, bounds, BOUNDS_EPS))
    {
        return Err("rib profile extends beyond the target solid boundary".into());
    }
    if point_distance_to_shape(polyline_midpoint(pts_3d), target_shape)? <= AIR_GAP_EPS {
        return Err(
            "rib profile lies on or inside the target solid rather than spanning an open region"
                .into(),
        );
    }
    Ok(())
}

fn rib_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        EvaluationPhase::Prism
            .refused(
                EvaluationFailureKind::InvalidResult,
                EvaluationEntity::Body,
                format!("Create rib feature failed: {message}"),
            )
            .for_feature(feature),
    )
}

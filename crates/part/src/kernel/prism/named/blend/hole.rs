// SPDX-License-Identifier: GPL-2.0-only
//! Detached cylindrical, seated, and drill-point cuts with exact Boolean provenance for Hole (#4093).
mod revolve;

use super::*;
use crate::{
    feature::hole::{HoleDrillPoint, ResolvedHoleSeat},
    identity::DerivedReferenceName,
};
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

const EXTEND_START_CLEARANCE: f64 = 0.4;

pub(in crate::kernel::prism::named) struct HoleRequest<'a> {
    pub feature: FeatureId,
    pub face: &'a [u8],
    pub axis: [[f64; 3]; 2],
    pub diameter: f64,
    pub depth: f64,
    pub seat: ResolvedHoleSeat,
    pub drill_point: HoleDrillPoint,
    pub extend_start: bool,
    pub finite_depth: bool,
}

impl NamedPrismSnapshot {
    pub(in crate::kernel::prism::named) fn hole_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &HoleRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        build_hole_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            request,
        )
    }
}

pub(super) fn build_hole_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &HoleRequest<'_>,
) -> Result<BlendCandidate, String> {
    let tool = build_hole_tool(document, request, input.resolution)?;
    super::solid_boolean::build_boolean_candidate(
        input,
        history,
        document,
        vec![tool],
        crate::feature::sketch_prism::PrismBoolean::Cut,
        "hole",
    )
    .map_err(|failure| failure.to_string())
}

/// Build the single exact B-rep cut tool for a Hole (plain cylinder or revolved seated/angled solid).
pub(crate) fn build_hole_tool(
    document: DocumentGuid,
    request: &HoleRequest<'_>,
    resolution: Option<PrismResolution>,
) -> Result<super::solid_boolean::BooleanTool, String> {
    validate_hole_dimensions(request.diameter, request.depth)?;
    let start_ext = if request.extend_start {
        EXTEND_START_CLEARANCE
    } else {
        0.0
    };
    let has_seat = !matches!(request.seat, ResolvedHoleSeat::None);
    let has_tip = request.finite_depth && matches!(request.drill_point, HoleDrillPoint::Angle(_));
    if !has_seat && !has_tip {
        return build_cylinder_hole_tool(document, request, start_ext, resolution);
    }
    revolve::build_revolved_hole_tool(document, request, start_ext, resolution)
}

fn validate_hole_dimensions(diameter: f64, depth: f64) -> Result<(), String> {
    if !diameter.is_finite() || diameter <= 0. || !depth.is_finite() || depth <= 0. {
        return Err(format!(
            "hole diameter {diameter}, depth {depth}: expected finite positive lengths"
        ));
    }
    Ok(())
}

fn build_cylinder_hole_tool(
    document: DocumentGuid,
    request: &HoleRequest<'_>,
    start_ext: f64,
    resolution: Option<PrismResolution>,
) -> Result<super::solid_boolean::BooleanTool, String> {
    let shifted_axis = [
        shift(request.axis[0], request.axis[1], -start_ext),
        request.axis[1],
    ];
    let mut maker = cylinder(shifted_axis, request.diameter, request.depth + start_ext)?;
    let shape = maker.shape().map_err(|error| error.to_string())?.clone();
    let sources = cylinder_faces(&mut maker, document, request.feature, request.face, "hole")?;
    Ok(super::solid_boolean::BooleanTool {
        shape,
        sources,
        resolution: request.extend_start.then_some(resolution).flatten(),
    })
}

fn shift(origin: [f64; 3], direction: [f64; 3], distance: f64) -> [f64; 3] {
    std::array::from_fn(|i| origin[i] + direction[i] * distance)
}

fn axis2(axis: [[f64; 3]; 2]) -> Result<Axis2, String> {
    let [origin, vector] = axis;
    let direction =
        Direction3::new(vector[0], vector[1], vector[2]).map_err(|error| error.to_string())?;
    Axis2::new(Point3::new(origin[0], origin[1], origin[2]), direction)
        .map_err(|error| error.to_string())
}

fn cylinder(
    axis: [[f64; 3]; 2],
    diameter: f64,
    depth: f64,
) -> Result<BRepPrimAPIMakeCylinder, String> {
    Ok(BRepPrimAPIMakeCylinder::with_axes(
        axis2(axis)?,
        diameter / 2.,
        depth,
    ))
}

fn cylinder_faces(
    maker: &mut BRepPrimAPIMakeCylinder,
    document: DocumentGuid,
    feature: FeatureId,
    parent: &[u8],
    prefix: &str,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let axis = maker.one_axis();
    let faces = [
        (format!("{prefix}-wall"), axis.lateral_face()),
        (format!("{prefix}-end"), axis.top_face()),
        (format!("{prefix}-start"), axis.bottom_face()),
    ];
    encode_faces(faces, document, feature, parent)
}

fn encode_faces<E: std::fmt::Display>(
    faces: impl IntoIterator<Item = (String, Result<impl Into<Shape>, E>)>,
    document: DocumentGuid,
    feature: FeatureId,
    parent: &[u8],
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    faces
        .into_iter()
        .map(|(role, face)| {
            let name =
                DerivedReferenceName::new(document, feature.0, 1, &role, &[parent.to_vec()])?
                    .encode()?;
            Ok((
                name,
                face.map_err(|error| format!("hole {role}: expected a tool face: {error}"))?
                    .into(),
            ))
        })
        .collect()
}

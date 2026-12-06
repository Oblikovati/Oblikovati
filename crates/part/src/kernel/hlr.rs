// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite HLR (`martensite-tkhlr`) projection over cached `CheckedSolid`s for
//! zero-recompute Drawing HLR consumption.

use super::{
    checked_shape::copy_shape,
    profile_wire::unit_vec3,
    provenance::{CheckedSolid, indexed_subshapes},
};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkhlr::{
    hlr_algo::Projector,
    hlr_brep::{Algo, HLRToShape, TypeOfResultingEdge},
};
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_foundation::{DomainError, Vec3};

/// Generation-tagged Drawing HLR projection summary produced directly from cached B-Rep shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartHlrProjection {
    pub generation: u64,
    pub visible_edge_count: usize,
    pub hidden_edge_count: usize,
}

/// Project one or more cached [`CheckedSolid`]s through `martensite-tkhlr` with zero recompute.
pub(crate) fn project_solids_hlr(
    generation: u64,
    solids: &[&CheckedSolid],
    view_direction: [f64; 3],
    up_hint: [f64; 3],
) -> Result<PartHlrProjection, DomainError> {
    if solids.is_empty() {
        return Ok(PartHlrProjection {
            generation,
            visible_edge_count: 0,
            hidden_edge_count: 0,
        });
    }
    let axis = build_view_axis(view_direction, up_hint)?;
    let algo = Handle::new(Algo::new().map_err(|e| err("HLRAlgo", &e.to_string()))?);
    let engine = algo
        .get()
        .ok_or_else(|| err("HLRAlgo", "live HLR engine"))?;
    for solid in solids {
        let mut copy =
            copy_shape(solid.shape(), "hlr copy").map_err(|e| err("HLRCopy", &e.to_string()))?;
        let detached = copy.shape().map_err(|e| err("HLRCopy", &e.to_string()))?;
        engine.add(detached, 0);
    }
    let projector = Projector::with_frame(axis).map_err(|e| err("HLRProjector", &e.to_string()))?;
    engine.set_projector(&projector);
    engine
        .update()
        .map_err(|e| err("HLRUpdate", &e.to_string()))?;
    engine.hide().map_err(|e| err("HLRHide", &e.to_string()))?;
    let output = HLRToShape::new(&algo);
    let visible_edge_count = count_hlr_edges(&output, true)?;
    let hidden_edge_count = count_hlr_edges(&output, false)?;
    Ok(PartHlrProjection {
        generation,
        visible_edge_count,
        hidden_edge_count,
    })
}

fn build_view_axis(view_direction: [f64; 3], up_hint: [f64; 3]) -> Result<Axis2, DomainError> {
    let normal = unit_vec3(view_direction, "HlrViewDirection")?;
    let up = unit_vec3(up_hint, "HlrUpHint")?;
    let x_raw = Vec3::cross(up, normal);
    let x = if Vec3::norm(x_raw) > crate::tolerances::DIRECTION_TOL {
        unit_vec3(x_raw, "HlrXAxis")?
    } else {
        let fallback = if normal[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        unit_vec3(Vec3::cross(fallback, normal), "HlrFallbackX")?
    };
    let dn = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|e| err("HlrN", &e.to_string()))?;
    let dx = Direction3::new(x[0], x[1], x[2]).map_err(|e| err("HlrX", &e.to_string()))?;
    Axis2::with_x_direction(Point3::new(0.0, 0.0, 0.0), dn, dx)
        .map_err(|e| err("HlrAxis2", &e.to_string()))
}

fn count_hlr_edges(output: &HLRToShape, visible: bool) -> Result<usize, DomainError> {
    let kinds = [
        TypeOfResultingEdge::Sharp,
        TypeOfResultingEdge::Rg1Line,
        TypeOfResultingEdge::RgNLine,
        TypeOfResultingEdge::OutLine,
    ];
    let mut total = 0usize;
    for kind in kinds {
        if let Ok(compound) = output.compound_of_edges(kind, visible, false)
            && !compound.is_null()
        {
            total += indexed_subshapes(&compound, ShapeEnum::Edge)?.len();
        }
    }
    Ok(total)
}

fn err(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}

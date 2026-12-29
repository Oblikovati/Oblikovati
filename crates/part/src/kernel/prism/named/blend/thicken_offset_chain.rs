// SPDX-License-Identifier: GPL-2.0-only
//! Shape queries and corrections that Thicken/Offset and the features beside it share (#3918).
use super::rigid_motion::{RigidMotion, compose};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topexp,
    topods::{self, Builder, Shape, Solid},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::geom_abs::SurfaceType;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};

mod blend;
pub(super) use blend::try_coaxial_rounded_cylinder_blend;

pub(super) fn planar_outward_normal(face: &Shape) -> Result<Option<[f64; 3]>, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    if adaptor.get_type().map_err(|cause| cause.to_string())? != SurfaceType::Plane {
        return Ok(None);
    }
    let plane = adaptor.plane().map_err(|cause| cause.to_string())?;
    let dir = *plane.position().direction().coordinates();
    // The normal of a mirrored plane is against its main direction.
    let direct = plane.position().direct();
    let is_mirrored = !direct.map_err(|cause| cause.to_string())?;
    let sign = match (face.orientation() == Orientation::Reversed) != is_mirrored {
        true => -1.0,
        false => 1.0,
    };
    Ok(Some([dir[0] * sign, dir[1] * sign, dir[2] * sign]))
}

pub(super) fn collect_shapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|index| {
            map.find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())
        })
        .collect()
}

pub(super) fn is_curved_face(face: &Shape) -> Result<bool, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    let kind = adaptor.get_type().map_err(|cause| cause.to_string())?;
    Ok(kind != SurfaceType::Plane)
}

pub(super) fn ensure_positive_solid(shape: Shape, label: &str) -> Result<Shape, String> {
    let Some(solid) = collect_shapes(&shape, ShapeEnum::Solid)?.into_iter().next() else {
        return Err(format!("{label}: expected a closed solid result"));
    };
    let props = crate::kernel::checked_shape::analytic_properties(&solid, label)
        .map_err(|c| c.to_string())?;
    let solid = if props.volume < 0.0 {
        reverse_solid_shells(&solid)?
    } else {
        solid
    };
    crate::kernel::checked_shape::require_geometry(&solid, label).map_err(|c| c.to_string())?;
    Ok(solid)
}

fn reverse_solid_shells(solid: &Shape) -> Result<Shape, String> {
    let mut rebuilt = Solid::default();
    Builder.make_solid(&mut rebuilt);
    let mut rebuilt_shape = rebuilt.into_shape();
    for mut shell in collect_shapes(solid, ShapeEnum::Shell)? {
        shell.reverse();
        Builder
            .add(&mut rebuilt_shape, &shell)
            .map_err(|c| c.to_string())?;
    }
    Ok(rebuilt_shape)
}

pub(super) fn translate_shape(shape: &Shape, delta: [f64; 3]) -> Result<Shape, String> {
    let trsf = compose(&[RigidMotion::Translation(delta)])?;
    let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| cause.to_string())?;
    Ok(moved.shape().map_err(|cause| cause.to_string())?.clone())
}

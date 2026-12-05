// SPDX-License-Identifier: GPL-2.0-only
//! Martensite Shared Kernel B-Rep primitives, booleans, transforms, and analytic mass properties.

use crate::graph::BooleanOp;
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICut, BRepAlgoAPIFuse};
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
    brep_gprop::BRepGProp,
};
use oblikovati_foundation::{
    BodyKey, DomainError, EdgeKey, FaceKey, FeatureId, ProvenanceKind, ProvenanceRecord,
    ReferenceKey, Vec3,
};
use std::collections::BTreeMap;

/// Analytic solid mass properties computed directly from Martensite `BRepGProp` (ADR-0022).
#[derive(Clone, Debug, PartialEq)]
pub struct BodyMassProperties {
    pub volume_cm3: f64,
    pub surface_area_cm2: f64,
    pub face_count: usize,
    pub edge_count: usize,
    pub centroid_cm: Vec3,
}

/// Immutable evaluated solid/surface body carrying its live Martensite `Shape`,
/// analytic mass properties, and semantic `ReferenceKey` topology maps.
#[derive(Clone, Debug)]
pub struct EvaluatedBody {
    pub key: BodyKey,
    pub name: String,
    pub shape: Shape,
    pub mass_properties: BodyMassProperties,
    pub face_keys: Vec<FaceKey>,
    pub edge_keys: Vec<EdgeKey>,
    pub provenance: Vec<ProvenanceRecord>,
}

type ComputedBodyProps = (
    BodyMassProperties,
    Vec<FaceKey>,
    Vec<EdgeKey>,
    Vec<ProvenanceRecord>,
);

/// Compute analytic volume, surface area, centroid, and face/edge counts from a Martensite `Shape`.
pub(crate) fn compute_body_properties(
    shape: &Shape,
    feature_id: FeatureId,
    body_key: &BodyKey,
) -> Result<ComputedBodyProps, DomainError> {
    let mut vol = GProps::default();
    BRepGProp::volume_properties(shape, &mut vol, true, false, false)
        .map_err(|e| DomainError::invariant("BRepGProp::volume_properties", format!("{e}")))?;
    let mut surf = GProps::default();
    BRepGProp::surface_properties(shape, &mut surf, false, false)
        .map_err(|e| DomainError::invariant("BRepGProp::surface_properties", format!("{e}")))?;
    let com = vol.centre_of_mass();
    let face_count = count_subshapes(shape, ShapeEnum::Face)?;
    let edge_count = count_subshapes(shape, ShapeEnum::Edge)?;
    let face_keys = (0..face_count)
        .map(|i| FaceKey::parse(format!("{}/f{}", body_key.as_str(), i)))
        .collect::<Result<Vec<_>, _>>()?;
    let edge_keys = (0..edge_count)
        .map(|i| EdgeKey::parse(format!("{}/e{}", body_key.as_str(), i)))
        .collect::<Result<Vec<_>, _>>()?;
    let provenance = face_keys
        .iter()
        .map(|fk| {
            ProvenanceRecord::new(
                ReferenceKey::Face(fk.clone()),
                feature_id.raw(),
                ProvenanceKind::Created,
                vec![ReferenceKey::Body(body_key.clone())],
            )
        })
        .collect();
    Ok((
        BodyMassProperties {
            volume_cm3: vol.mass().abs(),
            surface_area_cm2: surf.mass().abs(),
            face_count,
            edge_count,
            centroid_cm: Vec3::new(com.x(), com.y(), com.z()),
        },
        face_keys,
        edge_keys,
        provenance,
    ))
}

fn count_subshapes(shape: &Shape, kind: ShapeEnum) -> Result<usize, DomainError> {
    let mut explorer = Explorer::new(shape, kind, ShapeEnum::Shape)
        .map_err(|e| DomainError::invariant("Explorer::new", format!("{e}")))?;
    let mut n = 0usize;
    while explorer.more() {
        n += 1;
        explorer
            .next()
            .map_err(|e| DomainError::invariant("Explorer::next", format!("{e}")))?;
    }
    Ok(n)
}

pub(crate) fn make_box(w: f64, d: f64, h: f64) -> Result<Shape, DomainError> {
    let mut maker = BRepPrimAPIMakeBox::from_sizes(w, d, h)
        .map_err(|e| DomainError::invariant("BRepPrimAPIMakeBox", format!("{e}")))?;
    maker
        .solid()
        .map(Into::into)
        .map_err(|e| DomainError::invariant("BRepPrimAPIMakeBox::solid", format!("{e}")))
}

pub(crate) fn make_cylinder(
    radius: f64,
    height: f64,
    angle_rad: f64,
) -> Result<Shape, DomainError> {
    let clamped = angle_rad.clamp(0.05, std::f64::consts::TAU);
    let mut maker = if (clamped - std::f64::consts::TAU).abs() < 1e-6 {
        BRepPrimAPIMakeCylinder::new(radius, height)
    } else {
        BRepPrimAPIMakeCylinder::with_angle(radius, height, clamped)
            .map_err(|e| DomainError::invariant("BRepPrimAPIMakeCylinder", format!("{e}")))?
    };
    maker
        .solid()
        .map(Into::into)
        .map_err(|e| DomainError::invariant("BRepPrimAPIMakeCylinder::solid", format!("{e}")))
}

pub(crate) fn make_cylinder_at(
    center: Vec3,
    radius: f64,
    height: f64,
) -> Result<Shape, DomainError> {
    let ax = Axis2::new(
        Point3::new(center.x, center.y, center.z - 0.1),
        Direction3::new(0.0, 0.0, 1.0)
            .map_err(|e| DomainError::invariant("Direction3", format!("{e}")))?,
    )
    .map_err(|e| DomainError::invariant("Axis2", format!("{e}")))?;
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(ax, radius, height + 0.2);
    maker
        .solid()
        .map(Into::into)
        .map_err(|e| DomainError::invariant("BRepPrimAPIMakeCylinder::solid", format!("{e}")))
}

pub(crate) fn translate_shape(shape: &Shape, delta: Vec3) -> Result<Shape, DomainError> {
    let tr = Transform3::translation([delta.x, delta.y, delta.z]);
    let mut xform = BRepBuilderAPITransform::with_shape(shape, tr, true, false)
        .map_err(|e| DomainError::invariant("BRepBuilderAPITransform", format!("{e}")))?;
    xform
        .shape()
        .cloned()
        .map_err(|e| DomainError::invariant("BRepBuilderAPITransform::shape", format!("{e}")))
}

pub(crate) fn boolean_cut(target: &Shape, tool: &Shape) -> Result<Shape, DomainError> {
    let op = BRepAlgoAPICut::from_shapes(target, tool)
        .map_err(|e| DomainError::invariant("BRepAlgoAPICut", format!("{e}")))?;
    Ok(op.shape().clone())
}

pub(crate) fn boolean_fuse(target: &Shape, tool: &Shape) -> Result<Shape, DomainError> {
    let op = BRepAlgoAPIFuse::from_shapes(target, tool)
        .map_err(|e| DomainError::invariant("BRepAlgoAPIFuse", format!("{e}")))?;
    Ok(op.shape().clone())
}

pub(crate) fn combine_or_insert(
    feature_id: FeatureId,
    name: &str,
    shape: Shape,
    op: BooleanOp,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    match op {
        BooleanOp::Join | BooleanOp::Cut if !bodies.is_empty() => {
            let key = resolve_target_body(None, bodies)?;
            let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
                kind: "Body",
                key: key.to_string(),
            })?;
            let combined = if op == BooleanOp::Join {
                boolean_fuse(&target.shape, &shape)?
            } else {
                boolean_cut(&target.shape, &shape)?
            };
            let target_name = target.name.clone();
            update_evaluated_body(key, feature_id, &target_name, combined, bodies)
        }
        _ => {
            let key = BodyKey::parse(format!("body/f{}", feature_id.raw()))?;
            update_evaluated_body(key, feature_id, name, shape, bodies)
        }
    }
}

pub(crate) fn resolve_target_body(
    explicit: Option<&BodyKey>,
    bodies: &BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<BodyKey, DomainError> {
    if let Some(key) = explicit {
        if bodies.contains_key(key) {
            return Ok(key.clone());
        }
        return Err(DomainError::NotFound {
            kind: "Body",
            key: key.to_string(),
        });
    }
    bodies.keys().next().cloned().ok_or_else(|| {
        DomainError::invariant("PartEvaluationService", "expected at least one solid body")
    })
}

pub(crate) fn update_evaluated_body(
    key: BodyKey,
    feature_id: FeatureId,
    name: &str,
    shape: Shape,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    let (mass_properties, face_keys, edge_keys, provenance) =
        compute_body_properties(&shape, feature_id, &key)?;
    bodies.insert(
        key.clone(),
        EvaluatedBody {
            key,
            name: name.to_owned(),
            shape,
            mass_properties,
            face_keys,
            edge_keys,
            provenance,
        },
    );
    Ok(())
}

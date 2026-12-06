// SPDX-License-Identifier: GPL-2.0-only
//! Session-scoped transient B-Rep handle registry backed by Martensite (#4217).
use crate::kernel::{
    NamedSolid,
    body_queries::{collect_unique_shapes, count_unique_shapes, hex_key, require_finite_point},
    checked_shape,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel, history::DocumentEditHistory,
    identity::DocumentGuid,
};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICommon, BRepAlgoAPICut, BRepAlgoAPIFuse};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCone, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
    BRepPrimAPIMakeSphere, BRepPrimAPIMakeTorus,
};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
    brep_gprop::BRepGProp,
};
use oblikovati_api::wire::{BrepBodyStats, BrepHandleResult, CreatePrimitiveArgs};
use std::collections::BTreeMap;

mod bspline_shell;
mod definition;
mod definition_validate;
mod identical;
mod nurbs;
#[cfg(test)]
mod nurbs_tests;
mod ops;
mod surfacing;

pub(crate) use definition::build_model_definition_shape;
pub(crate) use nurbs::certify_shape;
pub use surfacing::SurfacingBodyMetrics;

#[derive(Clone)]
pub(crate) struct TransientBodyEntry {
    pub(crate) shape: Shape,
    pub(crate) face_keys: Vec<String>,
    pub(crate) definition: Option<BrepBodyModel>,
}

/// Ownerless transient B-Rep bodies addressed by 1-based handles.
#[derive(Clone, Default)]
pub struct TransientBrepRegistry {
    next_handle: i64,
    bodies: BTreeMap<i64, TransientBodyEntry>,
}

impl TransientBrepRegistry {
    /// Create an empty transient B-Rep registry.
    pub fn new() -> Self {
        Self {
            next_handle: 1,
            bodies: BTreeMap::new(),
        }
    }

    /// Return all live handles in ascending order.
    pub fn list_handles(&self) -> Vec<i64> {
        self.bodies.keys().copied().collect()
    }

    /// Describe an existing transient handle's topology and volume.
    pub fn describe(&self, handle: i64) -> Result<BrepHandleResult, String> {
        let shape = self.shape(handle)?;
        Ok(BrepHandleResult {
            handle,
            stats: brep_stats(shape)?,
        })
    }

    /// Create a primitive solid (`block`, `cylinderCone`, `sphere`, or `torus`).
    pub fn create_primitive(
        &mut self,
        args: &CreatePrimitiveArgs,
    ) -> Result<BrepHandleResult, String> {
        let shape = build_primitive(args)?;
        self.adopt(shape)
    }

    /// Detach a copy of an existing transient body into a new handle.
    pub fn copy_handle(&mut self, handle: i64) -> Result<BrepHandleResult, String> {
        let entry = self.entry(handle)?.clone();
        let mut copier = checked_shape::copy_shape(&entry.shape, "brep.copy")
            .map_err(|cause| cause.to_string())?;
        let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
        self.adopt_with_keys(copied, entry.face_keys)
    }

    /// Copy a document body into transient space under a new handle.
    pub fn copy_named_solid(
        &mut self,
        solid: &NamedSolid,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BrepHandleResult, String> {
        let source = solid.native_shape(history, document)?;
        let src_faces = collect_unique_shapes(source, ShapeEnum::Face, ShapeEnum::Shape)?;
        let mut face_keys: Vec<String> =
            (0..src_faces.len()).map(|i| format!("face:{i}")).collect();
        if let Ok(named_keys) = solid.face_reference_keys(history, document) {
            for key in named_keys {
                if let Ok(native_face) = solid.native_face(history, document, &key)
                    && let Some(pos) = src_faces.iter().position(|f| f.is_same(native_face))
                {
                    face_keys[pos] = hex_key(&key);
                }
            }
        }
        let mut copier =
            checked_shape::copy_shape(source, "brep.copy").map_err(|cause| cause.to_string())?;
        let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
        self.adopt_with_keys(copied, face_keys)
    }

    /// Apply a 4x4 row-major rigid/uniform-scale transform to a transient body in place.
    pub fn transform(&mut self, handle: i64, matrix: &[f64]) -> Result<BrepHandleResult, String> {
        if matrix.len() != 16 {
            return Err(format!(
                "transform needs 16 row-major cells, got {}",
                matrix.len()
            ));
        }
        if matrix.iter().any(|v| !v.is_finite()) {
            return Err("transform matrix: expected 16 finite values".into());
        }
        let mut trsf = Transform3::default();
        trsf.set_values([
            [matrix[0], matrix[1], matrix[2], matrix[3]],
            [matrix[4], matrix[5], matrix[6], matrix[7]],
            [matrix[8], matrix[9], matrix[10], matrix[11]],
        ])
        .map_err(|cause| format!("brep transform matrix: {cause}"))?;

        let entry = self.entry(handle)?.clone();
        let mut op = BRepBuilderAPITransform::with_shape(&entry.shape, trsf, true, false)
            .map_err(|cause| format!("brep transform: {cause}"))?;
        let transformed = op
            .shape()
            .map_err(|cause| format!("brep transform result: {cause}"))?
            .clone();
        let stats = brep_stats(&transformed)?;
        self.replace_entry(handle, transformed, entry.face_keys)?;
        Ok(BrepHandleResult { handle, stats })
    }

    /// Combine a transient blank (modified in place) with another transient tool handle.
    pub fn boolean_with_handle(
        &mut self,
        blank_handle: i64,
        tool_handle: i64,
        operation: &str,
    ) -> Result<BrepHandleResult, String> {
        let tool_shape = self.shape(tool_handle)?.clone();
        self.boolean_with_shape(blank_handle, &tool_shape, operation)
    }

    /// Combine a transient blank (modified in place) with a copy of a document body.
    pub fn boolean_with_named_solid(
        &mut self,
        blank_handle: i64,
        tool: &NamedSolid,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        operation: &str,
    ) -> Result<BrepHandleResult, String> {
        let source = tool.native_shape(history, document)?;
        let mut copier = checked_shape::copy_shape(source, "brep.boolean tool")
            .map_err(|cause| cause.to_string())?;
        let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
        self.boolean_with_shape(blank_handle, &copied, operation)
    }

    /// Delete a transient body handle.
    pub fn delete(&mut self, handle: i64) -> Result<(), String> {
        self.bodies
            .remove(&handle)
            .map(|_| ())
            .ok_or_else(|| format!("no transient body with handle {handle}"))
    }

    fn boolean_with_shape(
        &mut self,
        blank_handle: i64,
        tool_shape: &Shape,
        operation: &str,
    ) -> Result<BrepHandleResult, String> {
        let blank_shape = self
            .bodies
            .get(&blank_handle)
            .ok_or_else(|| {
                format!(
                    "no transient body with handle {blank_handle} (the blank must be transient)"
                )
            })?
            .shape
            .clone();

        let result_shape = match operation {
            "union" => {
                let op = BRepAlgoAPIFuse::from_shapes(&blank_shape, tool_shape)
                    .map_err(|cause| format!("brep boolean union: {cause}"))?;
                op.shape().to_shape()
            }
            "difference" => {
                let op = BRepAlgoAPICut::from_shapes(&blank_shape, tool_shape)
                    .map_err(|cause| format!("brep boolean difference: {cause}"))?;
                op.shape().to_shape()
            }
            "intersect" => {
                let op = BRepAlgoAPICommon::from_shapes(&blank_shape, tool_shape)
                    .map_err(|cause| format!("brep boolean intersect: {cause}"))?;
                op.shape().to_shape()
            }
            other => {
                return Err(format!(
                    "unknown boolean operation {other:?} (want union, difference or intersect)"
                ));
            }
        };

        let stats = brep_stats(&result_shape)?;
        let face_keys = default_face_keys(&result_shape)?;
        self.replace_entry(blank_handle, result_shape, face_keys)?;
        Ok(BrepHandleResult {
            handle: blank_handle,
            stats,
        })
    }

    pub(crate) fn adopt(&mut self, shape: Shape) -> Result<BrepHandleResult, String> {
        let face_keys = default_face_keys(&shape)?;
        self.adopt_with_keys(shape, face_keys)
    }

    /// Return the originating `BrepBodyModel` for a handle created via `create_from_model_definition`.
    pub fn definition_for_handle(&self, handle: i64) -> Result<&BrepBodyModel, String> {
        let entry = self.entry(handle)?;
        entry.definition.as_ref().ok_or_else(|| {
            format!(
                "transient body handle {handle}: expected a definition-backed body from brep.createFromDefinition"
            )
        })
    }

    /// Return the underlying Martensite `Shape` for a transient body handle.
    ///
    /// Example: `let shape = registry.shape_for_handle(res.handle)?;`
    pub fn shape_for_handle(&self, handle: i64) -> Result<&Shape, String> {
        self.shape(handle)
    }

    pub(crate) fn adopt_with_keys(
        &mut self,
        shape: Shape,
        face_keys: Vec<String>,
    ) -> Result<BrepHandleResult, String> {
        self.adopt_with_definition(shape, face_keys, None)
    }

    pub(crate) fn adopt_with_definition(
        &mut self,
        shape: Shape,
        face_keys: Vec<String>,
        definition: Option<BrepBodyModel>,
    ) -> Result<BrepHandleResult, String> {
        let stats = brep_stats(&shape)?;
        let handle = if self.next_handle <= 0 {
            1
        } else {
            self.next_handle
        };
        self.next_handle = handle + 1;
        self.bodies.insert(
            handle,
            TransientBodyEntry {
                shape,
                face_keys,
                definition,
            },
        );
        Ok(BrepHandleResult { handle, stats })
    }

    pub(crate) fn replace_entry(
        &mut self,
        handle: i64,
        shape: Shape,
        face_keys: Vec<String>,
    ) -> Result<(), String> {
        if !self.bodies.contains_key(&handle) {
            return Err(format!("no transient body with handle {handle}"));
        }
        self.bodies.insert(
            handle,
            TransientBodyEntry {
                shape,
                face_keys,
                definition: None,
            },
        );
        Ok(())
    }

    pub(crate) fn entry(&self, handle: i64) -> Result<&TransientBodyEntry, String> {
        self.bodies
            .get(&handle)
            .ok_or_else(|| format!("no transient body with handle {handle}"))
    }

    pub(crate) fn shape(&self, handle: i64) -> Result<&Shape, String> {
        Ok(&self.entry(handle)?.shape)
    }
}

fn default_face_keys(shape: &Shape) -> Result<Vec<String>, String> {
    let count = count_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    Ok((0..count).map(|i| format!("face:{i}")).collect())
}

pub(crate) fn brep_stats(shape: &Shape) -> Result<BrepBodyStats, String> {
    let solids = count_unique_shapes(shape, ShapeEnum::Solid, ShapeEnum::Shape)?;
    let faces = count_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    let edges = count_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let vertices = count_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let shells = count_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
    let wires = count_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?;
    let solid = solids > 0;
    let volume = if solid {
        let mut props = GProps::new();
        if BRepGProp::volume_properties(shape, &mut props, true, false, false).is_ok() {
            let mass = props.mass();
            if mass.is_finite() { mass.abs() } else { 0.0 }
        } else {
            0.0
        }
    } else {
        0.0
    };
    Ok(BrepBodyStats {
        solid,
        faces: faces as i64,
        edges: edges as i64,
        vertices: vertices as i64,
        shells: shells as i64,
        wires: wires as i64,
        volume,
    })
}

fn build_primitive(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    match args.kind.as_str() {
        "block" => build_block(args),
        "cylinderCone" => build_cylinder_cone(args),
        "sphere" => build_sphere(args),
        "torus" => build_torus(args),
        other => Err(format!(
            "unknown primitive kind {other:?} (want block, cylinderCone, sphere or torus)"
        )),
    }
}

fn build_block(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let min = xyz_arg(args.min.as_deref(), "min")?;
    let max = xyz_arg(args.max.as_deref(), "max")?;
    let mut maker = BRepPrimAPIMakeBox::from_points(
        Point3::new(min[0], min[1], min[2]),
        Point3::new(max[0], max[1], max[2]),
    )
    .map_err(|cause| format!("brep block: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep block solid: {cause}"))
}

fn build_cylinder_cone(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let bottom = xyz_arg(args.bottom.as_deref(), "bottom")?;
    let top = xyz_arg(args.top.as_deref(), "top")?;
    let dx = top[0] - bottom[0];
    let dy = top[1] - bottom[1];
    let dz = top[2] - bottom[2];
    let height = (dx * dx + dy * dy + dz * dz).sqrt();
    if !height.is_finite() || height <= crate::tolerances::SINGULARITY_TOL {
        return Err("brep cylinderCone: bottom and top must be distinct points".into());
    }
    let dir =
        Direction3::new(dx, dy, dz).map_err(|cause| format!("brep cylinderCone axis: {cause}"))?;
    let axes = Axis2::new(Point3::new(bottom[0], bottom[1], bottom[2]), dir)
        .map_err(|cause| format!("brep cylinderCone frame: {cause}"))?;
    let r1 = args.bottom_radius;
    let r2 = args.top_radius;
    if !r1.is_finite() || !r2.is_finite() || r1 < 0.0 || r2 < 0.0 || (r1 == 0.0 && r2 == 0.0) {
        return Err(format!(
            "brep cylinderCone radii ({r1}, {r2}): expected non-negative radii with at least one positive"
        ));
    }
    if (r1 - r2).abs() <= crate::tolerances::SINGULARITY_TOL {
        let mut maker = BRepPrimAPIMakeCylinder::with_axes(axes, r1, height);
        maker
            .solid()
            .map(Shape::from)
            .map_err(|cause| format!("brep cylinder solid: {cause}"))
    } else {
        let mut maker = BRepPrimAPIMakeCone::with_axes(axes, r1, r2, height)
            .map_err(|cause| format!("brep cone: {cause}"))?;
        maker
            .solid()
            .map(Shape::from)
            .map_err(|cause| format!("brep cone solid: {cause}"))
    }
}

fn build_sphere(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let center = xyz_arg(args.center.as_deref(), "center")?;
    if !args.radius.is_finite() || args.radius <= 0.0 {
        return Err(format!(
            "brep sphere radius {}: expected finite positive radius",
            args.radius
        ));
    }
    let mut maker =
        BRepPrimAPIMakeSphere::at_center(Point3::new(center[0], center[1], center[2]), args.radius)
            .map_err(|cause| format!("brep sphere: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep sphere solid: {cause}"))
}

fn build_torus(args: &CreatePrimitiveArgs) -> Result<Shape, String> {
    let center = xyz_arg(args.center.as_deref(), "center")?;
    let axis = xyz_arg(args.axis.as_deref(), "axis")?;
    let dir = Direction3::new(axis[0], axis[1], axis[2])
        .map_err(|cause| format!("brep torus axis: {cause}"))?;
    let axes = Axis2::new(Point3::new(center[0], center[1], center[2]), dir)
        .map_err(|cause| format!("brep torus frame: {cause}"))?;
    if !args.major_radius.is_finite()
        || !args.minor_radius.is_finite()
        || args.major_radius <= 0.0
        || args.minor_radius <= 0.0
    {
        return Err(format!(
            "brep torus radii ({}, {}): expected finite positive major and minor radii",
            args.major_radius, args.minor_radius
        ));
    }
    let mut maker = BRepPrimAPIMakeTorus::with_axes(axes, args.major_radius, args.minor_radius)
        .map_err(|cause| format!("brep torus: {cause}"))?;
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("brep torus solid: {cause}"))
}

pub(crate) fn xyz_arg(values: Option<&[f64]>, label: &str) -> Result<[f64; 3], String> {
    let slice = values.ok_or_else(|| format!("{label}: expected 3 coordinates [x, y, z]"))?;
    if slice.len() != 3 {
        return Err(format!(
            "{label}: expected 3 coordinates [x, y, z], got {}",
            slice.len()
        ));
    }
    let pt = [slice[0], slice[1], slice[2]];
    require_finite_point(pt, label)?;
    Ok(pt)
}

// SPDX-License-Identifier: GPL-2.0-only
//! Session-scoped transient B-Rep handle registry backed by Martensite (#4217).
use crate::kernel::{
    NamedSolid,
    body_queries::{count_unique_shapes, require_finite_point},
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
use martensite_tkmath::gp::Transform3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
    brep_gprop::BRepGProp,
};
use oblikovati_api::wire::{BrepBodyStats, BrepHandleResult, CreatePrimitiveArgs};
use std::collections::BTreeMap;

mod bspline_shell;
mod definition;
mod definition_edges;
mod definition_lumps;
mod definition_surfaces;
mod definition_validate;
mod face_order;
mod face_split;
mod facet_groups;
mod facet_sheet;
mod identical;
mod joined_wire;
mod nurbs;
#[cfg(test)]
mod nurbs_tests;
mod ops;
mod primitives;
mod recorded_trim;
mod shell_nesting;
pub(super) use shell_nesting::nest_solids;
mod stitch_split;
#[cfg(test)]
mod stitch_split_tests;
mod surfacing;
mod wire_chains;

pub(crate) use definition::{DefinitionShape, build_model_definition_shape};
pub(crate) use definition_surfaces::canonical_frame;
pub(crate) use face_order::FaceOrder;
pub(crate) use face_split::{FaceSplitSpec, UvSplitCurve};
pub(crate) use facet_sheet::try_build_facet_sheet;
pub(crate) use nurbs::{build_nurbs_edge, certify_shape};
pub(crate) use recorded_trim::POLE_EDGE;
pub(crate) use stitch_split::BrepOperand;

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
        let shape = primitives::build_primitive(args)?;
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
        let operand = BrepOperand::from_named_solid(solid, history, document)?;
        self.adopt_with_keys(operand.shape, operand.face_keys)
    }

    /// Apply a 4x4 row-major rigid/uniform-scale transform to a transient body in place.
    pub fn transform(&mut self, handle: i64, matrix: &[f64]) -> Result<BrepHandleResult, String> {
        let trsf = parse_transform_matrix(matrix)?;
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
        let blank_shape = self.blank_shape_for_boolean(blank_handle)?;
        let result_shape = run_boolean_op(&blank_shape, tool_shape, operation)?;
        let stats = brep_stats(&result_shape)?;
        let face_keys = default_face_keys(&result_shape)?;
        self.replace_entry(blank_handle, result_shape, face_keys)?;
        Ok(BrepHandleResult {
            handle: blank_handle,
            stats,
        })
    }

    fn blank_shape_for_boolean(&self, blank_handle: i64) -> Result<Shape, String> {
        self.bodies
            .get(&blank_handle)
            .map(|entry| entry.shape.clone())
            .ok_or_else(|| {
                format!(
                    "no transient body with handle {blank_handle} (the blank must be transient)"
                )
            })
    }

    pub(crate) fn adopt(&mut self, shape: Shape) -> Result<BrepHandleResult, String> {
        let face_keys = default_face_keys(&shape)?;
        self.adopt_with_keys(shape, face_keys)
    }

    /// Return the originating `BrepBodyModel` for a handle created via `create_from_model_definition`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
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
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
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
        let handle = self.next_handle.max(1);
        self.next_handle = handle + 1;
        let entry = TransientBodyEntry {
            shape,
            face_keys,
            definition,
        };
        self.bodies.insert(handle, entry);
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
    let solid = count_unique_shapes(shape, ShapeEnum::Solid, ShapeEnum::Shape)? > 0;
    let faces = count_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)? as i64;
    let edges = count_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)? as i64;
    let vertices = count_unique_shapes(shape, ShapeEnum::Vertex, ShapeEnum::Shape)? as i64;
    let shells = count_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)? as i64;
    let wires = count_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)? as i64;
    let volume = if solid { shape_volume(shape) } else { 0.0 };
    Ok(BrepBodyStats {
        solid,
        faces,
        edges,
        vertices,
        shells,
        wires,
        volume,
    })
}

fn shape_volume(shape: &Shape) -> f64 {
    let mut props = GProps::new();
    if BRepGProp::volume_properties(shape, &mut props, true, false, false).is_ok() {
        let mass = props.mass();
        if mass.is_finite() { mass.abs() } else { 0.0 }
    } else {
        0.0
    }
}

fn parse_transform_matrix(matrix: &[f64]) -> Result<Transform3, String> {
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
    Ok(trsf)
}

fn run_boolean_op(blank: &Shape, tool: &Shape, operation: &str) -> Result<Shape, String> {
    match operation {
        "union" => BRepAlgoAPIFuse::from_shapes(blank, tool)
            .map(|op| op.shape().to_shape())
            .map_err(|cause| format!("brep boolean union: {cause}")),
        "difference" => BRepAlgoAPICut::from_shapes(blank, tool)
            .map(|op| op.shape().to_shape())
            .map_err(|cause| format!("brep boolean difference: {cause}")),
        "intersect" => BRepAlgoAPICommon::from_shapes(blank, tool)
            .map(|op| op.shape().to_shape())
            .map_err(|cause| format!("brep boolean intersect: {cause}")),
        other => Err(format!(
            "unknown boolean operation {other:?} (want union, difference or intersect)"
        )),
    }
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

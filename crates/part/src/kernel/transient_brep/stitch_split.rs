// SPDX-License-Identifier: GPL-2.0-only
//! Transient B-Rep stitching: sew operand bodies into one solid or one sheet quilt.
use super::{TransientBrepRegistry, certify_shape, default_face_keys};
use crate::kernel::{
    NamedSolid,
    body_queries::{collect_unique_shapes, hex_key, shape_to_brep_model},
    checked_shape,
    prism::stitch_shapes,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel, history::DocumentEditHistory,
    identity::DocumentGuid,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_api::wire::BrepHandleResult;
use std::collections::BTreeSet;

/// A detached body copy with one reference key per face, in face order.
///
/// Example: `let operand = registry.operand_from_handle(handle)?;`
pub(crate) struct BrepOperand {
    pub(crate) shape: Shape,
    pub(crate) face_keys: Vec<String>,
}

impl BrepOperand {
    /// Copy a document body and keep its named face keys.
    /// Example: `BrepOperand::from_named_solid(solid, history, document)?`.
    pub(crate) fn from_named_solid(
        solid: &NamedSolid,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        let source = solid.native_shape(history, document)?;
        let faces = collect_unique_shapes(source, ShapeEnum::Face, ShapeEnum::Shape)?;
        let mut face_keys = default_face_keys(source)?;
        for key in solid
            .face_reference_keys(history, document)
            .unwrap_or_default()
        {
            if let Ok(native) = solid.native_face(history, document, &key)
                && let Some(pos) = faces.iter().position(|face| face.is_same(native))
            {
                face_keys[pos] = hex_key(&key);
            }
        }
        Self::detached(source, face_keys)
    }

    /// Pair each face with its key. Example: `operand.keyed_faces()?`.
    pub(crate) fn keyed_faces(&self) -> Result<Vec<(Shape, String)>, String> {
        let faces = collect_unique_shapes(&self.shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        if faces.len() != self.face_keys.len() {
            return Err(format!(
                "transient body has {} face keys: expected one key for each of its {} faces",
                self.face_keys.len(),
                faces.len()
            ));
        }
        Ok(faces.into_iter().zip(self.face_keys.clone()).collect())
    }

    // Sewing and Boolean operators can raise tolerances on their arguments, so an operand never
    // shares topology with the document body or the handle it came from.
    fn detached(source: &Shape, face_keys: Vec<String>) -> Result<Self, String> {
        let mut copier = checked_shape::copy_shape(source, "transient brep operand")
            .map_err(|cause| cause.to_string())?;
        let shape = copier.shape().map_err(|cause| cause.to_string())?.clone();
        Ok(Self { shape, face_keys })
    }
}

impl TransientBrepRegistry {
    /// Copy a transient body as an operand. Example: `registry.operand_from_handle(1)?`.
    pub(crate) fn operand_from_handle(&self, handle: i64) -> Result<BrepOperand, String> {
        let entry = self.entry(handle)?;
        BrepOperand::detached(&entry.shape, entry.face_keys.clone())
    }

    /// Return the recipe model of a handle: the definition that created it, or its extracted B-rep.
    /// A stitched or split body has no definition, but it can still become a base feature.
    /// Example: `registry.model_for_handle(stitched.handle)?`.
    pub(crate) fn model_for_handle(&self, handle: i64) -> Result<BrepBodyModel, String> {
        let entry = self.entry(handle)?;
        match &entry.definition {
            Some(definition) => Ok(definition.clone()),
            None => shape_to_brep_model(&entry.shape, true, false),
        }
    }

    /// Sew `operands` within `tolerance_cm` and adopt the result under a new handle.
    ///
    /// The result is a solid when the sewn shell is closed and `maintain_as_surface` is false;
    /// otherwise it is a sheet quilt, which the returned `stats.solid` reports.
    /// Example: `registry.stitch(&[top, side], 1.0e-2, false)?`.
    pub(crate) fn stitch(
        &mut self,
        operands: &[BrepOperand],
        tolerance_cm: f64,
        maintain_as_surface: bool,
    ) -> Result<BrepHandleResult, String> {
        if operands.len() < 2 {
            return Err(format!(
                "sources count {}: expected at least two bodies to stitch",
                operands.len()
            ));
        }
        let shapes: Vec<Shape> = operands.iter().map(|op| op.shape.clone()).collect();
        let (stitched, sewing) = stitch_shapes(&shapes, tolerance_cm, maintain_as_surface)?;
        certify_shape(&stitched, "stitched body")?;
        let sources = collect_stitched_sources(operands, &sewing)?;
        let face_keys = carried_face_keys(&stitched, &sources)?;
        self.adopt_with_keys(stitched, face_keys)
    }
}

fn collect_stitched_sources(
    operands: &[BrepOperand],
    sewing: &martensite_tktopalgo::brep_builder_api::BRepBuilderAPISewing,
) -> Result<Vec<(Shape, String)>, String> {
    let mut sources = Vec::new();
    for operand in operands {
        for (face, key) in operand.keyed_faces()? {
            sources.push((sewing.modified(&face), key));
        }
    }
    Ok(sources)
}

/// Give each result face the key of its source face. A key that two sources share (each transient
/// body numbers its faces from `face:0`) cannot stay unique, so those faces are numbered again.
fn carried_face_keys(result: &Shape, sources: &[(Shape, String)]) -> Result<Vec<String>, String> {
    let faces = collect_unique_shapes(result, ShapeEnum::Face, ShapeEnum::Shape)?;
    let mut keys = default_face_keys(result)?;
    let mut used = BTreeSet::new();
    for (index, face) in faces.iter().enumerate() {
        let source = sources.iter().find(|(shape, _)| shape.is_same(face));
        if let Some((_, key)) = source
            && !key.starts_with("face:")
            && used.insert(key.as_str())
        {
            keys[index].clone_from(key);
        }
    }
    Ok(keys)
}

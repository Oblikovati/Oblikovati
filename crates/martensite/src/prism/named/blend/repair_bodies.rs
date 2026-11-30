// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep Unstitch, Stitch, Reverse Normal, and Heal Errors evaluation for Repair Bodies (#3918).
use super::repair_bodies_diag::{
    RepairBodyDiagnostic, RepairFaceNormalArrow, diagnose_shape_orientation,
    face_centroid_and_normal, preview_patch_triangles,
};
use super::thicken_offset_chain::collect_shapes;
use super::*;
use crate::prism::mesh::{DisplayTriangle, PrismMeshOptions};
use martensite_tkbrep::topods::{self, Builder, Shape, Shell, Solid};
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeSolid, BRepBuilderAPISewing};
use oblikovati_model::feature::{
    FeatureId,
    repair_bodies::{RepairBodyOperation, ResolvedRepairBodies},
};

impl NamedSolid {
    /// Evaluate ordered Repair Bodies operations on this body while preserving its lineage key.
    /// Example: `body.evaluate_repair_bodies_result(history, doc, feature, &input)?`.
    pub(in crate::prism::named) fn evaluate_repair_bodies_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedRepairBodies,
    ) -> Result<NamedSolid, String> {
        let base_shape = self.repair_native_shape();
        let mut copier = crate::checked_shape::copy_shape(base_shape, "repair bodies input")
            .map_err(|cause| cause.to_string())?;
        let mut shape = copier.shape().map_err(|cause| cause.to_string())?.clone();

        for op in &input.operations {
            shape = apply_repair_operation(&shape, op)?;
        }

        let primary_body = self.body_reference_key(history, document)?.to_vec();
        let deleted = self.repair_prior_non_body_keys(history, document, &primary_body)?;
        let resolution = match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        };
        let topology = BlendNamedTopology::from_repair_shape_preserving_body(
            history,
            document,
            feature,
            primary_body,
            deleted,
            shape,
            resolution,
        )?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    /// Run exact B-rep manifold orientation diagnostics (`Find Errors`) on this body.
    /// Example: `let diag = body.diagnose_repair_errors()?;`.
    pub fn diagnose_repair_errors(&self) -> Result<RepairBodyDiagnostic, String> {
        diagnose_shape_orientation(self.repair_native_shape())
    }

    /// Resolve the canonical 0-based face index corresponding to a named face reference key.
    /// Example: `let idx = body.repair_face_index_of_key(&history, doc, &face_key)?`.
    pub fn repair_face_index_of_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<usize, String> {
        let keys = self.face_reference_keys(history, document)?;
        keys.iter()
            .position(|key| key.as_slice() == face_key)
            .ok_or_else(|| "repair face key: expected a live named face on the repair body".into())
    }

    /// Compute the 3D anchor and outward unit normal of a named face for Reverse Normal preview.
    /// Example: `let arrow = body.repair_face_normal_arrow(&history, doc, &face_key)?`.
    pub fn repair_face_normal_arrow(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<RepairFaceNormalArrow, String> {
        let face = self.native_face(history, document, face_key)?;
        face_centroid_and_normal(face)
    }

    /// Compute the 3D anchor and outward unit normal of a face by canonical 0-based index.
    pub fn repair_face_normal_arrow_by_index(
        &self,
        face_index: usize,
    ) -> Result<RepairFaceNormalArrow, String> {
        let faces = collect_shapes(self.repair_native_shape(), ShapeEnum::Face)?;
        let face = faces.get(face_index).ok_or_else(|| {
            format!(
                "repair face index {face_index}: expected index < {}",
                faces.len()
            )
        })?;
        face_centroid_and_normal(face)
    }

    /// Build a real planar B-rep Boundary Patch preview mesh from selected named edge keys.
    /// Example: `let tris = body.repair_boundary_patch_triangles(&history, doc, &edges, opts)?`.
    pub fn repair_boundary_patch_triangles(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_keys: &[Vec<u8>],
        options: PrismMeshOptions,
    ) -> Result<Vec<DisplayTriangle>, String> {
        let edges: Vec<Shape> = edge_keys
            .iter()
            .map(|key| self.repair_native_edge(history, document, key).cloned())
            .collect::<Result<_, _>>()?;
        preview_patch_triangles(&edges, options)
    }

    fn repair_native_shape(&self) -> &Shape {
        match self {
            Self::Prism(body) => &body.snapshot.shape,
            Self::Derived(body) => body.raw_shape(),
        }
    }

    fn repair_native_edge<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<&'a Shape, String> {
        match self {
            Self::Prism(body) => body
                .subentity_bindings
                .as_ref()
                .ok_or("repair edge: expected certified subentities")?
                .bind(history, document, key, 2)
                .map(|entry| &entry.shape),
            Self::Derived(body) => body.native_edge(history, document, key),
        }
    }

    fn repair_prior_non_body_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        primary_body: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys = self.reference_keys(history, document)?;
        keys.extend(self.subentity_reference_keys(history, document)?);
        if let Self::Derived(body) = self {
            keys.extend(body.live_keys().iter().cloned());
            keys.extend(body.deleted_keys().iter().cloned());
        }
        keys.retain(|k| k.as_slice() != primary_body);
        keys.sort();
        keys.dedup();
        Ok(keys)
    }
}

fn apply_repair_operation(shape: &Shape, op: &RepairBodyOperation) -> Result<Shape, String> {
    match op {
        RepairBodyOperation::UnstitchFaces { face_indices } => {
            unstitch_faces_to_surface_shell(shape, face_indices)
        }
        RepairBodyOperation::StitchBody { tolerance_cm, .. } => {
            stitch_shell_to_solid(shape, *tolerance_cm)
        }
        RepairBodyOperation::ReverseNormalFace { face_index } => {
            reverse_face_orientations(shape, &[*face_index])
        }
        RepairBodyOperation::ReverseNormalLump => {
            let count = collect_shapes(shape, ShapeEnum::Face)?.len();
            let all: Vec<usize> = (0..count).collect();
            reverse_face_orientations(shape, &all)
        }
        RepairBodyOperation::HealErrors { .. } => heal_face_orientations(shape),
    }
}

fn unstitch_faces_to_surface_shell(shape: &Shape, face_indices: &[usize]) -> Result<Shape, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err("repair unstitch: expected a body with faces".into());
    }
    for &idx in face_indices {
        if idx >= faces.len() {
            return Err(format!(
                "repair unstitch face index {idx}: expected index < {}",
                faces.len()
            ));
        }
    }
    // Detach selected face(s) from the closed solid into an open surface shell (`ShapeEnum::Shell`),
    // keeping all faces in stable canonical order so subsequent Stitch re-sews them cleanly.
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for (idx, face) in faces.iter().enumerate() {
        let added = if face_indices.contains(&idx) {
            let mut copy = crate::checked_shape::copy_shape(face, "unstitch face")
                .map_err(|cause| cause.to_string())?;
            copy.shape().map_err(|cause| cause.to_string())?.clone()
        } else {
            face.clone()
        };
        builder
            .add(&mut shell_shape, &added)
            .map_err(|cause| format!("repair unstitch shell build: {cause}"))?;
    }
    Ok(shell_shape)
}

fn stitch_shell_to_solid(shape: &Shape, tolerance_cm: f64) -> Result<Shape, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err("repair stitch: expected a body with faces to stitch".into());
    }
    let mut sewing = BRepBuilderAPISewing::new(tolerance_cm.max(1.0e-4), true, true, true, false);
    for face in &faces {
        sewing
            .add(face)
            .map_err(|cause| format!("repair stitch add face: {cause}"))?;
    }
    sewing
        .perform(&ProgressRange::default())
        .map_err(|cause| format!("repair stitch perform: {cause}"))?;
    let sewn = sewing.sewed_shape().clone();
    if sewn.is_null() {
        return Err("repair stitch: sewing produced a null shape".into());
    }
    let shells = collect_shapes(&sewn, ShapeEnum::Shell)?;
    let Some(shell_shape) = shells.into_iter().next() else {
        return Err("repair stitch: expected a closed shell from sewing".into());
    };
    let shell = topods::shell(&shell_shape).map_err(|cause| cause.to_string())?;
    let solid_shape: Shape =
        match BRepBuilderAPIMakeSolid::from_shell(&shell).and_then(|maker| maker.solid()) {
            Ok(solid) => solid.into(),
            Err(_) => {
                let mut solid = Solid::default();
                let builder = Builder;
                builder.make_solid(&mut solid);
                let mut s = solid.into_shape();
                builder
                    .add(&mut s, &shell_shape)
                    .map_err(|cause| format!("repair stitch solid build: {cause}"))?;
                s
            }
        };
    orient_positive_solid(solid_shape, "repair stitch")
}

fn orient_positive_solid(shape: Shape, label: &str) -> Result<Shape, String> {
    let solids = collect_shapes(&shape, ShapeEnum::Solid)?;
    let Some(solid) = solids.into_iter().next() else {
        return Err(format!("{label}: expected a closed solid result"));
    };
    let props = crate::checked_shape::analytic_properties(&solid, label)
        .map_err(|cause| cause.to_string())?;
    let solid = if props.volume < 0.0 {
        let mut rebuilt = Solid::default();
        let builder = Builder;
        builder.make_solid(&mut rebuilt);
        let mut rebuilt_shape = rebuilt.into_shape();
        for mut shell in collect_shapes(&solid, ShapeEnum::Shell)? {
            shell.reverse();
            builder
                .add(&mut rebuilt_shape, &shell)
                .map_err(|cause| cause.to_string())?;
        }
        rebuilt_shape
    } else {
        solid
    };
    let final_props = crate::checked_shape::analytic_properties(&solid, label)
        .map_err(|cause| cause.to_string())?;
    if !final_props.volume.is_finite() || final_props.volume <= 0.0 {
        return Err(format!(
            "{label}: expected positive finite solid volume, got {}",
            final_props.volume
        ));
    }
    Ok(solid)
}

fn reverse_face_orientations(shape: &Shape, flip_indices: &[usize]) -> Result<Shape, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err("repair reverse normal: expected a body with faces".into());
    }
    for &idx in flip_indices {
        if idx >= faces.len() {
            return Err(format!(
                "repair reverse normal face index {idx}: expected index < {}",
                faces.len()
            ));
        }
    }
    let is_solid = matches!(shape.shape_type(), Ok(ShapeEnum::Solid));
    let builder = Builder;
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for (idx, face) in faces.into_iter().enumerate() {
        let mut next = face;
        if flip_indices.contains(&idx) {
            next.reverse();
        }
        builder
            .add(&mut shell_shape, &next)
            .map_err(|cause| format!("repair reverse normal shell: {cause}"))?;
    }
    if !is_solid {
        return Ok(shell_shape);
    }
    let mut solid = Solid::default();
    builder.make_solid(&mut solid);
    let mut solid_shape = solid.into_shape();
    builder
        .add(&mut solid_shape, &shell_shape)
        .map_err(|cause| format!("repair reverse normal solid: {cause}"))?;
    Ok(solid_shape)
}

fn heal_face_orientations(shape: &Shape) -> Result<Shape, String> {
    let diag = diagnose_shape_orientation(shape)?;
    let healed = if diag.flipped_face_indices.is_empty() {
        shape.clone()
    } else {
        reverse_face_orientations(shape, &diag.flipped_face_indices)?
    };
    let healed = if diag.is_closed_solid {
        orient_positive_solid(healed, "repair heal errors")?
    } else {
        healed
    };
    let after = diagnose_shape_orientation(&healed)?;
    if after.face_orientation_issues != 0 {
        return Err(format!(
            "repair heal errors: {} orientation issues remained after healing",
            after.face_orientation_issues
        ));
    }
    Ok(healed)
}

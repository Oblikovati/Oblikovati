// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep Unstitch, Stitch, Reverse Normal, and Heal Errors evaluation for Repair Bodies (#3918).
use super::repair_bodies_diag::{
    RepairBodyDiagnostic, RepairFaceNormalArrow, diagnose_shape_orientation,
    face_centroid_and_normal, preview_patch_triangles,
};
use super::thicken_offset_chain::collect_shapes;
use super::*;
use crate::feature::{
    FeatureId,
    repair_bodies::{RepairBodyOperation, ResolvedRepairBodies},
};
use crate::kernel::prism::mesh::{DisplayTriangle, PrismMeshOptions};
use martensite_tkbrep::topods::{self, Builder, Shape, Shell, Solid};
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeSolid, BRepBuilderAPISewing};

impl NamedSolid {
    /// Evaluate ordered Repair Bodies operations on this body while preserving its lineage key.
    /// Example: `body.evaluate_repair_bodies_result(history, doc, feature, &input)?`.
    pub(in crate::kernel::prism::named) fn evaluate_repair_bodies_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedRepairBodies,
    ) -> Result<NamedSolid, String> {
        let mut copier = crate::kernel::checked_shape::copy_shape(
            self.repair_native_shape(),
            "repair bodies input",
        )
        .map_err(|cause| cause.to_string())?;
        let mut shape = copier.shape().map_err(|c| c.to_string())?.clone();
        for op in &input.operations {
            shape = apply_repair_operation(&shape, op)?;
        }
        self.wrap_repaired_shape(history, document, feature, shape)
    }

    fn wrap_repaired_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let preserved = self.preserved_repair_body(history, document, feature, shape)?;
        let topology = BlendNamedTopology::from_repair_shape_preserving_body(preserved)?
            .inherit_splits_from(self);
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn preserved_repair_body<'a>(
        &self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<PreservedDerivedBody<'a>, String> {
        let primary_body = self.body_reference_key(history, document)?.to_vec();
        let deleted = self.prior_non_body_keys(history, document, &primary_body)?;
        Ok(PreservedDerivedBody {
            history,
            document,
            feature,
            primary_body,
            deleted,
            shape,
            resolution: self.repair_resolution(),
        })
    }

    fn repair_resolution(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }

    /// Run exact B-rep manifold orientation diagnostics (`Find Errors`) on this body.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::kernel::NamedSolid;
    /// fn check(body: &NamedSolid) {
    ///     let _ = body.diagnose_repair_errors();
    /// }
    /// ```ignore
    pub fn diagnose_repair_errors(&self) -> Result<RepairBodyDiagnostic, String> {
        diagnose_shape_orientation(self.repair_native_shape())
    }

    /// Resolve the canonical 0-based face index corresponding to a named face reference key.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_foundation::DocumentGuid;
    /// use oblikovati_part::kernel::{DocumentEditHistory, NamedSolid};
    /// fn resolve(body: &NamedSolid, history: &DocumentEditHistory, doc: DocumentGuid, key: &[u8]) {
    ///     let _ = body.repair_face_index_of_key(history, doc, key);
    /// }
    /// ```ignore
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
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_foundation::DocumentGuid;
    /// use oblikovati_part::kernel::{DocumentEditHistory, NamedSolid};
    /// fn arrow(body: &NamedSolid, history: &DocumentEditHistory, doc: DocumentGuid, key: &[u8]) {
    ///     let _ = body.repair_face_normal_arrow(history, doc, key);
    /// }
    /// ```ignore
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
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::kernel::NamedSolid;
    /// fn arrow(body: &NamedSolid) {
    ///     let _ = body.repair_face_normal_arrow_by_index(0);
    /// }
    /// ```ignore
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
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_foundation::DocumentGuid;
    /// use oblikovati_part::kernel::{DocumentEditHistory, NamedSolid, PrismMeshOptions};
    /// fn patch(body: &NamedSolid, h: &DocumentEditHistory, doc: DocumentGuid, edges: &[Vec<u8>], opts: PrismMeshOptions) {
    ///     let _ = body.repair_boundary_patch_triangles(h, doc, edges, opts);
    /// }
    /// ```ignore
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

fn validate_face_indices(faces: &[Shape], indices: &[usize], label: &str) -> Result<(), String> {
    if faces.is_empty() {
        return Err(format!("{label}: expected a body with faces"));
    }
    for &idx in indices {
        if idx >= faces.len() {
            return Err(format!(
                "{label} face index {idx}: expected index < {}",
                faces.len()
            ));
        }
    }
    Ok(())
}

fn unstitch_faces_to_surface_shell(shape: &Shape, face_indices: &[usize]) -> Result<Shape, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    validate_face_indices(&faces, face_indices, "repair unstitch")?;
    let (builder, mut shell) = (Builder, Shell::default());
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for (idx, face) in faces.iter().enumerate() {
        let added = if face_indices.contains(&idx) {
            let mut copy = crate::kernel::checked_shape::copy_shape(face, "unstitch face")
                .map_err(|c| c.to_string())?;
            copy.shape().map_err(|c| c.to_string())?.clone()
        } else {
            face.clone()
        };
        builder
            .add(&mut shell_shape, &added)
            .map_err(|c| format!("repair unstitch shell build: {c}"))?;
    }
    Ok(shell_shape)
}

fn stitch_shell_to_solid(shape: &Shape, tolerance_cm: f64) -> Result<Shape, String> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err("repair stitch: expected a body with faces to stitch".into());
    }
    let sew_tolerance = tolerance_cm.max(crate::tolerances::PLANARITY_SEW_TOL);
    let shell_shape = sew_faces_to_shell(&faces, sew_tolerance)?;
    let solid_shape = build_solid_from_sewn_shell(&shell_shape)?;
    harmonize_stitched_tolerances(&solid_shape, sew_tolerance)?;
    orient_positive_solid(solid_shape, "repair stitch")
}

fn sew_faces_to_shell(faces: &[Shape], sew_tolerance: f64) -> Result<Shape, String> {
    let mut sewing = BRepBuilderAPISewing::new(sew_tolerance, true, true, true, false);
    for face in faces {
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
    shells
        .into_iter()
        .next()
        .ok_or_else(|| "repair stitch: expected a closed shell from sewing".into())
}

fn build_solid_from_sewn_shell(shell_shape: &Shape) -> Result<Shape, String> {
    let shell = topods::shell(shell_shape).map_err(|cause| cause.to_string())?;
    if let Ok(solid) = BRepBuilderAPIMakeSolid::from_shell(&shell).and_then(|maker| maker.solid()) {
        return Ok(solid.into());
    }
    let mut solid = Solid::default();
    let builder = Builder;
    builder.make_solid(&mut solid);
    let mut solid_shape = solid.into_shape();
    builder
        .add(&mut solid_shape, shell_shape)
        .map_err(|cause| format!("repair stitch solid build: {cause}"))?;
    Ok(solid_shape)
}

fn harmonize_stitched_tolerances(shape: &Shape, tolerance_cap_cm: f64) -> Result<(), String> {
    // STEP transfer and BRepBuilderAPISewing estimate edge tolerances with 23-point sampling,
    // which can slightly under-report exact curve-on-surface deviation on BSpline faces (#3918).
    // Measure exact edge deviations without moving geometry, then harmonize vertex >= edge >= face.
    martensite_tktopalgo::brep_lib::update_edge_tolerance(
        shape,
        crate::tolerances::CONFUSION_TOL,
        tolerance_cap_cm,
    )
    .map_err(|cause| format!("repair stitch edge tolerance update: {cause}"))?;
    martensite_tktopalgo::brep_lib::update_tolerances(shape, false)
        .map_err(|cause| format!("repair stitch tolerance harmonize: {cause}"))?;
    crate::kernel::checked_shape::measured_tolerances(shape, tolerance_cap_cm, "repair stitch")
        .map_err(|cause| cause.to_string())?;
    Ok(())
}

fn orient_positive_solid(shape: Shape, label: &str) -> Result<Shape, String> {
    let solid = super::thicken_offset_chain::ensure_positive_solid(shape, label)?;
    let final_props = crate::kernel::checked_shape::analytic_properties(&solid, label)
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
    validate_face_indices(&faces, flip_indices, "repair reverse normal")?;
    let shell_shape = build_flipped_shell(faces, flip_indices)?;
    if !matches!(shape.shape_type(), Ok(ShapeEnum::Solid)) {
        return Ok(shell_shape);
    }
    let mut solid = Solid::default();
    Builder.make_solid(&mut solid);
    let mut solid_shape = solid.into_shape();
    Builder
        .add(&mut solid_shape, &shell_shape)
        .map_err(|c| format!("repair reverse normal solid: {c}"))?;
    Ok(solid_shape)
}

fn build_flipped_shell(faces: Vec<Shape>, flip_indices: &[usize]) -> Result<Shape, String> {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for (idx, mut face) in faces.into_iter().enumerate() {
        if flip_indices.contains(&idx) {
            face.reverse();
        }
        Builder
            .add(&mut shell_shape, &face)
            .map_err(|c| format!("repair reverse normal shell: {c}"))?;
    }
    Ok(shell_shape)
}

fn heal_face_orientations(shape: &Shape) -> Result<Shape, String> {
    let diag = diagnose_shape_orientation(shape)?;
    let mut healed = if diag.flipped_face_indices.is_empty() {
        shape.clone()
    } else {
        reverse_face_orientations(shape, &diag.flipped_face_indices)?
    };
    if diag.is_closed_solid {
        healed = orient_positive_solid(healed, "repair heal errors")?;
    }
    let after = diagnose_shape_orientation(&healed)?;
    if after.face_orientation_issues != 0 {
        return Err(format!(
            "repair heal errors: {} orientation issues remained after healing",
            after.face_orientation_issues
        ));
    }
    Ok(healed)
}

// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Modify Copy Object B-rep evaluation into surface and composite shells (#3918).
use crate::feature::{
    FeatureId,
    copy_object::{CopyObjectMethod, CopyObjectOutput, ResolvedCopyObject},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid, PreservedDerivedBody, PrismResolution,
};
use martensite_tkbrep::{
    topexp::Explorer,
    topods::{Builder, Shape, Shell},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Copy Object feature into an isolated Martensite surface or composite shell.
    pub(crate) fn evaluate_named_copy_object(
        &mut self,
        feature: FeatureId,
        sources: &[&NamedSolid],
        target: Option<&NamedSolid>,
        input: ResolvedCopyObject,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, msg| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
        };
        if sources.is_empty() {
            return Err(failure(
                EvaluationFailureKind::InvalidReference,
                "copy object sources []: expected at least one source body".into(),
            ));
        }

        let resolution = target
            .and_then(body_resolution)
            .or_else(|| sources.first().and_then(|body| body_resolution(body)));

        let mut faces = Vec::new();
        if let Some(existing) = target {
            collect_copied_faces(existing, self.history, self.document, &mut faces)
                .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        }
        for source in sources {
            collect_copied_faces(source, self.history, self.document, &mut faces)
                .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        }
        if faces.is_empty() {
            return Err(failure(
                EvaluationFailureKind::InvalidResult,
                "copy object faces 0: expected at least one B-rep face".into(),
            ));
        }

        let shell_shape = build_surface_shell(&faces)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let tag = match input.output {
            CopyObjectOutput::Surface => "copy-object-surface",
            CopyObjectOutput::Composite => "copy-object-composite",
            CopyObjectOutput::RepairedGeometry => "copy-object-repair",
        };
        let topology = match (input.method, input.existing_target) {
            (CopyObjectMethod::JoinExisting, Some(primary_body)) => {
                BlendNamedTopology::from_copy_object_shell_preserving_body(
                    tag,
                    PreservedDerivedBody {
                        history: self.history,
                        document: self.document,
                        feature,
                        primary_body,
                        deleted: Vec::new(),
                        shape: shell_shape,
                        resolution,
                    },
                )
            }
            _ => BlendNamedTopology::from_copy_object_shell(
                self.history,
                self.document,
                feature,
                tag,
                shell_shape,
                resolution,
            ),
        }
        .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;

        let result = NamedSolid::Derived(Box::new(topology));
        let area = result
            .surface_area_mm2(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        if !area.is_finite() || area <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            return Err(failure(
                EvaluationFailureKind::InvalidResult,
                format!("copy object area {area:.6} mm^2: expected a positive-area surface"),
            ));
        }
        Ok(result)
    }
}

fn body_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|c| c.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

fn collect_copied_faces(
    body: &NamedSolid,
    history: &crate::history::DocumentEditHistory,
    document: crate::identity::DocumentGuid,
    out: &mut Vec<Shape>,
) -> Result<(), String> {
    let native = body.native_shape(history, document)?;
    let mut isolated = crate::kernel::checked_shape::copy_shape(native, "copy object source body")
        .map_err(|cause| cause.to_string())?;
    let shape = isolated.shape().map_err(|cause| cause.to_string())?;
    let mut explorer =
        Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).map_err(|e| e.to_string())?;
    while explorer.more() {
        out.push(explorer.current().clone());
        explorer.next().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn build_surface_shell(faces: &[Shape]) -> Result<Shape, String> {
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    for face in faces {
        builder
            .add(&mut shape, face)
            .map_err(|cause| format!("copy object add face: {cause}"))?;
    }
    Ok(shape)
}

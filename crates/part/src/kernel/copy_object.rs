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
        let resolution = copy_object_resolution(sources, target);
        let shell = self.build_copy_object_shell(feature, sources, target)?;
        let topo = self.build_copy_object_topology(feature, input, shell, resolution)?;
        let result = NamedSolid::Derived(Box::new(topo));
        self.verify_copy_object_area(feature, &result)?;
        Ok(result)
    }

    fn build_copy_object_shell(
        &self,
        feature: FeatureId,
        sources: &[&NamedSolid],
        target: Option<&NamedSolid>,
    ) -> Result<Shape, PartFeatureFailure<EvaluationFailure>> {
        if sources.is_empty() {
            let msg = "copy object sources []: expected at least one source body".into();
            return Err(copy_failure(
                feature,
                EvaluationFailureKind::InvalidReference,
                msg,
            ));
        }
        let faces = self.collect_all_copied_faces(feature, sources, target)?;
        build_surface_shell(&faces)
            .map_err(|m| copy_failure(feature, EvaluationFailureKind::InvalidResult, m))
    }

    fn collect_all_copied_faces(
        &self,
        feature: FeatureId,
        sources: &[&NamedSolid],
        target: Option<&NamedSolid>,
    ) -> Result<Vec<Shape>, PartFeatureFailure<EvaluationFailure>> {
        let mut faces = Vec::new();
        for body in target.into_iter().chain(sources.iter().copied()) {
            collect_copied_faces(body, self.history, self.document, &mut faces)
                .map_err(|msg| copy_failure(feature, EvaluationFailureKind::InvalidResult, msg))?;
        }
        if faces.is_empty() {
            return Err(copy_failure(
                feature,
                EvaluationFailureKind::InvalidResult,
                "copy object faces 0: expected at least one B-rep face".into(),
            ));
        }
        Ok(faces)
    }

    fn build_copy_object_topology(
        &mut self,
        feature: FeatureId,
        input: ResolvedCopyObject,
        shell: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<BlendNamedTopology, PartFeatureFailure<EvaluationFailure>> {
        let tag = copy_object_tag(input.output);
        let built = match (input.method, input.existing_target) {
            (CopyObjectMethod::JoinExisting, Some(primary)) => {
                self.preserve_copy_object_body(feature, tag, primary, shell, resolution)
            }
            _ => self.new_copy_object_body(feature, tag, shell, resolution),
        };
        built.map_err(|m| copy_failure(feature, EvaluationFailureKind::InvalidReference, m))
    }

    fn new_copy_object_body(
        &mut self,
        feature: FeatureId,
        tag: &str,
        shell: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<BlendNamedTopology, String> {
        BlendNamedTopology::from_copy_object_shell(
            self.history,
            self.document,
            feature,
            tag,
            shell,
            resolution,
        )
    }

    fn preserve_copy_object_body(
        &mut self,
        feature: FeatureId,
        tag: &str,
        primary_body: Vec<u8>,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<BlendNamedTopology, String> {
        let preserved = PreservedDerivedBody {
            history: self.history,
            document: self.document,
            feature,
            primary_body,
            deleted: Vec::new(),
            shape,
            resolution,
        };
        BlendNamedTopology::from_copy_object_shell_preserving_body(tag, preserved)
    }

    fn verify_copy_object_area(
        &self,
        feature: FeatureId,
        result: &NamedSolid,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let area = result
            .surface_area_mm2(self.history, self.document)
            .map_err(|msg| copy_failure(feature, EvaluationFailureKind::InvalidResult, msg))?;
        if !area.is_finite() || area <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            return Err(copy_failure(
                feature,
                EvaluationFailureKind::InvalidResult,
                format!("copy object area {area:.6} mm^2: expected a positive-area surface"),
            ));
        }
        Ok(())
    }
}

fn copy_failure(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

fn copy_object_tag(output: CopyObjectOutput) -> &'static str {
    match output {
        CopyObjectOutput::Surface => "copy-object-surface",
        CopyObjectOutput::Composite => "copy-object-composite",
        CopyObjectOutput::RepairedGeometry => "copy-object-repair",
    }
}

fn copy_object_resolution(
    sources: &[&NamedSolid],
    target: Option<&NamedSolid>,
) -> Option<PrismResolution> {
    target
        .and_then(body_resolution)
        .or_else(|| sources.first().and_then(|body| body_resolution(body)))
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

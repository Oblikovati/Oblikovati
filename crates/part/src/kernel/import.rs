// SPDX-License-Identifier: GPL-2.0-only
//! Import the bodies of an STL or a STEP file.
use crate::feature::{
    FeatureId,
    imported_model::{ImportedFileKind, ResolvedImportedModel},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
    body_queries::hex_key,
    prism::named::solid::eval_helpers::prism_failure_kind,
    step_bodies::{ExchangeBody, read_step_bodies},
    stl_shape::read_scaled_stl,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use std::{borrow::Cow, path::Path};

const SCALE_EPSILON: f64 = 1e-12;

/// One imported body.
pub(crate) struct ImportedBody {
    pub(crate) body: NamedSolid,
    /// The reference key of the body (hexadecimal digits), and the name that the file gives it.
    pub(crate) name: Option<(String, String)>,
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_imported_model(
        &mut self,
        feature: FeatureId,
        input: &ResolvedImportedModel,
    ) -> Result<Vec<ImportedBody>, PartFeatureFailure<EvaluationFailure>> {
        self.record_evaluation();
        let bodies = imported_bodies(input).map_err(|msg| {
            prism_failure_kind(feature, EvaluationFailureKind::InvalidResult, msg)
        })?;
        let outputs = (0..).zip(bodies);
        let named = outputs.map(|(output, found)| self.name_import((feature, output), found));
        named.collect()
    }

    fn name_import(
        &self,
        (feature, output): (FeatureId, u32),
        ExchangeBody { shape, name }: ExchangeBody,
    ) -> Result<ImportedBody, PartFeatureFailure<EvaluationFailure>> {
        let body = self.named_import_solid((feature, output), shape)?;
        let key = body
            .body_reference_key(self.history, self.document)
            .map(hex_key)
            .map_err(|cause| import_ref_failure(feature, cause))?;
        let name = name.map(|n| (key, n));
        Ok(ImportedBody { body, name })
    }

    fn named_import_solid(
        &self,
        (feature, output): (FeatureId, u32),
        shape: Shape,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let resolution = self.source_body_resolution(&shape).map_err(|msg| {
            prism_failure_kind(feature, EvaluationFailureKind::InvalidResult, msg)
        })?;
        let producer = (self.document, feature, output);
        let named = BlendNamedTopology::from_import(self.history, producer, shape, resolution)
            .map_err(|cause| import_ref_failure(feature, format!("import topology: {cause}")))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }
}

fn import_ref_failure(
    feature: FeatureId,
    cause: impl Into<String>,
) -> PartFeatureFailure<EvaluationFailure> {
    prism_failure_kind(
        feature,
        EvaluationFailureKind::InvalidReference,
        cause.into(),
    )
}

/// The bodies in the bytes that the part keeps, or in the file for a part from before #4417.
fn imported_bodies(input: &ResolvedImportedModel) -> Result<Vec<ExchangeBody>, String> {
    let path = &input.source_path;
    let bytes: Cow<'_, [u8]> = match &input.source_file {
        Some(file) => file.bytes().into(),
        None => read_source(Path::new(path))?.into(),
    };
    match input.file_kind {
        ImportedFileKind::Stl => {
            let shape = read_scaled_stl(path, &bytes, input.unit_scale)?;
            Ok(vec![ExchangeBody { shape, name: None }])
        }
        ImportedFileKind::Step => scaled_step_bodies(path, &bytes, input.unit_scale),
    }
}

fn scaled_step_bodies(path: &str, bytes: &[u8], scale: f64) -> Result<Vec<ExchangeBody>, String> {
    let mut bodies = read_step_bodies(path, bytes)?;
    for body in &mut bodies {
        body.shape = scale_exchange_shape(&body.shape, scale)?;
    }
    Ok(bodies)
}

/// All bytes of an exchange file; the error names the file.
fn read_source(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|cause| format!("import file {path:?}: {cause}"))
}

/// Scale a copy of `shape` between the model unit and the unit of an exchange file.
pub(super) fn scale_exchange_shape(shape: &Shape, scale: f64) -> Result<Shape, String> {
    if (scale - 1.0).abs() <= SCALE_EPSILON {
        return Ok(shape.clone());
    }
    let mut trsf = Transform3::default();
    trsf.set_scale(Point3::default(), scale)
        .map_err(|cause| cause.to_string())?;
    let mut scaled = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| cause.to_string())?;
    Ok(scaled.shape().map_err(|cause| cause.to_string())?.clone())
}

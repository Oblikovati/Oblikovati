// SPDX-License-Identifier: GPL-2.0-only
//! Export the bodies of an [`EvaluatedPart`] to a foreign file format.
use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    feature::FeatureEvaluationStatus,
    kernel::{
        NamedSolid,
        body_queries::hex_key,
        export::{ExportFormat, FacetLimits, StepSchema, encode_shapes},
    },
};
use oblikovati_api::types::{
    FORMAT_IGES, FORMAT_OBJ, FORMAT_STEP, FORMAT_STL, RESOLUTION_HIGH, RESOLUTION_LOW,
    RESOLUTION_MEDIUM,
};
use oblikovati_api::wire::{ExportRequest, ExportResponse};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

const FORMATS: &str = "step, iges, stl, or obj";

impl ExportFormat {
    /// Read the wire spellings of a format, a mesh resolution, and the translator options.
    /// Options: `schema` (step: ap203, ap214, ap242), `representation` (iges: solids, surfaces),
    /// and `encoding` (stl: binary, ascii); obj has none. An unknown option is an error.
    /// Example: `ExportFormat::from_wire("step", "", &options)?`.
    fn from_wire(
        format: &str,
        resolution: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<Self, DomainError> {
        let limits = facet_limits(resolution)?;
        let pick = |key, choices: &[&str]| option_index(format, options, key, choices);
        if format == FORMAT_STEP.0 {
            let schemas = [StepSchema::Ap214, StepSchema::Ap203, StepSchema::Ap242];
            let schema = schemas[pick("schema", &["ap214", "ap203", "ap242"])?];
            return Ok(Self::Step { schema });
        }
        if format == FORMAT_IGES.0 {
            let solids = pick("representation", &["solids", "surfaces"])? == 0;
            return Ok(Self::Iges { solids });
        }
        if format == FORMAT_STL.0 {
            let ascii = pick("encoding", &["binary", "ascii"])? == 1;
            return Ok(Self::Stl { ascii, limits });
        }
        if format == FORMAT_OBJ.0 {
            return match options.keys().next() {
                None => Ok(Self::Obj { limits }),
                Some(name) => Err(eval_err(
                    format!("obj export option {name:?}"),
                    "no options",
                )),
            };
        }
        Err(eval_err(format!("export format {format:?}"), FORMATS))
    }
}

/// Find the choice for the only option of a format; the first choice is the default.
fn option_index(
    format: &str,
    options: &BTreeMap<String, String>,
    key: &str,
    choices: &[&str],
) -> Result<usize, DomainError> {
    if let Some(unknown) = options.keys().find(|name| *name != key) {
        let subject = format!("{format} export option {unknown:?}");
        return Err(eval_err(subject, format!("only the option {key:?}")));
    }
    let Some(value) = options.get(key) else {
        return Ok(0);
    };
    let index = choices.iter().position(|choice| choice == value);
    index.ok_or_else(|| {
        let subject = format!("{format} export option {key:?} = {value:?}");
        eval_err(subject, format!("one of {choices:?}"))
    })
}

fn facet_limits(resolution: &str) -> Result<FacetLimits, DomainError> {
    let presets = [
        (RESOLUTION_LOW, 0.2, 30.0),
        (RESOLUTION_MEDIUM, 0.05, 10.0),
        (RESOLUTION_HIGH, 0.0125, 5.0),
    ];
    let wanted = if resolution.is_empty() {
        RESOLUTION_MEDIUM.0
    } else {
        resolution.into()
    };
    let preset = presets.iter().find(|(name, ..)| name.0 == wanted);
    preset
        .map(|&(_, chord_mm, angle_degrees)| FacetLimits {
            chord_mm,
            angle_degrees,
        })
        .ok_or_else(|| {
            let subject = format!("export resolution {resolution:?}");
            eval_err(subject, "low, medium, high, or empty")
        })
}

impl EvaluatedPart {
    /// Encode the bodies that `request` selects and return the file contents with the reply. The
    /// path of the request is not read; `product` names the STEP product.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ExportRequest;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let request = ExportRequest { format: "step".into(), ..Default::default() };
    /// assert!(evaluated.export_bodies(&request, "Part1").is_err(), "the part has no body");
    /// ```
    pub fn export_bodies(
        &self,
        request: &ExportRequest,
        product: &str,
    ) -> Result<(Vec<u8>, ExportResponse), DomainError> {
        let no_options = BTreeMap::new();
        let options = request.options.as_ref().unwrap_or(&no_options);
        let format = ExportFormat::from_wire(&request.format, &request.resolution, options)?;
        let body_keys = request.body_keys.as_deref().unwrap_or_default();
        let (scope, document) = (self.scope(), self.document_guid());
        let shapes: Result<Vec<_>, _> = self
            .bodies_with_keys(body_keys)?
            .into_iter()
            .map(|body| body.native_shape(scope, document))
            .collect();
        let shapes = shapes.map_err(|e| eval_err("export body", e))?;
        let encoded = encode_shapes(&shapes, format, product).map_err(|e| eval_err("export", e))?;
        let warnings = self.export_warnings();
        let reply = ExportResponse {
            triangle_count: encoded.triangle_count as i64,
            warnings: (!warnings.is_empty()).then_some(warnings),
        };
        Ok((encoded.bytes, reply))
    }

    /// Name each feature that failed, because its geometry is not in an exported file.
    fn export_warnings(&self) -> Vec<String> {
        let healthy = |status: &_| {
            matches!(
                status,
                FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed
            )
        };
        let failed = self.health().iter().filter(|r| !healthy(&r.status));
        failed
            .map(|record| {
                format!(
                    "feature {} failed: the file does not contain its result ({})",
                    record.feature.0,
                    self.feature_health_summary(record.feature)
                )
            })
            .collect()
    }

    fn bodies_with_keys(&self, wanted: &[String]) -> Result<Vec<&NamedSolid>, DomainError> {
        let mut missing: BTreeSet<&str> = wanted.iter().map(String::as_str).collect();
        let mut bodies = Vec::new();
        for body in self.evaluation().ordered_bodies() {
            let key = body
                .body_reference_key(self.scope(), self.document_guid())
                .map_err(|e| eval_err("body_reference_key", e))?;
            if wanted.is_empty() || missing.remove(hex_key(key).as_str()) {
                bodies.push(body);
            }
        }
        if let Some(key) = missing.first() {
            return Err(eval_err(
                format!("export body key {key:?}"),
                "a key from body.list",
            ));
        }
        if bodies.is_empty() {
            return Err(eval_err("export part without bodies", "at least one body"));
        }
        Ok(bodies)
    }
}

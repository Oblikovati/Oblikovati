// SPDX-License-Identifier: GPL-2.0-only
//! Export the bodies of an [`EvaluatedPart`], or of placed parts, to a foreign file format.
use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    feature::FeatureEvaluationStatus,
    kernel::{
        NamedSolid,
        body_queries::hex_key,
        export::{
            ExportFormat, ExportModel, ExportPart, ExportPlacement, FacetLimits, StepSchema,
            encode_model, product_of,
        },
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::types::{
    FORMAT_GLTF, FORMAT_IGES, FORMAT_OBJ, FORMAT_PLY, FORMAT_STEP, FORMAT_STL, FORMAT3_MF,
    RESOLUTION_HIGH, RESOLUTION_LOW, RESOLUTION_MEDIUM,
};
use oblikovati_api::wire::{ExportRequest, ExportResponse};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

const FORMATS: &str = "step, iges, stl, obj, ply, 3mf, gltf, or glb";

/// The names of the owners of an occurrence and its own name, its row-major pose in cm, its part.
type PlacedPart<'a> = (&'a [String], &'a [f64; 16], &'a EvaluatedPart);

impl ExportFormat {
    /// Read the wire spellings of a format, a mesh resolution, and the translator options.
    /// Options: `schema` (step: ap203, ap214, ap242), `representation` (iges: solids, surfaces),
    /// `encoding` (stl: binary, ascii; gltf: json, binary); the other formats have none. An
    /// unknown option is an error.
    /// Example: `ExportFormat::from_wire("step", "", &options)?`.
    fn from_wire(
        format: &str,
        resolution: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<Self, DomainError> {
        let limits = facet_limits(resolution)?;
        if let Some(parsed) = parse_format_with_options(format, limits, options)? {
            return Ok(parsed);
        }
        if let Some(name) = options.keys().next() {
            return Err(eval_err(
                format!("{format} export option {name:?}"),
                "no options",
            ));
        }
        parse_optionless_format(format, limits)
    }
}

fn parse_format_with_options(
    format: &str,
    limits: FacetLimits,
    options: &BTreeMap<String, String>,
) -> Result<Option<ExportFormat>, DomainError> {
    let pick = |key, choices: &[&str]| option_index(format, options, key, choices);
    if format == FORMAT_STEP.0 {
        let schemas = [StepSchema::Ap214, StepSchema::Ap203, StepSchema::Ap242];
        let schema = schemas[pick("schema", &["ap214", "ap203", "ap242"])?];
        return Ok(Some(ExportFormat::Step { schema }));
    }
    if format == FORMAT_IGES.0 {
        let solids = pick("representation", &["solids", "surfaces"])? == 0;
        return Ok(Some(ExportFormat::Iges { solids }));
    }
    parse_mesh_format_with_options(format, limits, options)
}

fn parse_mesh_format_with_options(
    format: &str,
    limits: FacetLimits,
    options: &BTreeMap<String, String>,
) -> Result<Option<ExportFormat>, DomainError> {
    let pick = |key, choices: &[&str]| option_index(format, options, key, choices);
    if format == FORMAT_STL.0 {
        let ascii = pick("encoding", &["binary", "ascii"])? == 1;
        return Ok(Some(ExportFormat::Stl { ascii, limits }));
    }
    if format == FORMAT_GLTF.0 {
        let binary = pick("encoding", &["json", "binary"])? == 1;
        return Ok(Some(ExportFormat::Gltf { binary, limits }));
    }
    Ok(None)
}

fn parse_optionless_format(format: &str, limits: FacetLimits) -> Result<ExportFormat, DomainError> {
    match format {
        _ if format == FORMAT_OBJ.0 => Ok(ExportFormat::Obj { limits }),
        _ if format == FORMAT_PLY.0 => Ok(ExportFormat::Ply { limits }),
        _ if format == FORMAT3_MF.0 => Ok(ExportFormat::ThreeMf { limits }),
        "glb" => Ok(ExportFormat::Gltf {
            binary: true,
            limits,
        }),
        _ => Err(eval_err(format!("export format {format:?}"), FORMATS)),
    }
}

fn requested_format(request: &ExportRequest) -> Result<ExportFormat, DomainError> {
    let no_options = BTreeMap::new();
    let options = request.options.as_ref().unwrap_or(&no_options);
    ExportFormat::from_wire(&request.format, &request.resolution, options)
}

fn encoded(
    model: &ExportModel<'_>,
    format: ExportFormat,
    warnings: Vec<String>,
) -> Result<(Vec<u8>, ExportResponse), DomainError> {
    let file = encode_model(model, format).map_err(|e| eval_err("export", e))?;
    let reply = ExportResponse {
        triangle_count: file.triangle_count as i64,
        warnings: (!warnings.is_empty()).then_some(warnings),
    };
    Ok((file.bytes, reply))
}

/// The parts and the occurrences of an assembly, and what the file does not contain.
#[derive(Default)]
struct PlacedModel<'a> {
    sources: Vec<&'a EvaluatedPart>,
    parts: Vec<ExportPart<'a>>,
    placements: Vec<ExportPlacement<'a>>,
    warnings: Vec<String>,
}

impl<'a> PlacedModel<'a> {
    fn collect(placed: &[PlacedPart<'a>]) -> Result<Self, DomainError> {
        let mut found = Self::default();
        for item in placed {
            found.add(*item)?;
        }
        if found.placements.is_empty() {
            return Err(eval_err(
                "export assembly without bodies",
                "at least one body",
            ));
        }
        Ok(found)
    }

    fn add(&mut self, (path, pose, part): PlacedPart<'a>) -> Result<(), DomainError> {
        if part.evaluation().ordered_bodies().next().is_none() {
            let warning = format!("component {:?} has no bodies", path.join("/"));
            self.warnings.push(warning);
            return Ok(());
        }
        let part = self.part_index(path, part)?;
        self.placements.push(ExportPlacement { path, part, pose });
        Ok(())
    }

    /// Two occurrences of one evaluated part refer to one product in the file.
    fn part_index(
        &mut self,
        path: &[String],
        part: &'a EvaluatedPart,
    ) -> Result<usize, DomainError> {
        let known = self.sources.iter().position(|it| std::ptr::eq(*it, part));
        if let Some(index) = known {
            return Ok(index);
        }
        let occurrence = path.last().map_or("", String::as_str);
        let name = product_of(occurrence).to_owned();
        let shapes = part.export_shapes(&[])?;
        let own = part.export_warnings().into_iter();
        self.warnings
            .extend(own.map(|warning| format!("{name}: {warning}")));
        self.sources.push(part);
        self.parts.push(ExportPart { name, shapes });
        Ok(self.parts.len() - 1)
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
    let wanted = if resolution.is_empty() {
        RESOLUTION_MEDIUM.0
    } else {
        resolution.into()
    };
    let (chord_mm, angle_degrees) = match wanted {
        r if r == RESOLUTION_LOW.0 => (0.2, 30.0),
        r if r == RESOLUTION_MEDIUM.0 => (0.05, 10.0),
        r if r == RESOLUTION_HIGH.0 => (0.0125, 5.0),
        _ => {
            let subject = format!("export resolution {resolution:?}");
            return Err(eval_err(subject, "low, medium, high, or empty"));
        }
    };
    Ok(FacetLimits {
        chord_mm,
        angle_degrees,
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
        let format = requested_format(request)?;
        let part = ExportPart {
            name: product.into(),
            shapes: self.export_shapes(request.body_keys.as_deref().unwrap_or_default())?,
        };
        let model = ExportModel {
            product,
            parts: vec![part],
            placements: Vec::new(),
        };
        encoded(&model, format, self.export_warnings())
    }

    /// Encode an assembly: each part at its places, with the names of its occurrences and of
    /// their owners. `product` names the assembly in the file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ExportRequest;
    /// use oblikovati_part::EvaluatedPart;
    /// let request = ExportRequest { format: "step".into(), ..Default::default() };
    /// let refusal = EvaluatedPart::export_placed(&[], &request, "Frame").unwrap_err();
    /// assert!(refusal.to_string().contains("without bodies"));
    /// ```
    pub fn export_placed(
        placed: &[PlacedPart<'_>],
        request: &ExportRequest,
        product: &str,
    ) -> Result<(Vec<u8>, ExportResponse), DomainError> {
        let format = requested_format(request)?;
        refuse_body_keys(request)?;
        let found = PlacedModel::collect(placed)?;
        let model = ExportModel {
            product,
            parts: found.parts,
            placements: found.placements,
        };
        encoded(&model, format, found.warnings)
    }

    fn export_shapes(&self, body_keys: &[String]) -> Result<Vec<&Shape>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let bodies = self.bodies_with_keys(body_keys)?.into_iter();
        let shapes = bodies.map(|body| body.native_shape(scope, document));
        let shapes: Result<Vec<_>, _> = shapes.collect();
        shapes.map_err(|e| eval_err("export body", e))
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

    pub(super) fn bodies_with_keys(
        &self,
        wanted: &[String],
    ) -> Result<Vec<&NamedSolid>, DomainError> {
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
        validate_selected_bodies(&bodies, &missing)?;
        Ok(bodies)
    }
}

fn validate_selected_bodies(
    bodies: &[&NamedSolid],
    missing: &BTreeSet<&str>,
) -> Result<(), DomainError> {
    if let Some(key) = missing.first() {
        return Err(eval_err(
            format!("export body key {key:?}"),
            "a key from body.list",
        ));
    }
    if bodies.is_empty() {
        return Err(eval_err("export part without bodies", "at least one body"));
    }
    Ok(())
}

fn refuse_body_keys(request: &ExportRequest) -> Result<(), DomainError> {
    let Some(key) = request.body_keys.iter().flatten().next() else {
        return Ok(());
    };
    let subject = format!("export body key {key:?} of an assembly");
    let expected = "no body keys, because they name bodies of one part";
    Err(eval_err(subject, expected))
}

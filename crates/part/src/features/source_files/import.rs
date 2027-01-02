// SPDX-License-Identifier: GPL-2.0-only
//! `import`: the bodies of a STEP or STL file.
use super::{KIND_IMPORT, SOURCE_NAME, SOURCE_PATH, source_name, source_path};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        imported_model::{
            ImportMode, ImportedFileKind, ImportedModelDefinition, ImportedModelRecipe,
            StlImportUnits,
        },
        part::PartFeatureDefinition,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::named_arg,
        wire_helpers::wire_err,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_storage::EmbeddedFile;
use serde_json::{Value, json};
use std::path::Path;

/// Only a copy of the bodies is possible: the engine has no link to the file, and it reads all
/// bodies. Thus `importMode` has one value and `bodyNames` is not an argument.
pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[SOURCE_PATH, SOURCE_NAME],
    number: &["unitScale"],
    choice: &[
        ("fileKind", &["Step", "Stl"]),
        ("importMode", &["ConvertModel"]),
        (
            "stlUnits",
            &[
                "templateUnits",
                "inch",
                "foot",
                "centimeter",
                "millimeter",
                "meter",
                "micron",
            ],
        ),
    ],
    ..NO_ARGS
};

const FILE_KINDS: [(&str, ImportedFileKind); 2] = [
    ("Step", ImportedFileKind::Step),
    ("Stl", ImportedFileKind::Stl),
];

const STL_UNITS: [(&str, StlImportUnits); 7] = [
    ("templateUnits", StlImportUnits::TemplateUnits),
    ("inch", StlImportUnits::Inch),
    ("foot", StlImportUnits::Foot),
    ("centimeter", StlImportUnits::Centimeter),
    ("millimeter", StlImportUnits::Millimeter),
    ("meter", StlImportUnits::Meter),
    ("micron", StlImportUnits::Micron),
];

/// The STEP reader converts the units of the file to millimetres; the part stores centimetres.
pub(crate) const MILLIMETRES_TO_CENTIMETRES: f64 = 0.1;

/// Read the `features.add` arguments of an import.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let file = read_file(source_path(args, KIND_IMPORT)?)?;
    Ok(("Import".into(), model(doc, args, Some(file))?))
}

/// Make the import again with changed arguments and the file that the part keeps.
///
/// A new `sourcePath` reads that file; without one, the file on the disk is not necessary.
pub(super) fn edited(
    doc: &PartDocument,
    current: &ImportedModelDefinition,
    args: &Value,
    has_new_path: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    ARGS.require_known(KIND_IMPORT, args)?;
    let file = match has_new_path {
        true => Some(read_file(source_path(args, KIND_IMPORT)?)?),
        false => current.recipe().source_file,
    };
    model(doc, args, file)
}

fn model(
    doc: &PartDocument,
    args: &Value,
    file: Option<EmbeddedFile>,
) -> Result<PartFeatureDefinition, DomainError> {
    named_arg(args, "importMode", &[("ConvertModel", ())], KIND_IMPORT)?;
    let path = source_path(args, KIND_IMPORT)?;
    let kind = file_kind(args, path)?;
    let name = source_name(args, path, KIND_IMPORT)?;
    let model = definition(path, name, file, kind, unit_scale(doc, args, kind)?)?;
    Ok(PartFeatureDefinition::ImportedModel(Box::new(model)))
}

/// Read the file into the part, because the part must open without it.
pub(crate) fn read_file(path: &str) -> Result<EmbeddedFile, DomainError> {
    let bytes = std::fs::read(path).map_err(|cause| {
        let subject = format!("import sourcePath {path:?}");
        wire_err(subject, format!("an existing file: {cause}"))
    })?;
    Ok(bytes.into())
}

/// Make the definition of an import from the bytes of its file.
pub(crate) fn definition(
    path: &str,
    source_name: String,
    source_file: Option<EmbeddedFile>,
    file_kind: ImportedFileKind,
    unit_scale: f64,
) -> Result<ImportedModelDefinition, DomainError> {
    let mut recipe = base_import_recipe(path, source_name, file_kind);
    recipe.source_file = source_file;
    recipe.unit_scale = unit_scale;
    ImportedModelDefinition::from_recipe(&recipe).map_err(|cause| wire_err(KIND_IMPORT, cause))
}

fn base_import_recipe(
    path: &str,
    source_name: String,
    file_kind: ImportedFileKind,
) -> ImportedModelRecipe {
    ImportedModelRecipe {
        version: 1,
        source_path: path.to_owned(),
        source_name,
        source_file: None,
        file_kind,
        import_mode: ImportMode::ConvertModel,
        body_names: Vec::new(),
        link_suppressed: false,
        link_broken: false,
        unit_scale: 1.0,
        stl_options: None,
        step_options: None,
    }
}

/// Without `fileKind` the extension selects the reader; an unknown one is not a guess.
fn file_kind(args: &Value, path: &str) -> Result<ImportedFileKind, DomainError> {
    if !args["fileKind"].is_null() {
        return named_arg(args, "fileKind", &FILE_KINDS, KIND_IMPORT);
    }
    let extension = Path::new(path).extension().unwrap_or_default();
    match extension.to_string_lossy().to_ascii_lowercase().as_str() {
        "step" | "stp" => Ok(ImportedFileKind::Step),
        "stl" => Ok(ImportedFileKind::Stl),
        _ => Err(wire_err(
            format!("import sourcePath {path:?}"),
            "a .step, .stp, or .stl file, or the argument fileKind",
        )),
    }
}

fn explicit_unit_scale(scale: &Value) -> Result<f64, DomainError> {
    let refusal = || wire_err(format!("import unitScale {scale}"), "a positive number");
    scale
        .as_f64()
        .filter(|factor| *factor > 0.0)
        .ok_or_else(refusal)
}

/// The factor from a number in the file to centimetres.
fn unit_scale(
    doc: &PartDocument,
    args: &Value,
    kind: ImportedFileKind,
) -> Result<f64, DomainError> {
    let is_step = kind == ImportedFileKind::Step;
    let (units, scale) = (&args["stlUnits"], &args["unitScale"]);
    if !units.is_null() && (is_step || !scale.is_null()) {
        let expected = "no stlUnits for a STEP file or together with unitScale";
        return Err(wire_err(format!("import stlUnits {units}"), expected));
    }
    if !scale.is_null() {
        return explicit_unit_scale(scale);
    }
    if is_step {
        return Ok(MILLIMETRES_TO_CENTIMETRES);
    }
    let units = named_arg(args, "stlUnits", &STL_UNITS, KIND_IMPORT)?;
    Ok(units.scale_to_cm(doc.parameters().units().working_scale()))
}

/// The arguments that make this import again.
pub(super) fn args(recipe: &ImportedModelRecipe) -> Value {
    let mut kinds = FILE_KINDS.iter();
    let kind = kinds.find(|(_, kind)| *kind == recipe.file_kind);
    json!({
        "sourcePath": recipe.source_path,
        "sourceName": recipe.source_name,
        "fileKind": kind.map(|(name, _)| *name),
        "unitScale": recipe.unit_scale,
    })
}

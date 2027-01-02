// SPDX-License-Identifier: GPL-2.0-only
//! Backward-compatible `.opd`/`.obk` `DrawingCodec` and saved presentation view streams.

use crate::model::{DrawingDocument, DrawingRecipe};
use oblikovati_api::types::DOCUMENT_DRAWING;
use oblikovati_foundation::{Document, DocumentId, DocumentKind, DomainError};
use oblikovati_storage::{RawDocumentPackage, read_document_properties, write_document_properties};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeSet;

/// Package stream name for saved drawing display polylines.
pub const DRAWING_VIEWS_SECTION: &str = "presentation/drawing-views-v1";

const RECIPE_FIELDS: &[&str] = &[
    "modelReference",
    "standard",
    "activeSheet",
    "sheets",
    "sheetFormats",
    "dimensionStyles",
];

/// A line sampled in sheet millimetres for deferred presentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedDrawingLine {
    pub points: Vec<[f64; 2]>,
    pub hidden: bool,
}

/// One saved view identified by its authored sheet and view names.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedDrawingView {
    pub sheet: String,
    pub view: String,
    pub lines: Vec<SavedDrawingLine>,
}

/// The presentation display cache made for one saved drawing recipe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedDrawingViews {
    pub version: u32,
    pub drawing_recipe: DrawingRecipe,
    pub views: Vec<SavedDrawingView>,
}

impl SavedDrawingViews {
    /// Current stream schema version.
    pub const VERSION: u32 = 1;

    /// Validate that every saved view matches `drawing`'s recipe and has finite coordinates.
    pub fn validate_for_document(&self, drawing: &DrawingDocument) -> Result<(), DomainError> {
        if self.version != Self::VERSION || &self.drawing_recipe != drawing.recipe() {
            return Err(codec_err(
                "savedViews",
                "matching version and drawing recipe",
            ));
        }
        validate_saved_view_keys(drawing, &self.views)?;
        validate_saved_lines(&self.views)
    }
}

/// Lossless `.opd`/`.obk` codec owned by the Drawing Bounded Context.
pub struct DrawingCodec;

impl DrawingCodec {
    /// Encode a [`DrawingDocument`] into a Go-compatible [`RawDocumentPackage`].
    pub fn encode(
        doc: &DrawingDocument,
        saved_views: Option<&SavedDrawingViews>,
    ) -> Result<RawDocumentPackage, DomainError> {
        let mut pkg = base_drawing_package(doc);
        let merged = merge_recipe_into_model(&pkg, &drawing_mapping(doc)?);
        pkg.root_mut()
            .insert("model".into(), Value::Mapping(merged));
        write_document_properties(pkg.root_mut(), &doc.base().metadata().properties)
            .map_err(|e| codec_err("properties", e))?;
        pkg.write_document_attributes(&doc.base().metadata().attributes)
            .map_err(|e| codec_err("attributes", e))?;
        pkg.write_named_views(&doc.base().metadata().named_views)
            .map_err(|e| codec_err("namedViews", e))?;
        write_saved_views_stream(pkg, doc, saved_views)
    }

    /// Decode a [`RawDocumentPackage`] into a validated [`DrawingDocument`].
    pub fn decode(
        id: DocumentId,
        pkg: &RawDocumentPackage,
    ) -> Result<DrawingDocument, DomainError> {
        require_drawing_type(pkg)?;
        let recipe = decode_recipe(pkg)?;
        let name = pkg.manifest().display_name.clone();
        let mut doc = DrawingDocument::from_restored(id, name, recipe, Some(pkg.clone()))
            .map_err(|e| codec_err("recipe", e))?;
        doc.base_mut().metadata_mut().properties =
            read_document_properties(pkg).map_err(|e| codec_err("properties", e))?;
        doc.base_mut().metadata_mut().attributes = pkg
            .read_document_attributes()
            .map_err(|e| codec_err("attributes", e))?;
        doc.base_mut().metadata_mut().named_views = pkg
            .read_named_views()
            .map_err(|e| codec_err("namedViews", e))?;
        doc.base_mut().mark_clean();
        Ok(doc)
    }

    /// Decode and validate the optional saved presentation view stream from a package.
    pub fn decode_saved_views(
        pkg: &RawDocumentPackage,
        doc: &DrawingDocument,
    ) -> Result<Option<SavedDrawingViews>, DomainError> {
        let Some(bytes) = pkg.streams().get(DRAWING_VIEWS_SECTION) else {
            return Ok(None);
        };
        let views: SavedDrawingViews =
            serde_yaml_ng::from_slice(bytes).map_err(|e| codec_err("savedViews", e))?;
        views.validate_for_document(doc)?;
        Ok(Some(views))
    }
}

fn base_drawing_package(doc: &DrawingDocument) -> RawDocumentPackage {
    let mut pkg = doc.preserved_package().cloned().unwrap_or_else(|| {
        RawDocumentPackage::empty(
            DocumentKind::Drawing,
            doc.base().metadata().display_name.clone(),
        )
    });
    pkg.manifest_mut().display_name = doc.base().metadata().display_name.clone();
    pkg
}

fn merge_recipe_into_model(pkg: &RawDocumentPackage, recipe: &Mapping) -> Mapping {
    let mut model = pkg
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    for key in RECIPE_FIELDS {
        model.remove(*key);
    }
    for (k, v) in recipe {
        model.insert(k.clone(), v.clone());
    }
    model
}

fn write_saved_views_stream(
    pkg: RawDocumentPackage,
    doc: &DrawingDocument,
    saved_views: Option<&SavedDrawingViews>,
) -> Result<RawDocumentPackage, DomainError> {
    let Some(views) = saved_views else {
        return Ok(pkg.without_stream(DRAWING_VIEWS_SECTION));
    };
    views.validate_for_document(doc)?;
    let yaml = serde_yaml_ng::to_string(views).map_err(|e| codec_err("savedViews", e))?;
    Ok(pkg.with_stream(DRAWING_VIEWS_SECTION, yaml.as_bytes()))
}

fn require_drawing_type(pkg: &RawDocumentPackage) -> Result<(), DomainError> {
    if pkg.manifest().document_type != DOCUMENT_DRAWING.0 {
        return Err(codec_err(
            "documentType",
            format!("drawing ({})", DOCUMENT_DRAWING.0),
        ));
    }
    Ok(())
}

fn decode_recipe(pkg: &RawDocumentPackage) -> Result<DrawingRecipe, DomainError> {
    let drawing = pkg
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .map(filter_recipe_fields)
        .unwrap_or_default();
    serde_yaml_ng::from_value(Value::Mapping(drawing)).map_err(|e| codec_err("recipe", e))
}

fn drawing_mapping(doc: &DrawingDocument) -> Result<Mapping, DomainError> {
    let encoded = serde_yaml_ng::to_value(doc.recipe()).map_err(|e| codec_err("encode", e))?;
    encoded
        .as_mapping()
        .cloned()
        .ok_or_else(|| codec_err("encode", "YAML mapping"))
}

fn filter_recipe_fields(model: &Mapping) -> Mapping {
    model
        .iter()
        .filter(|(k, _)| k.as_str().is_some_and(|name| RECIPE_FIELDS.contains(&name)))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn expected_view_keys(drawing: &DrawingDocument) -> BTreeSet<(String, String)> {
    drawing
        .sheets()
        .iter()
        .flat_map(|s| s.views.iter().map(|v| (s.name.clone(), v.name.clone())))
        .collect()
}

fn validate_saved_view_keys(
    drawing: &DrawingDocument,
    views: &[SavedDrawingView],
) -> Result<(), DomainError> {
    let expected = expected_view_keys(drawing);
    let mut seen = BTreeSet::new();
    for view in views {
        let key = (view.sheet.clone(), view.view.clone());
        if !expected.contains(&key) || !seen.insert(key) {
            return Err(codec_err(
                "savedViews",
                "unique entry for each authored drawing view",
            ));
        }
    }
    (seen.len() == expected.len())
        .then_some(())
        .ok_or_else(|| codec_err("savedViews", "complete set of authored views"))
}

fn validate_saved_lines(views: &[SavedDrawingView]) -> Result<(), DomainError> {
    views.iter().try_for_each(validate_view_lines)
}

fn validate_view_lines(view: &SavedDrawingView) -> Result<(), DomainError> {
    for line in &view.lines {
        let valid = line.points.len() >= 2 && line.points.iter().flatten().all(|v| v.is_finite());
        if !valid {
            return Err(codec_err("savedLine", "at least two finite 2D points"));
        }
    }
    Ok(())
}

fn codec_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawing.codec.{subject}"),
        expected: detail.to_string(),
    }
}

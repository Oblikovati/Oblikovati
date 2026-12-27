// SPDX-License-Identifier: GPL-2.0-only
use super::{DrawingError, DrawingRecipe, DrawingSheetRecipe};
use std::collections::BTreeSet;
pub(super) fn require_label(role: &str, label: &str) -> Result<(), DrawingError> {
    if label.trim().is_empty() || label.contains('\0') {
        return Err(DrawingError(format!(
            "{role} {label:?}: expected nonempty text without NUL"
        )));
    }
    Ok(())
}
pub(super) fn require_model_reference(name: &str) -> Result<(), DrawingError> {
    if name.contains('\0') {
        return Err(DrawingError(format!(
            "model reference {name:?}: expected a document name without NUL"
        )));
    }
    Ok(())
}
pub(super) fn validate_drawing(recipe: &DrawingRecipe) -> Result<(), DrawingError> {
    require_model_reference(&recipe.model_reference)?;
    validate_header(recipe)?;
    let mut names = BTreeSet::new();
    for sheet in &recipe.sheets {
        validate_sheet_in_drawing(sheet, &recipe.model_reference, &mut names)?;
    }
    validate_formats(recipe)
}

fn validate_sheet_in_drawing<'a>(
    sheet: &'a DrawingSheetRecipe,
    model_reference: &str,
    names: &mut BTreeSet<&'a str>,
) -> Result<(), DrawingError> {
    validate_sheet(sheet)?;
    let needs_model = sheet
        .annotations
        .iter()
        .any(super::DrawingAnnotationDefinition::requires_model);
    if needs_model && model_reference.is_empty() {
        return Err(DrawingError(format!(
            "sheet {:?} annotations: expected a referenced model",
            sheet.name
        )));
    }
    if !names.insert(&sheet.name) {
        return Err(DrawingError(format!(
            "sheet {:?}: expected a unique sheet name",
            sheet.name
        )));
    }
    Ok(())
}

fn validate_formats(recipe: &DrawingRecipe) -> Result<(), DrawingError> {
    let mut names = BTreeSet::new();
    for format in &recipe.sheet_formats {
        format.validate()?;
        if !names.insert(format.name()) {
            return Err(DrawingError(format!(
                "sheet format {:?}: expected a unique format name",
                format.name()
            )));
        }
    }
    Ok(())
}
fn validate_header(recipe: &DrawingRecipe) -> Result<(), DrawingError> {
    if recipe.sheets.is_empty() || recipe.active_sheet >= recipe.sheets.len() {
        return Err(DrawingError(format!(
            "active sheet {}, sheet count {}: expected at least one sheet and an in-range zero-based index",
            recipe.active_sheet,
            recipe.sheets.len()
        )));
    }
    if super::spelling::drafting_standard::name(&recipe.standard).is_none() {
        return Err(DrawingError(format!(
            "drafting standard {:?}: expected a canonical drafting standard",
            recipe.standard
        )));
    }
    Ok(())
}
pub(super) fn validate_sheet(sheet: &DrawingSheetRecipe) -> Result<(), DrawingError> {
    require_label("sheet name", &sheet.name)?;
    sheet.dimensions_mm()?;
    validate_sheet_format(sheet)?;
    validate_unique_items(&sheet.views, "view", |v| v.name.as_str(), |v| v.validate())?;
    validate_unique_items(
        &sheet.annotations,
        "annotation",
        |a| a.name(),
        |a| a.validate(),
    )?;
    validate_unique_items(
        &sheet.sketches,
        "drawing sketch",
        |s| s.name.as_str(),
        |s| s.validate(),
    )
}

fn validate_unique_items<'a, T>(
    items: &'a [T],
    kind: &str,
    name_of: impl Fn(&'a T) -> &'a str,
    validate: impl Fn(&T) -> Result<(), DrawingError>,
) -> Result<(), DrawingError> {
    let mut names = BTreeSet::new();
    for item in items {
        validate(item)?;
        let name = name_of(item);
        if !names.insert(name) {
            return Err(DrawingError(format!(
                "{kind} {name:?}: expected a unique name within its sheet"
            )));
        }
    }
    Ok(())
}
fn validate_sheet_format(sheet: &DrawingSheetRecipe) -> Result<(), DrawingError> {
    sheet.title_block_fields()?;
    sheet.validate_border()?;
    if super::spelling::title_block_location::name(&sheet.title_block_at).is_none() {
        return Err(DrawingError(format!(
            "sheet {:?} title-block location {:?}: expected a canonical sheet corner",
            sheet.name, sheet.title_block_at
        )));
    }
    if [&sheet.title_block, &sheet.revision]
        .iter()
        .any(|text| text.contains('\0'))
    {
        return Err(DrawingError(format!(
            "sheet text {:?}, revision {:?}: expected text without NUL",
            sheet.title_block, sheet.revision
        )));
    }
    Ok(())
}

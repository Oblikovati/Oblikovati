// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DRAWING_STANDARD_PRESETS, DrawingAnnotationDefinition, DrawingBaseViewDefinition, DrawingError,
    DrawingRecipe, DrawingSheetFormat, DrawingSheetRecipe, DrawingStandardPreset,
    validation::{validate_drawing, validate_sheet},
};
/// One owner of the sheet and view definitions; workspace resolvers never enter history snapshots.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingDocument {
    recipe: DrawingRecipe,
}
impl Default for DrawingDocument {
    fn default() -> Self {
        Self::new()
    }
}
impl DrawingDocument {
    /// Create the default drawing content; example: `DrawingDocument::new().sheets().len() == 1`.
    pub fn new() -> Self {
        Self {
            recipe: DrawingRecipe {
                model_reference: String::new(),
                standard: oblikovati_api::types::DRAFTING_ISO,
                active_sheet: 0,
                sheets: vec![DrawingSheetRecipe::a3_landscape("Sheet:1")],
                sheet_formats: Vec::new(),
            },
        }
    }
    /// Admit an owned recipe only after checking every sheet and view definition.
    /// Example: `DrawingDocument::from_recipe(saved_recipe)?` on reopen.
    pub fn from_recipe(recipe: DrawingRecipe) -> Result<Self, DrawingError> {
        validate_drawing(&recipe)?;
        Ok(Self { recipe })
    }
    /// Read the complete immutable recipe; example: `drawing.recipe()` before persistence.
    pub fn recipe(&self) -> &DrawingRecipe {
        &self.recipe
    }
    /// Read the active built-in preset. Example: `drawing.standard_style().visible_line_mm`.
    pub fn standard_style(&self) -> &'static DrawingStandardPreset {
        &DRAWING_STANDARD_PRESETS
            [usize::from(self.recipe.standard == oblikovati_api::types::DRAFTING_ANSI)]
    }
    /// Change the active drafting preset. Example: `drawing.set_drafting_standard("ansi")?`.
    pub fn set_drafting_standard(&mut self, name: &str) -> Result<(), DrawingError> {
        let preset = DRAWING_STANDARD_PRESETS
            .iter()
            .find(|preset| preset.wire_name == name)
            .ok_or_else(|| {
                DrawingError(format!("drafting standard {name:?}: expected iso or ansi"))
            })?;
        self.recipe.standard = preset.standard;
        Ok(())
    }
    /// Read ordered sheets; example: `drawing.sheets()[0].name`.
    pub fn sheets(&self) -> &[DrawingSheetRecipe] {
        &self.recipe.sheets
    }
    /// Read the zero-based active sheet; example: `drawing.active_sheet()`.
    pub fn active_sheet(&self) -> usize {
        self.recipe.active_sheet
    }
    /// Resolve a named sheet to its current index. Example: `drawing.sheet_index("Sheet:1")?`.
    pub fn sheet_index(&self, name: &str) -> Result<usize, DrawingError> {
        self.recipe
            .sheets
            .iter()
            .position(|sheet| sheet.name == name)
            .ok_or_else(|| DrawingError(format!("sheet {name:?}: expected a sheet in the drawing")))
    }
    /// Resolve an optional sheet name. Example: `drawing.named_or_active_sheet("")?`.
    pub fn named_or_active_sheet(&self, name: &str) -> Result<usize, DrawingError> {
        if name.is_empty() {
            return Ok(self.active_sheet());
        }
        self.sheet_index(name)
    }
    /// Place the default title block, creating it if absent.
    /// Example: `drawing.set_title_block(0, "topLeft")?`.
    pub fn set_title_block(&mut self, index: usize, location: &str) -> Result<(), DrawingError> {
        self.sheet_mut(index)?.set_title_block(location)
    }
    /// Set the authored sheet revision. Example: `drawing.set_sheet_revision(0, "B")?`.
    pub fn set_sheet_revision(&mut self, index: usize, revision: &str) -> Result<(), DrawingError> {
        if revision.contains('\0') {
            return Err(DrawingError(format!(
                "sheet revision {revision:?}: expected text without NUL"
            )));
        }
        self.sheet_mut(index)?.revision = revision.into();
        Ok(())
    }
    /// Replace a sheet's border. Example: `drawing.set_zoned_border(0, [4, 3], ["numeric", ""])?`.
    pub fn set_zoned_border(
        &mut self,
        index: usize,
        counts: [i64; 2],
        labels: [&str; 2],
    ) -> Result<(), DrawingError> {
        self.sheet_mut(index)?.set_zoned_border(counts, labels)
    }
    /// Read the unresolved document reference; example: `drawing.model_reference()` for workspace resolution.
    pub fn model_reference(&self) -> &str {
        &self.recipe.model_reference
    }
    /// Change the model reference without resolving or evaluating it.
    /// Example: `drawing.set_model_reference("/project/bracket.opd")?`.
    pub fn set_model_reference(&mut self, name: &str) -> Result<(), DrawingError> {
        super::validation::require_model_reference(name)?;
        if name.is_empty()
            && self.recipe.sheets.iter().any(|sheet| {
                sheet
                    .annotations
                    .iter()
                    .any(DrawingAnnotationDefinition::requires_model)
            })
        {
            return Err(DrawingError(format!(
                "model reference {name:?}: expected a referenced model while annotations exist"
            )));
        }
        self.recipe.model_reference = name.into();
        Ok(())
    }
    /// Make an existing sheet active; example: `drawing.set_active_sheet(0)?`.
    pub fn set_active_sheet(&mut self, index: usize) -> Result<(), DrawingError> {
        if index >= self.recipe.sheets.len() {
            return Err(DrawingError(format!(
                "sheet index {index}: expected an index below {}",
                self.recipe.sheets.len()
            )));
        }
        self.recipe.active_sheet = index;
        Ok(())
    }
    /// Append a checked sheet and activate it; example: `drawing.add_sheet(DrawingSheetRecipe::a3_landscape("Second"))?`.
    pub fn add_sheet(&mut self, sheet: DrawingSheetRecipe) -> Result<(), DrawingError> {
        validate_sheet(&sheet)?;
        if sheet
            .annotations
            .iter()
            .any(DrawingAnnotationDefinition::requires_model)
            && self.recipe.model_reference.is_empty()
        {
            return Err(DrawingError(format!(
                "sheet {:?} annotations: expected a referenced model",
                sheet.name
            )));
        }
        if self
            .recipe
            .sheets
            .iter()
            .any(|existing| existing.name == sheet.name)
        {
            return Err(DrawingError(format!(
                "sheet {:?}: expected a unique sheet name",
                sheet.name
            )));
        }
        self.recipe.sheets.push(sheet);
        self.recipe.active_sheet = self.recipe.sheets.len() - 1;
        Ok(())
    }
    /// Register or replace a reusable format. Example: `drawing.define_sheet_format(format)?`.
    pub fn define_sheet_format(&mut self, format: DrawingSheetFormat) -> Result<(), DrawingError> {
        format.validate()?;
        if let Some(current) = self
            .recipe
            .sheet_formats
            .iter_mut()
            .find(|current| current.name() == format.name())
        {
            *current = format;
        } else {
            self.recipe.sheet_formats.push(format);
        }
        Ok(())
    }
    /// Append a copy of a named format. Example: `drawing.add_sheet_using_format("Plate", "A2 Grid")?`.
    pub fn add_sheet_using_format(
        &mut self,
        sheet: &str,
        format: &str,
    ) -> Result<(), DrawingError> {
        let prototype = self
            .recipe
            .sheet_formats
            .iter()
            .find(|candidate| candidate.name() == format)
            .ok_or_else(|| {
                DrawingError(format!(
                    "sheet format {format:?}: expected a format defined in the drawing"
                ))
            })?;
        self.add_sheet(prototype.stamp(sheet))
    }
    /// Remove a named sheet and keep the active index in range.
    /// Example: `drawing.remove_sheet("Sheet:2")?`.
    pub fn remove_sheet(&mut self, name: &str) -> Result<(), DrawingError> {
        let index = self.sheet_index(name)?;
        if self.recipe.sheets.len() == 1 {
            return Err(DrawingError(format!(
                "sheet {name:?}: expected at least one sheet to remain after removal"
            )));
        }
        self.recipe.sheets.remove(index);
        self.recipe.active_sheet = self.recipe.active_sheet.min(self.recipe.sheets.len() - 1);
        Ok(())
    }
    /// Append an authored base-view definition; the host must project real geometry before presenting it.
    /// Example: `drawing.add_base_view_definition(0, view)?`.
    pub fn add_base_view_definition(
        &mut self,
        sheet: usize,
        view: DrawingBaseViewDefinition,
    ) -> Result<(), DrawingError> {
        view.validate()?;
        let target = self.referenced_sheet(sheet)?;
        if target
            .views
            .iter()
            .any(|existing| existing.name == view.name)
        {
            return Err(DrawingError(format!(
                "view {:?}: expected a unique name within sheet {sheet}",
                view.name
            )));
        }
        target.views.push(view);
        Ok(())
    }
    /// Delete a named view from one sheet; example: `drawing.remove_view(0, "Front")?`.
    pub fn remove_view(&mut self, sheet: usize, name: &str) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        target.views.remove(index);
        Ok(())
    }
    /// Set the absolute sheet rotation in degrees. Example: `drawing.rotate_view(0, "Front", 90.)?`.
    pub fn rotate_view(
        &mut self,
        sheet: usize,
        name: &str,
        angle_deg: f64,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        if !angle_deg.is_finite() {
            return Err(DrawingError(format!(
                "drawing view {name:?} rotation {angle_deg}: expected finite degrees"
            )));
        }
        target.views[index].rotation_deg = angle_deg;
        Ok(())
    }
    /// Edit the caption of a named view on one sheet.
    pub fn set_view_label(
        &mut self,
        sheet: usize,
        name: &str,
        edit: super::DrawingViewLabelEdit<'_>,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        target.views[index].set_label(edit)
    }
    /// Update an existing base view and cascade scale/orientation changes to projected children.
    pub fn edit_base_view(
        &mut self,
        sheet: usize,
        name: &str,
        edit: super::DrawingBaseViewEdit<'_>,
    ) -> Result<(), DrawingError> {
        let standard = self.recipe.standard;
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let mut updated = target.views[index].clone();
        let old_name = updated.name.clone();
        let old_orientation = updated.orientation;
        let base_center = [updated.center_x_mm, updated.center_y_mm];
        if let Some(next_name) = edit.name
            && !next_name.trim().is_empty()
        {
            if let Some(detail) = updated.detail.as_mut() {
                detail.identifier = next_name.trim().into();
            } else if let Some(section) = updated.section.as_mut() {
                section.identifier = next_name.trim().into();
            } else if next_name != old_name {
                if target
                    .views
                    .iter()
                    .any(|candidate| candidate.name == next_name)
                {
                    return Err(DrawingError(format!(
                        "view {next_name:?}: expected a unique name within sheet {sheet}"
                    )));
                }
                updated.name = next_name.into();
            }
        }
        if let Some(orientation) = edit.orientation {
            updated.orientation = orientation;
        }
        if let Some(scale) = edit.scale {
            updated.scale = scale;
        }
        if let Some(linked) = edit.scale_from_base
            && let Some(parent_name) = updated.parent_view.as_deref()
        {
            updated.independent_scale = !linked;
            if let Some(detail) = updated.detail.as_mut() {
                detail.scale_from_base = linked;
            }
            if let Some(section) = updated.section.as_mut() {
                section.scale_from_base = linked;
            }
            if linked && let Some(parent) = target.views.iter().find(|v| v.name == parent_name) {
                updated.scale = parent.scale;
            }
        }
        if let Some(style) = edit.style {
            updated.style = style;
        }
        if edit.show_label.is_some() || edit.label_text.is_some() {
            updated.set_label(super::DrawingViewLabelEdit {
                text: edit.label_text,
                show_label: edit.show_label,
                ..Default::default()
            })?;
        }
        updated.validate()?;
        let new_name = updated.name.clone();
        let new_orientation = updated.orientation;
        let new_scale = updated.scale;
        target.views[index] = updated;
        for child in &mut target.views {
            if child.parent_view.as_deref() != Some(old_name.as_str()) {
                continue;
            }
            child.parent_view = Some(new_name.clone());
            if child.scale_from_base() {
                child.scale = new_scale;
            }
            if new_orientation != old_orientation {
                if child.detail.is_some() {
                    child.orientation = new_orientation;
                } else if child.kind == oblikovati_api::types::DRAWING_VIEW_PROJECTED {
                    let direction = super::ProjectedDirection::from_offset(
                        base_center,
                        [child.center_x_mm, child.center_y_mm],
                    );
                    child.orientation =
                        super::projected_orientation(new_orientation, direction, standard);
                }
            }
        }
        Ok(())
    }
    /// Update fence/cutout properties of an existing detail view on one sheet.
    pub fn edit_detail_properties(
        &mut self,
        sheet: usize,
        name: &str,
        edit: super::DrawingDetailPropertiesEdit,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let Some(existing) = target.views[index].detail.clone() else {
            return Err(DrawingError(format!(
                "drawing view {name:?}: expected a detail view"
            )));
        };
        let mut next = existing;
        if let Some(shape) = edit.fence_shape {
            next.fence_shape = shape;
        }
        if let Some(cutout) = edit.cutout_shape {
            next.cutout_shape = cutout;
        }
        if let Some(attach) = edit.attach_fence {
            next.attach_fence = attach;
        }
        if let Some(full) = edit.full_boundary {
            next.full_boundary = full;
        }
        if let Some(conn) = edit.connection_line {
            next.connection_line = conn;
        }
        target.views[index].detail = Some(next.normalized()?);
        Ok(())
    }
    /// Update section-specific properties of an existing section view on one sheet.
    pub fn edit_section_properties(
        &mut self,
        sheet: usize,
        name: &str,
        edit: super::DrawingSectionPropertiesEdit,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let parent_orientation = target.views[index].orientation;
        let Some(mut next) = target.views[index].section.clone() else {
            return Err(DrawingError(format!(
                "drawing view {name:?}: expected a section view"
            )));
        };
        next.apply_edit(edit)?;
        let frame = super::section_frame_from_cutting_line(parent_orientation, &next)?;
        target.views[index].auxiliary_frame = Some(frame);
        target.views[index].section = Some(next);
        Ok(())
    }
    /// Break or restore parent alignment for a projected view on one sheet.
    pub fn set_projected_view_alignment(
        &mut self,
        sheet: usize,
        view_name: &str,
        broken: bool,
        mode: &str,
        base_view: Option<&str>,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        projected::set_projected_view_alignment(target, view_name, broken, mode, base_view)
    }
    /// Append an authored annotation; example: `drawing.add_annotation_definition(0, annotation)?`.
    pub fn add_annotation_definition(
        &mut self,
        sheet: usize,
        annotation: DrawingAnnotationDefinition,
    ) -> Result<(), DrawingError> {
        annotation.validate()?;
        let target = if annotation.requires_model() {
            self.referenced_sheet(sheet)?
        } else {
            self.sheet_mut(sheet)?
        };
        if target
            .annotations
            .iter()
            .any(|existing| existing.name() == annotation.name())
        {
            return Err(DrawingError(format!(
                "annotation {:?}: expected a unique name within sheet {sheet}",
                annotation.name()
            )));
        }
        target.annotations.push(annotation);
        Ok(())
    }
    /// Delete an annotation by name on the given sheet, e.g. `drawing.remove_annotation(0, "NOTE:1")?`.
    pub fn remove_annotation(&mut self, sheet: usize, name: &str) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = target
            .annotations
            .iter()
            .position(|annotation| annotation.name() == name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "annotation {name:?}: expected an existing annotation on sheet {sheet}"
                ))
            })?;
        target.annotations.remove(index);
        Ok(())
    }
    fn referenced_sheet(&mut self, sheet: usize) -> Result<&mut DrawingSheetRecipe, DrawingError> {
        if self.recipe.model_reference.is_empty() {
            return Err(DrawingError("model reference \"\": expected a referenced document before adding model-dependent drawing content".into()));
        }
        self.sheet_mut(sheet)
    }
    fn sheet_mut(&mut self, sheet: usize) -> Result<&mut DrawingSheetRecipe, DrawingError> {
        let count = self.recipe.sheets.len();
        self.recipe.sheets.get_mut(sheet).ok_or_else(|| {
            DrawingError(format!(
                "sheet index {sheet}: expected an index below {count}"
            ))
        })
    }
}
fn view_index(sheet: &DrawingSheetRecipe, name: &str) -> Result<usize, DrawingError> {
    sheet
        .views
        .iter()
        .position(|view| view.name == name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {name:?}: expected a view on sheet {:?}",
                sheet.name
            ))
        })
}
#[cfg(test)]
#[path = "auxiliary_tests.rs"]
mod auxiliary_tests;
#[path = "projected.rs"]
mod projected;

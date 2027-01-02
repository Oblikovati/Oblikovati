// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing crop-view boundaries, view-owned sketches, and document mutations.
use super::{
    DrawingDocument, DrawingError, DrawingSheetRecipe, break_view::view_index,
    validation::require_label,
};
use serde::{Deserialize, Serialize};

pub const DEFAULT_CROP_NAME: &str = "Crop";
pub const MIN_CROP_EXTENT_MM: f64 = 0.5;

/// Closed boundary limiting the visible region of a drawing view, in view-relative sheet mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "camelCase", deny_unknown_fields)]
pub enum DrawingCropBoundary {
    Rectangular { min_mm: [f64; 2], max_mm: [f64; 2] },
    Circular { center_mm: [f64; 2], radius_mm: f64 },
}

impl DrawingCropBoundary {
    /// Normalize corner ordering and validate measurements.
    pub fn normalized(self) -> Result<Self, DrawingError> {
        let normalized = match self {
            Self::Rectangular { min_mm, max_mm } => Self::Rectangular {
                min_mm: [min_mm[0].min(max_mm[0]), min_mm[1].min(max_mm[1])],
                max_mm: [min_mm[0].max(max_mm[0]), min_mm[1].max(max_mm[1])],
            },
            Self::Circular {
                center_mm,
                radius_mm,
            } => Self::Circular {
                center_mm,
                radius_mm,
            },
        };
        normalized.validate()?;
        Ok(normalized)
    }

    /// Validate that boundary coordinates are finite and enclose a non-degenerate area.
    pub fn validate(&self) -> Result<(), DrawingError> {
        match *self {
            Self::Rectangular { min_mm, max_mm } => validate_crop_rect(min_mm, max_mm),
            Self::Circular {
                center_mm,
                radius_mm,
            } => validate_crop_circle(center_mm, radius_mm),
        }
    }
}

fn validate_crop_rect(min_mm: [f64; 2], max_mm: [f64; 2]) -> Result<(), DrawingError> {
    if ![min_mm, max_mm].into_iter().flatten().all(f64::is_finite) {
        return Err(DrawingError(
            "crop rectangle: expected finite sheet mm corners".into(),
        ));
    }
    if max_mm[0] - min_mm[0] < MIN_CROP_EXTENT_MM || max_mm[1] - min_mm[1] < MIN_CROP_EXTENT_MM {
        return Err(DrawingError(format!(
            "crop rectangle: expected width and height >= {MIN_CROP_EXTENT_MM} mm"
        )));
    }
    Ok(())
}

fn validate_crop_circle(center_mm: [f64; 2], radius_mm: f64) -> Result<(), DrawingError> {
    if !center_mm.into_iter().all(f64::is_finite) || !radius_mm.is_finite() {
        return Err(DrawingError(
            "crop circle: expected finite sheet mm center and radius".into(),
        ));
    }
    if radius_mm < MIN_CROP_EXTENT_MM * 0.5 {
        return Err(DrawingError(format!(
            "crop circle radius {radius_mm}: expected positive radius"
        )));
    }
    Ok(())
}

/// Authored crop operation attached to a drawing view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingCropSpec {
    #[serde(default = "default_crop_name")]
    pub name: String,
    pub boundary: DrawingCropBoundary,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sketch: Option<String>,
    #[serde(default = "default_true")]
    pub display_cut_lines: bool,
}

impl DrawingCropSpec {
    /// Normalize boundary ordering, default the name, and validate.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        if self.name.trim().is_empty() {
            self.name = DEFAULT_CROP_NAME.into();
        }
        self.boundary = self.boundary.normalized()?;
        self.validate()?;
        Ok(self)
    }

    /// Validate crop naming, optional source sketch name, and boundary geometry.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("crop name", &self.name)?;
        if let Some(sketch) = self.source_sketch.as_deref() {
            require_label("crop source sketch", sketch)?;
        }
        self.boundary.validate()
    }
}

/// 2D curve inside a drawing view-owned sketch, stored in view-relative sheet mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum DrawingViewSketchEntity {
    Line {
        start_mm: [f64; 2],
        end_mm: [f64; 2],
    },
    Circle {
        center_mm: [f64; 2],
        radius_mm: f64,
    },
    Rectangle {
        min_mm: [f64; 2],
        max_mm: [f64; 2],
    },
}

impl DrawingViewSketchEntity {
    /// Validate that the sketch entity has finite coordinates and positive radius.
    pub fn validate(&self) -> Result<(), DrawingError> {
        if !self.has_finite_geometry() {
            return Err(DrawingError(
                "drawing sketch entity: expected finite geometry".into(),
            ));
        }
        Ok(())
    }

    fn has_finite_geometry(&self) -> bool {
        match *self {
            Self::Line {
                start_mm: a,
                end_mm: b,
            }
            | Self::Rectangle {
                min_mm: a,
                max_mm: b,
            } => finite_points(&[a, b]),
            Self::Circle {
                center_mm,
                radius_mm,
            } => finite_points(&[center_mm]) && radius_mm.is_finite() && radius_mm > 0.0,
        }
    }
}

fn finite_points(points: &[[f64; 2]]) -> bool {
    points.iter().flatten().all(|v| v.is_finite())
}

/// View-owned 2D sketch attached to a drawing view (used by sketch-driven Crop and Break-Out).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingViewSketchSpec {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<DrawingViewSketchEntity>,
}

impl DrawingViewSketchSpec {
    /// Validate sketch naming and all contained entities.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("drawing sketch name", &self.name)?;
        for entity in &self.entities {
            entity.validate()?;
        }
        Ok(())
    }

    /// Extract a closed crop boundary from this sketch if it contains one closed profile.
    pub fn closed_crop_boundary(&self) -> Option<DrawingCropBoundary> {
        self.entities.iter().find_map(entity_crop_boundary)
    }

    /// The two ends of the line, when the sketch has one line and no other curve.
    /// Example: `sketch.only_line()` is `None` for a sketch with a line and a circle.
    pub fn only_line(&self) -> Option<[[f64; 2]; 2]> {
        match self.entities.as_slice() {
            [DrawingViewSketchEntity::Line { start_mm, end_mm }] => Some([*start_mm, *end_mm]),
            _ => None,
        }
    }

    /// The middle of the first curve, relative to the middle of the view.
    pub(crate) fn first_middle(&self) -> Option<[f64; 2]> {
        let half = |a: [f64; 2], b: [f64; 2]| [0, 1].map(|k| 0.5 * (a[k] + b[k]));
        Some(match *self.entities.first()? {
            DrawingViewSketchEntity::Line { start_mm, end_mm } => half(start_mm, end_mm),
            DrawingViewSketchEntity::Circle { center_mm, .. } => center_mm,
            DrawingViewSketchEntity::Rectangle { min_mm, max_mm } => half(min_mm, max_mm),
        })
    }

    /// Whether the sketch contains a closed profile usable as a crop boundary.
    pub fn has_closed_profile(&self) -> bool {
        self.closed_crop_boundary().is_some()
    }
}

/// Return the next unused view sketch name (`Sketch1`, `Sketch2`, ...) on `sheet`.
pub fn next_view_sketch_name(sheet: &DrawingSheetRecipe) -> String {
    let mut index = 1usize;
    loop {
        let candidate = format!("Sketch{index}");
        let used = sheet.views.iter().any(|v| {
            v.sketches.iter().any(|s| s.name == candidate)
                || v.section
                    .as_ref()
                    .is_some_and(|sec| sec.sketch_name == candidate)
        });
        if !used {
            return candidate;
        }
        index += 1;
    }
}

impl DrawingDocument {
    /// Add a view-owned sketch to `view_name` on `sheet_index`. Assigns a default name if empty.
    pub fn add_view_sketch(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        mut sketch: DrawingViewSketchSpec,
    ) -> Result<String, DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        if sketch.name.trim().is_empty() {
            sketch.name = next_view_sketch_name(sheet);
        }
        sketch.validate()?;
        ensure_unique_sketch(&sheet.views[idx], view_name, &sketch.name)?;
        let name = sketch.name.clone();
        sheet.views[idx].sketches.push(sketch);
        Ok(name)
    }

    /// Replace the entities of an existing view-owned sketch and sync any dependent crop boundary.
    pub fn update_view_sketch(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        sketch_name: &str,
        entities: Vec<DrawingViewSketchEntity>,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        entities
            .iter()
            .try_for_each(DrawingViewSketchEntity::validate)?;
        let (line, boundary) =
            replace_sketch_entities(&mut sheet.views[idx], view_name, sketch_name, entities)?;
        if let Some(boundary) = boundary {
            sync_view_closed_boundary(&mut sheet.views[idx], sketch_name, &boundary);
        }
        sync_slices_from_sketch(&mut sheet.views, view_name, sketch_name, line);
        Ok(())
    }

    /// Attach or replace the crop boundary on `view_name` on `sheet_index`.
    pub fn set_view_crop(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        spec: DrawingCropSpec,
    ) -> Result<(), DrawingError> {
        let spec = spec.normalized()?;
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        if let Some(source) = spec.source_sketch.as_deref()
            && !sheet.views[idx].sketches.iter().any(|s| s.name == source)
        {
            return Err(DrawingError(format!(
                "crop source sketch {source:?}: not found on view {view_name:?}"
            )));
        }
        sheet.views[idx].crop = Some(spec);
        Ok(())
    }

    /// Toggle whether crop cut lines are displayed on `view_name`.
    pub fn set_view_crop_cut_lines(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        display_cut_lines: bool,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let crop = sheet.views[idx].crop.as_mut().ok_or_else(|| {
            DrawingError(format!("drawing view {view_name:?}: has no crop to update"))
        })?;
        crop.display_cut_lines = display_cut_lines;
        Ok(())
    }

    /// Remove the crop operation from `view_name` on `sheet_index`.
    pub fn remove_view_crop(
        &mut self,
        sheet_index: usize,
        view_name: &str,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        if sheet.views[idx].crop.take().is_none() {
            return Err(DrawingError(format!(
                "drawing view {view_name:?}: has no crop to delete"
            )));
        }
        Ok(())
    }
}

pub(super) fn validate_crop_and_sketches(
    crop: Option<&DrawingCropSpec>,
    sketches: &[DrawingViewSketchSpec],
) -> Result<(), DrawingError> {
    if let Some(crop) = crop {
        crop.validate()?;
    }
    for sketch in sketches {
        sketch.validate()?;
    }
    Ok(())
}

fn entity_crop_boundary(entity: &DrawingViewSketchEntity) -> Option<DrawingCropBoundary> {
    match *entity {
        DrawingViewSketchEntity::Circle {
            center_mm,
            radius_mm,
        } => {
            let boundary = DrawingCropBoundary::Circular {
                center_mm,
                radius_mm,
            };
            boundary.validate().ok().map(|()| boundary)
        }
        DrawingViewSketchEntity::Rectangle { min_mm, max_mm } => {
            (DrawingCropBoundary::Rectangular { min_mm, max_mm })
                .normalized()
                .ok()
        }
        DrawingViewSketchEntity::Line { .. } => None,
    }
}

type SketchUpdate = (Option<[[f64; 2]; 2]>, Option<DrawingCropBoundary>);

fn replace_sketch_entities(
    view: &mut super::DrawingBaseViewDefinition,
    view_name: &str,
    sketch_name: &str,
    entities: Vec<DrawingViewSketchEntity>,
) -> Result<SketchUpdate, DrawingError> {
    let sketch = view
        .sketches
        .iter_mut()
        .find(|s| s.name == sketch_name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing sketch {sketch_name:?}: not found on view {view_name:?}"
            ))
        })?;
    sketch.entities = entities;
    Ok((sketch.only_line(), sketch.closed_crop_boundary()))
}

fn sync_view_closed_boundary(
    view: &mut super::DrawingBaseViewDefinition,
    sketch_name: &str,
    boundary: &DrawingCropBoundary,
) {
    if let Some(crop) = view.crop.as_mut()
        && crop.source_sketch.as_deref() == Some(sketch_name)
    {
        crop.boundary = boundary.clone();
    }
    super::break_out::sync_break_outs_from_sketch(&mut view.break_outs, sketch_name, boundary);
}

fn sync_slices_from_sketch(
    views: &mut [super::DrawingBaseViewDefinition],
    view_name: &str,
    sketch_name: &str,
    line: Option<[[f64; 2]; 2]>,
) {
    let slices = views.iter_mut().flat_map(|view| &mut view.slices);
    for slice in slices.filter(|it| it.is_cut_by(view_name, sketch_name)) {
        // A slice needs exactly one line, thus it keeps the line that it had.
        slice.slice_line_mm = line.unwrap_or(slice.slice_line_mm);
    }
}

fn ensure_unique_sketch(
    view: &super::DrawingBaseViewDefinition,
    view_name: &str,
    name: &str,
) -> Result<(), DrawingError> {
    if view.sketches.iter().any(|s| s.name == name) {
        return Err(DrawingError(format!(
            "drawing sketch {name:?}: already exists on view {view_name:?}"
        )));
    }
    Ok(())
}

fn default_crop_name() -> String {
    DEFAULT_CROP_NAME.into()
}

fn default_true() -> bool {
    true
}

#[cfg(test)]
#[path = "crop_view_tests.rs"]
mod tests;

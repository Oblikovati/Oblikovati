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
            Self::Rectangular { min_mm, max_mm } => {
                if !(min_mm[0].is_finite()
                    && min_mm[1].is_finite()
                    && max_mm[0].is_finite()
                    && max_mm[1].is_finite())
                {
                    return Err(DrawingError(
                        "crop rectangle: expected finite sheet mm corners".into(),
                    ));
                }
                if max_mm[0] - min_mm[0] < MIN_CROP_EXTENT_MM
                    || max_mm[1] - min_mm[1] < MIN_CROP_EXTENT_MM
                {
                    return Err(DrawingError(format!(
                        "crop rectangle: expected width and height >= {MIN_CROP_EXTENT_MM} mm"
                    )));
                }
            }
            Self::Circular {
                center_mm,
                radius_mm,
            } => {
                if !(center_mm[0].is_finite() && center_mm[1].is_finite() && radius_mm.is_finite())
                {
                    return Err(DrawingError(
                        "crop circle: expected finite sheet mm center and radius".into(),
                    ));
                }
                if radius_mm < MIN_CROP_EXTENT_MM * 0.5 {
                    return Err(DrawingError(format!(
                        "crop circle radius {radius_mm}: expected positive radius"
                    )));
                }
            }
        }
        Ok(())
    }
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
    pub fn validate(&self) -> Result<(), DrawingError> {
        let ok = match *self {
            Self::Line { start_mm, end_mm } => {
                [start_mm, end_mm].into_iter().flatten().all(f64::is_finite)
            }
            Self::Circle {
                center_mm,
                radius_mm,
            } => {
                center_mm.into_iter().all(f64::is_finite)
                    && radius_mm.is_finite()
                    && radius_mm > 0.0
            }
            Self::Rectangle { min_mm, max_mm } => {
                [min_mm, max_mm].into_iter().flatten().all(f64::is_finite)
            }
        };
        if !ok {
            return Err(DrawingError(
                "drawing sketch entity: expected finite geometry".into(),
            ));
        }
        Ok(())
    }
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
        for entity in &self.entities {
            match *entity {
                DrawingViewSketchEntity::Circle {
                    center_mm,
                    radius_mm,
                } => {
                    let boundary = DrawingCropBoundary::Circular {
                        center_mm,
                        radius_mm,
                    };
                    if boundary.validate().is_ok() {
                        return Some(boundary);
                    }
                }
                DrawingViewSketchEntity::Rectangle { min_mm, max_mm } => {
                    if let Ok(boundary) =
                        (DrawingCropBoundary::Rectangular { min_mm, max_mm }).normalized()
                    {
                        return Some(boundary);
                    }
                }
                DrawingViewSketchEntity::Line { .. } => {}
            }
        }
        None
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
        let name = sketch.name.clone();
        if sheet.views[idx].sketches.iter().any(|s| s.name == name) {
            return Err(DrawingError(format!(
                "drawing sketch {name:?}: already exists on view {view_name:?}"
            )));
        }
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
        for entity in &entities {
            entity.validate()?;
        }
        let view = &mut sheet.views[idx];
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
        let updated_boundary = sketch.closed_crop_boundary();
        if let Some(boundary) = updated_boundary {
            if let Some(crop) = view.crop.as_mut()
                && crop.source_sketch.as_deref() == Some(sketch_name)
            {
                crop.boundary = boundary.clone();
            }
            super::break_out::sync_break_outs_from_sketch(
                &mut view.break_outs,
                sketch_name,
                &boundary,
            );
        }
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

fn default_crop_name() -> String {
    DEFAULT_CROP_NAME.into()
}

fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::DrawingBaseViewDefinition;
    use oblikovati_api::types::BASE_VIEW_FRONT;

    fn sample_drawing() -> DrawingDocument {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 140.0]).unwrap(),
        )
        .unwrap();
        doc
    }

    #[test]
    fn rectangular_crop_normalizes_and_toggles_cut_lines() {
        let mut doc = sample_drawing();
        doc.set_view_crop(
            0,
            "VIEW1",
            DrawingCropSpec {
                name: String::new(),
                boundary: DrawingCropBoundary::Rectangular {
                    min_mm: [15.0, 20.0],
                    max_mm: [-10.0, -5.0],
                },
                source_sketch: None,
                display_cut_lines: true,
            },
        )
        .unwrap();
        let crop = doc.sheets()[0].views[0].crop.as_ref().unwrap();
        assert_eq!(crop.name, "Crop");
        assert!(crop.display_cut_lines);
        assert_eq!(
            crop.boundary,
            DrawingCropBoundary::Rectangular {
                min_mm: [-10.0, -5.0],
                max_mm: [15.0, 20.0],
            }
        );
        doc.set_view_crop_cut_lines(0, "VIEW1", false).unwrap();
        assert!(
            !doc.sheets()[0].views[0]
                .crop
                .as_ref()
                .unwrap()
                .display_cut_lines
        );
        doc.remove_view_crop(0, "VIEW1").unwrap();
        assert!(doc.sheets()[0].views[0].crop.is_none());
    }

    #[test]
    fn view_sketch_profile_detection_and_circular_crop_sync() {
        let mut doc = sample_drawing();
        let line = DrawingViewSketchEntity::Line {
            start_mm: [-10.0, 0.0],
            end_mm: [10.0, 0.0],
        };
        let open = doc
            .add_view_sketch(
                0,
                "VIEW1",
                DrawingViewSketchSpec {
                    name: String::new(),
                    entities: vec![line],
                },
            )
            .unwrap();
        assert_eq!(open, "Sketch1");
        assert!(!doc.sheets()[0].views[0].sketches[0].has_closed_profile());
        let circle = DrawingViewSketchEntity::Circle {
            center_mm: [0.0, 0.0],
            radius_mm: 12.0,
        };
        let closed = doc
            .add_view_sketch(
                0,
                "VIEW1",
                DrawingViewSketchSpec {
                    name: String::new(),
                    entities: vec![circle],
                },
            )
            .unwrap();
        assert_eq!(closed, "Sketch2");
        let boundary = doc.sheets()[0].views[0].sketches[1]
            .closed_crop_boundary()
            .unwrap();
        doc.set_view_crop(
            0,
            "VIEW1",
            DrawingCropSpec {
                name: String::new(),
                boundary,
                source_sketch: Some(closed.clone()),
                display_cut_lines: true,
            },
        )
        .unwrap();
        let updated = DrawingViewSketchEntity::Circle {
            center_mm: [2.0, 3.0],
            radius_mm: 18.0,
        };
        doc.update_view_sketch(0, "VIEW1", &closed, vec![updated])
            .unwrap();
        assert_eq!(
            doc.sheets()[0].views[0].crop.as_ref().unwrap().boundary,
            DrawingCropBoundary::Circular {
                center_mm: [2.0, 3.0],
                radius_mm: 18.0
            }
        );
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Detail view specification and property edits for drawing views.
use super::{DrawingError, validation::require_label};
use serde::{Deserialize, Serialize};

/// Fence profile drawn on the parent drawing view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DetailFenceShape {
    #[default]
    Circular,
    Rectangular,
}

/// Cutout edge style on the derived detail view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DetailCutoutShape {
    Irregular,
    #[default]
    Smooth,
}

/// Authored parameters for a detail view derived from a parent view on the same sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingDetailSpec {
    pub identifier: String,
    #[serde(default)]
    pub fence_shape: DetailFenceShape,
    #[serde(default)]
    pub cutout_shape: DetailCutoutShape,
    /// Fence center offset from the parent view center in parent-view sheet millimetres.
    pub fence_center_mm: [f64; 2],
    /// Positive fence half-extents in parent-view sheet millimetres (`[r, r]` for circular).
    pub fence_extents_mm: [f64; 2],
    #[serde(default)]
    pub attach_fence: bool,
    #[serde(default)]
    pub full_boundary: bool,
    #[serde(default)]
    pub connection_line: bool,
    #[serde(default)]
    pub scale_from_base: bool,
}

impl DrawingDetailSpec {
    /// Enforce cutout/boundary/connection invariants and validate geometry fields.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        if self.cutout_shape == DetailCutoutShape::Irregular {
            self.full_boundary = false;
            self.connection_line = false;
        }
        if !self.full_boundary {
            self.connection_line = false;
        }
        self.validate()?;
        Ok(self)
    }

    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        require_label("detail identifier", &self.identifier)?;
        if !self.fence_center_mm.iter().all(|v| v.is_finite())
            || !self
                .fence_extents_mm
                .iter()
                .all(|v| v.is_finite() && *v > 0.)
        {
            return Err(DrawingError(format!(
                "detail {:?} fence center {:?}, extents {:?}: expected finite center and positive extents",
                self.identifier, self.fence_center_mm, self.fence_extents_mm
            )));
        }
        Ok(())
    }
}

/// Editable detail-fence and cutout properties for an existing detail view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawingDetailPropertiesEdit {
    pub fence_shape: Option<DetailFenceShape>,
    pub cutout_shape: Option<DetailCutoutShape>,
    pub attach_fence: Option<bool>,
    pub full_boundary: Option<bool>,
    pub connection_line: Option<bool>,
}

/// Return the next alphabetic detail identifier not yet used on the sheet (`A`, `B`, ..., `Z`, `AA`, ...).
pub fn next_detail_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    let used: std::collections::BTreeSet<&str> = existing.collect();
    for index in 0..702usize {
        let candidate = alphabetic_identifier(index);
        if !used.contains(candidate.as_str()) {
            return candidate;
        }
    }
    "A".into()
}

fn alphabetic_identifier(index: usize) -> String {
    if index < 26 {
        return ((b'A' + index as u8) as char).to_string();
    }
    let adjusted = index - 26;
    let first = (b'A' + (adjusted / 26) as u8) as char;
    let second = (b'A' + (adjusted % 26) as u8) as char;
    format!("{first}{second}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::{DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingDocument};
    use oblikovati_api::types::{BASE_VIEW_TOP, HIDDEN_LINE_VIEW_STYLE};

    fn sample_spec(id: &str) -> DrawingDetailSpec {
        DrawingDetailSpec {
            identifier: id.into(),
            fence_shape: DetailFenceShape::Circular,
            cutout_shape: DetailCutoutShape::Smooth,
            fence_center_mm: [5., 4.],
            fence_extents_mm: [12., 12.],
            attach_fence: false,
            full_boundary: true,
            connection_line: true,
            scale_from_base: false,
        }
    }

    #[test]
    fn irregular_cutout_disables_full_boundary_and_connection_line() {
        let mut spec = sample_spec("A");
        spec.cutout_shape = DetailCutoutShape::Irregular;
        let normalized = spec.normalized().unwrap();
        assert!(!normalized.full_boundary);
        assert!(!normalized.connection_line);
    }

    #[test]
    fn duplicate_detail_identifiers_and_scale_link_work() {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        let base =
            DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_TOP, 0.01, [120., 150.]).unwrap();
        doc.add_base_view_definition(0, base).unwrap();

        let d1 = DrawingBaseViewDefinition::new_detail(
            "DETAIL:1",
            "VIEW:1",
            BASE_VIEW_TOP,
            0.02,
            HIDDEN_LINE_VIEW_STYLE,
            [260., 150.],
            sample_spec("C"),
            None,
        )
        .unwrap();
        let d2 = DrawingBaseViewDefinition::new_detail(
            "DETAIL:2",
            "VIEW:1",
            BASE_VIEW_TOP,
            0.02,
            HIDDEN_LINE_VIEW_STYLE,
            [260., 80.],
            sample_spec("E"),
            None,
        )
        .unwrap();
        doc.add_base_view_definition(0, d1).unwrap();
        doc.add_base_view_definition(0, d2).unwrap();

        // Renaming DETAIL:2's identifier to "C" succeeds without duplicate-name failure.
        doc.edit_base_view(
            0,
            "DETAIL:2",
            DrawingBaseViewEdit {
                name: Some("C"),
                scale_from_base: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        let sheet = &doc.sheets()[0];
        assert_eq!(sheet.views[1].display_identifier(), "C");
        assert_eq!(sheet.views[2].display_identifier(), "C");
        assert!((sheet.views[2].scale - 0.01).abs() < 1e-9);
        assert_eq!(sheet.views[2].label(), "DETAIL C  SCALE 1:100");
    }

    #[test]
    fn next_detail_identifier_skips_used_letters() {
        assert_eq!(next_detail_identifier(std::iter::empty()), "A");
        assert_eq!(next_detail_identifier(["A", "B"].into_iter()), "C");
    }
}

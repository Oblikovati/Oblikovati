// SPDX-License-Identifier: GPL-2.0-only
//! Keep persisted sketch recipe versions tied to authored data.
use super::*;
impl PlacedSketch {
    pub(super) fn recipe(&self) -> PlacedSketchRecipe {
        let (plane, plane_options, plane_feature, plane_face, plane_origin, wrapped_cylinder) =
            match &self.placement {
                SketchPlacement::Fixed(frame) => (
                    Some(frame.recipe()),
                    Some(frame.options()),
                    None,
                    None,
                    None,
                    None,
                ),
                SketchPlacement::WorkPlane(id) => (None, None, Some(*id), None, None, None),
                SketchPlacement::Face(reference) => {
                    (None, None, None, Some(reference.clone()), None, None)
                }
                SketchPlacement::OriginPlane(origin) => {
                    (None, None, None, None, Some(*origin), None)
                }
                SketchPlacement::WrappedCylinder(wrapped) => {
                    (None, None, None, None, None, Some(wrapped.clone()))
                }
            };
        PlacedSketchRecipe {
            id: self.id,
            name: self.name.clone(),
            visible: (!self.visible).then_some(false),
            constraints_shown: self.constraints_shown.then_some(true),
            hidden_constraint_glyphs: self.hidden_constraint_glyphs.iter().copied().collect(),
            line_style: (self.line_style != SketchLineStyle::default())
                .then(|| self.line_style.clone()),
            plane,
            plane_options,
            plane_feature,
            plane_face,
            wrapped_cylinder,
            plane_origin,
            orientation: self.orientation,
            frame_edit: self.frame_edit.clone(),
            point_projections: self.point_projections.clone(),
            geometry_projections: self.geometry_projections.clone(),
            block_instances: self.block_instances.clone(),
            images: self.images.clone(),
            drafting: self.drafting.clone(),
            geometry: self.geometry.recipe(),
        }
    }
    pub(super) fn recipe_version(&self) -> u32 {
        if let Some(version) = self.drafting.version() {
            return version;
        }
        if matches!(self.placement, SketchPlacement::WrappedCylinder(_)) {
            return 21;
        }
        if !self.geometry_projections.is_empty() {
            return 19;
        }
        if !self.images.is_empty() {
            return 18;
        }
        if !self.hidden_constraint_glyphs.is_empty() {
            return 17;
        }
        if self.frame_edit.is_some() {
            return 15;
        }
        if matches!(self.placement, SketchPlacement::OriginPlane(_)) {
            return 13;
        }
        if matches!(self.placement, SketchPlacement::Face(_)) {
            return 12;
        }
        if !self.block_instances.is_empty() {
            return 11;
        }
        if self.line_style != SketchLineStyle::default() {
            return 7;
        }
        if self.constraints_shown {
            return 6;
        }
        if !self.visible {
            return 5;
        }
        if !self.point_projections.is_empty() {
            return 4;
        }
        if self.orientation.is_some() {
            return 3;
        }
        if matches!(self.placement, SketchPlacement::WorkPlane(_)) {
            return 2;
        }
        1
    }
}
impl DocumentSketches {
    pub(super) fn placement_recipe_version(&self) -> u32 {
        let mut drafting = self.sketches.iter().map(|sketch| &sketch.drafting);
        if let Some(version) = drafting.find_map(SketchDrafting::version) {
            return version;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| matches!(sketch.placement, SketchPlacement::WrappedCylinder(_)))
        {
            return 21;
        }
        if self.block_definitions.iter().any(|block| {
            block.line_type().is_some()
                || block.line_weight().is_some()
                || block.line_scale().is_some()
        }) || self
            .sketches
            .iter()
            .flat_map(|sketch| sketch.block_instances())
            .any(|instance| {
                instance.line_type().is_some()
                    || instance.line_weight().is_some()
                    || instance.line_scale().is_some()
            })
        {
            return 20;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| !sketch.geometry_projections.is_empty())
        {
            return 19;
        }
        if self.sketches.iter().any(|sketch| !sketch.images.is_empty()) {
            return 18;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| !sketch.hidden_constraint_glyphs.is_empty())
        {
            return 17;
        }
        if self
            .block_definitions
            .iter()
            .any(|block| block.color().is_some())
            || self
                .sketches
                .iter()
                .flat_map(|sketch| sketch.block_instances())
                .any(|instance| instance.color().is_some())
        {
            return 16;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| sketch.frame_edit.is_some())
        {
            return 15;
        }
        if !self.spatial_sketches.is_empty() {
            return 14;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| matches!(sketch.placement, SketchPlacement::OriginPlane(_)))
        {
            return 13;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| matches!(sketch.placement, SketchPlacement::Face(_)))
        {
            return 12;
        }
        if self
            .sketches
            .iter()
            .any(|sketch| !sketch.block_instances.is_empty())
        {
            return 11;
        }
        if self
            .block_definitions
            .iter()
            .any(|block| !block.geometry().owned_entity_ids().is_empty())
        {
            return 9;
        }
        if !self.block_definitions.is_empty() {
            return 8;
        }
        self.sketches
            .iter()
            .map(PlacedSketch::recipe_version)
            .max()
            .unwrap_or(1)
    }
}

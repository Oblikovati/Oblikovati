// SPDX-License-Identifier: GPL-2.0-only
//! The request that the panel of a 3D dimension makes (#4453).

use crate::document_sketch::DocumentSketches;
use oblikovati_api::{
    types::{DIM3_D_LINE_LENGTH, DIM3_D_TWO_LINE_ANGLE},
    wire::AddSketch3DDimensionArgs,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

/// The size of a dimension without a typed expression.
const DEFAULT_SIZE: &str = "25 mm";

impl DocumentSketches {
    /// The request for a dimension of `entities` in the open 3D sketch, with the size of the panel.
    /// The caller gives the index of the sketch. Parentheses mark a driven size.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// let panel = PropertyPanelSpec::new("Sketch3D.Dimension", "General Dimension");
    /// let sketches = oblikovati_sketch::DocumentSketches::default();
    /// let request = sketches.spatial_dimension_request(&panel, vec![4]);
    /// assert_eq!(request.expression, "25 mm");
    /// ```
    pub fn spatial_dimension_request(
        &self,
        panel: &PropertyPanelSpec,
        entities: Vec<u64>,
    ) -> AddSketch3DDimensionArgs {
        let kind = match self.measures_angle(panel, &entities) {
            true => DIM3_D_TWO_LINE_ANGLE,
            false => DIM3_D_LINE_LENGTH,
        };
        AddSketch3DDimensionArgs {
            kind: kind.0.into_owned(),
            entities: Some(entities),
            expression: size_of(panel),
            ..Default::default()
        }
    }

    /// The geometry decides. Without it, the unit of the size in the panel does.
    fn measures_angle(&self, panel: &PropertyPanelSpec, entities: &[u64]) -> bool {
        let mut sketches = self.spatial_sketches().iter();
        let open = sketches.find(|sketch| sketch.editing());
        let measured = open.and_then(|sketch| sketch.preview_dimension_for_entities(entities));
        measured.map_or_else(|| panel_takes_angle(panel), |(_, is_angle, ..)| is_angle)
    }
}

fn controls(panel: &PropertyPanelSpec) -> impl Iterator<Item = &PanelControlSpec> {
    panel.sections.iter().flat_map(|section| &section.controls)
}

fn panel_takes_angle(panel: &PropertyPanelSpec) -> bool {
    controls(panel).any(|control| {
        matches!(
            control,
            PanelControlSpec::QuantityInput { id, dimension: Dimension::Angle, .. }
                if id == "expression"
        )
    })
}

fn size_of(panel: &PropertyPanelSpec) -> String {
    let typed = controls(panel).find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == "expression" => {
            Some(expression.trim())
        }
        _ => None,
    });
    let size = typed
        .filter(|text| !text.is_empty())
        .unwrap_or(DEFAULT_SIZE);
    let driven = super::dimension_preview::is_driven_toggle_checked(panel);
    match driven && !size.starts_with('(') {
        true => format!("({size})"),
        false => size.to_owned(),
    }
}

#[cfg(test)]
#[path = "spatial_sketch_dimension_request_tests.rs"]
mod tests;

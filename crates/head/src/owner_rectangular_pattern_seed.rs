// SPDX-License-Identifier: GPL-2.0-only
//! Edit seed hydration and draft-to-automation input conversion for Rectangular Pattern (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::{
    RectangularIrregularInput, RectangularPatternInputs, parse_pattern_length_cm,
};
use oblikovati_gui::{
    GuiPatternBoundaryDraft, GuiPatternIrregularRow, GuiRectangularPatternEditSeed,
    GuiRectangularPatternRequest,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        rectangular_pattern::{
            PatternBoundaryOptions, PatternDirectionRef, RectangularPatternDefinition,
        },
    },
    history::DocumentSnapshot,
    quantity::{Dimension, Quantity},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiRectangularPatternEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        if let PartFeatureDefinition::RectangularPattern(def) = feature.definition() {
            seeds.insert(feature.id(), seed_from_definition(snapshot, def));
        }
    }
    seeds
}

fn seed_from_definition(
    snapshot: &DocumentSnapshot,
    def: &RectangularPatternDefinition,
) -> GuiRectangularPatternEditSeed {
    let recipe = def.recipe();
    let opts = &recipe.options;
    let direction_axes = std::array::from_fn(|axis| {
        opts.direction_axes[axis].or_else(|| infer_direction_ref(recipe.steps[axis]))
    });
    let direction_reversed = std::array::from_fn(|axis| {
        if opts.direction_axes[axis].is_some() {
            opts.direction_reversed[axis]
        } else {
            infer_reversed(recipe.steps[axis])
        }
    });
    let distances = std::array::from_fn(|axis| {
        let len = vector_length(recipe.steps[axis]);
        if len > 1.0e-9 {
            format_length(snapshot, len)
        } else {
            "10 mm".into()
        }
    });
    let irregular = std::array::from_fn(|axis| {
        opts.irregular_distances[axis]
            .iter()
            .map(|row| GuiPatternIrregularRow {
                members: row.members.clone(),
                distance: format_length(snapshot, row.distance_cm),
            })
            .collect()
    });
    let boundary = opts.boundary.as_ref().map(|b| GuiPatternBoundaryDraft {
        face: b.face.clone(),
        offset: format_length(snapshot, b.offset_cm),
        inclusion: b.inclusion.to_gui(),
        occurrence_base: b.occurrence_base.to_gui(),
    });
    GuiRectangularPatternEditSeed {
        mode: opts.pattern_mode.to_gui(),
        sources: recipe.sources.clone(),
        direction_axes: direction_axes.map(ToGui::to_gui),
        direction_reversed,
        counts: recipe.counts.map(|c| c.to_string()),
        distances,
        distribution: opts.distribution.to_gui(),
        mid_plane: recipe.mid_plane,
        irregular,
        creation_method: opts.creation_method.to_gui(),
        orientation: opts.orientation.to_gui(),
        boundary,
    }
}

pub(super) fn request_to_inputs(
    snapshot: &DocumentSnapshot,
    request: &GuiRectangularPatternRequest,
) -> Result<RectangularPatternInputs, String> {
    let mut counts = [1u32; 2];
    for (axis, slot) in counts.iter_mut().enumerate() {
        *slot = request.counts[axis].trim().parse::<u32>().map_err(|_| {
            format!(
                "Direction {} count {:?}: expected a positive integer",
                axis + 1,
                request.counts[axis]
            )
        })?;
    }
    let direction_vectors =
        std::array::from_fn(|axis| request.direction_axes[axis].and_then(|dir| dir.unit_vector()));
    let irregular = std::array::from_fn(|axis| {
        request.irregular[axis]
            .iter()
            .map(|row| RectangularIrregularInput {
                members: row.members.clone(),
                distance: row.distance.clone(),
            })
            .collect()
    });
    let boundary = match &request.boundary {
        Some(draft) => {
            let offset_cm = parse_pattern_length_cm(snapshot, &draft.offset, "Boundary Offset")
                .map_err(|cause| cause.to_string())?;
            Some(PatternBoundaryOptions {
                face: draft.face.clone(),
                offset_cm,
                inclusion: draft.inclusion.from_gui(),
                occurrence_base: draft.occurrence_base.from_gui(),
            })
        }
        None => None,
    };
    Ok(RectangularPatternInputs {
        mode: request.mode.from_gui(),
        sources: request.sources.clone(),
        direction_axes: request.direction_axes.map(FromGui::from_gui),
        direction_vectors,
        direction_reversed: request.direction_reversed,
        counts,
        distances: request.distances.clone(),
        distribution: request.distribution.from_gui(),
        mid_plane: request.mid_plane,
        irregular,
        creation_method: request.creation_method.from_gui(),
        orientation: request.orientation.from_gui(),
        boundary,
        suppressed: BTreeSet::new(),
    })
}

fn format_length(snapshot: &DocumentSnapshot, value_cm: f64) -> String {
    let units = snapshot.parameters.units();
    let preferred = units.to_preferred(Quantity::new(value_cm, Dimension::Length));
    let unit = units.preferred_name(Dimension::Length);
    let rounded = (preferred * 1000.0).round() / 1000.0;
    let raw = format!("{rounded:.3}");
    let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
    let num = if trimmed.is_empty() { "0" } else { trimmed };
    format!("{num} {unit}")
}

fn vector_length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn infer_direction_ref(step: [f64; 3]) -> Option<PatternDirectionRef> {
    let len = vector_length(step);
    if len <= 1.0e-9 {
        return None;
    }
    let u = [step[0] / len, step[1] / len, step[2] / len];
    if u[0].abs() > 0.999 {
        Some(PatternDirectionRef::OriginX)
    } else if u[1].abs() > 0.999 {
        Some(PatternDirectionRef::OriginY)
    } else if u[2].abs() > 0.999 {
        Some(PatternDirectionRef::OriginZ)
    } else {
        Some(PatternDirectionRef::Custom(u))
    }
}

fn infer_reversed(step: [f64; 3]) -> bool {
    let len = vector_length(step);
    if len <= 1.0e-9 {
        return false;
    }
    let u = [step[0] / len, step[1] / len, step[2] / len];
    (u[0].abs() > 0.999 && u[0] < 0.0)
        || (u[1].abs() > 0.999 && u[1] < 0.0)
        || (u[2].abs() > 0.999 && u[2] < 0.0)
}

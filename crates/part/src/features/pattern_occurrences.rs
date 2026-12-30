// SPDX-License-Identifier: GPL-2.0-only
//! The occurrences of the pattern in an open panel: which one the user clicks, and the size that it
//! has before the user changes it (#4432).
use super::{
    PartFeatureKind, PartFeatureSlice,
    linked_args::SizeLinks,
    list_field,
    panel_edit::part_before,
    pattern_fields::OCCURRENCE,
    spec::{FieldBlueprint, InitialPanelValues, expr_val},
    spec_for,
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId, circular_pattern::CircularPatternDefinition, move_body::ResolvedBodyMotion,
        part::PartFeatureDefinition, rectangular_pattern::RectangularPatternDefinition,
    },
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

/// One copy of the sources: its number, its place, and its size along each direction.
struct Occurrence {
    number: String,
    motion: ResolvedBodyMotion,
    sizes: Vec<PanelValue>,
}

impl PartFeatureSlice {
    /// The occurrence of the pattern in the panel that is nearest to a place on the model; nothing
    /// when the source itself is the nearest one. `id` is the pattern that the panel changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let slice = PartFeatureSlice::new(PartFeatureKind::CircularPattern);
    /// let found = slice.occurrence_at(&doc, &mut eval, None, &Default::default(), [0.0; 3]);
    /// assert!(found.is_err(), "the panel has no source");
    /// ```
    pub fn occurrence_at(
        &self,
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        id: Option<FeatureId>,
        values: &InitialPanelValues,
        place: [f64; 3],
    ) -> Result<Option<String>, DomainError> {
        let values = with_complete_rows(self.kind(), values);
        let (part, pattern) = self.panel_pattern(doc, eval, id, &values)?;
        // The names of the copies also have the source in them, thus use the part without the pattern.
        let mut before = match id {
            Some(id) => part_before(doc, id)?,
            None => doc.clone(),
        };
        let evaluated = eval.evaluate(&mut before)?;
        let center = source_center(&evaluated, sources(&pattern))?;
        Self::nearest_occurrence(&part, &pattern, center, place)
    }

    fn nearest_occurrence(
        part: &PartDocument,
        pattern: &PartFeatureDefinition,
        center: [f64; 3],
        place: [f64; 3],
    ) -> Result<Option<String>, DomainError> {
        let distance = |at: [f64; 3]| vec3::norm(vec3::sub(at, place));
        let mut nearest = (distance(center), None);
        for occurrence in occurrences(part, pattern)? {
            let away = distance(occurrence.motion.moved(center));
            if away < nearest.0 {
                nearest = (away, Some(format!("{OCCURRENCE}{}", occurrence.number)));
            }
        }
        Ok(nearest.1)
    }

    /// The angle, or the distance along a direction (0 or 1), that the selected occurrence has
    /// from the other fields of the panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let slice = PartFeatureSlice::new(PartFeatureKind::CircularPattern);
    /// let first = ("occurrence:1", 0);
    /// let size = slice.occurrence_size(&doc, &mut eval, None, &Default::default(), first);
    /// assert!(size.is_err(), "the panel has no source");
    /// ```
    pub fn occurrence_size(
        &self,
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        id: Option<FeatureId>,
        values: &InitialPanelValues,
        (item, direction): (&str, usize),
    ) -> Result<PanelValue, DomainError> {
        let mut regular = values.clone();
        for (list, _) in step_lists(self.kind()) {
            regular.remove(list);
        }
        let (part, pattern) = self.panel_pattern(doc, eval, id, &regular)?;
        let mut all = occurrences(&part, &pattern)?.into_iter();
        let found = all.find(|one| item.strip_prefix(OCCURRENCE) == Some(one.number.as_str()));
        let size = found.and_then(|mut one| {
            (direction < one.sizes.len()).then(|| one.sizes.swap_remove(direction))
        });
        size.ok_or_else(|| wire_err(item, "an occurrence of the pattern in the panel"))
    }

    /// The pattern of the panel values, in a copy of the part that has it or its sources.
    fn panel_pattern(
        &self,
        doc: &PartDocument,
        eval: &mut PartEvaluationService,
        id: Option<FeatureId>,
        values: &InitialPanelValues,
    ) -> Result<(PartDocument, PartFeatureDefinition), DomainError> {
        if let Some(id) = id {
            let mut before = part_before(doc, id)?;
            let pattern = self.rebuild(&mut before, eval, values, SizeLinks::Keep)?;
            return Ok((before, pattern));
        }
        let mut copy = doc.clone();
        self.create_from_panel(&mut copy, eval, values)?;
        let made = copy.features().features().last();
        let made = made.ok_or_else(|| wire_err("panel pattern", "a new pattern"))?;
        let definition = made.definition().clone();
        Ok((copy, definition))
    }
}

pub(super) fn step_lists(
    kind: PartFeatureKind,
) -> impl Iterator<Item = (&'static str, &'static list_field::StepSpec)> {
    let sections = spec_for(kind).sections.iter();
    let fields = sections.flat_map(|section| section.fields);
    fields.filter_map(|field| match *field {
        FieldBlueprint::Steps { id, spec } => Some((id, spec)),
        _ => None,
    })
}

/// The user selects the members of a new row now, thus that row has no effect yet.
fn with_complete_rows(kind: PartFeatureKind, values: &InitialPanelValues) -> InitialPanelValues {
    let mut complete = values.clone();
    let is_set =
        |value: &PanelValue| !matches!(value, PanelValue::Selection(items) if items.is_empty());
    for (id, spec) in step_lists(kind) {
        let mut list = spec.steps(id, values);
        list.steps
            .retain(|row| row.len() == spec.fields.len() && row.values().all(is_set));
        list.active = 0;
        spec.show(id, &mut complete, &list);
    }
    complete
}

fn sources(pattern: &PartFeatureDefinition) -> &[FeatureId] {
    match pattern {
        PartFeatureDefinition::CircularPattern(pattern) => &pattern.recipe().sources,
        PartFeatureDefinition::RectangularPattern(pattern) => &pattern.recipe().sources,
        _ => &[],
    }
}

fn occurrences(
    part: &PartDocument,
    pattern: &PartFeatureDefinition,
) -> Result<Vec<Occurrence>, DomainError> {
    let found = match pattern {
        PartFeatureDefinition::CircularPattern(pattern) => circular(part, pattern),
        PartFeatureDefinition::RectangularPattern(pattern) => rectangular(pattern),
        other => Err(format!(
            "{}: expected a pattern with occurrences",
            other.kind()
        )),
    };
    found.map_err(|cause| wire_err("pattern occurrences", cause))
}

fn circular(
    part: &PartDocument,
    pattern: &CircularPatternDefinition,
) -> Result<Vec<Occurrence>, String> {
    let recipe = pattern.recipe();
    let angles = pattern.occurrence_angles(part.parameters())?.into_iter();
    let occurrence = |(member, _, radians): (u32, i64, f64)| Occurrence {
        number: member.to_string(),
        motion: ResolvedBodyMotion::Rotation {
            origin: recipe.origin,
            direction: recipe.direction,
            radians,
        },
        sizes: vec![expr_val(radians.to_degrees(), "deg")],
    };
    Ok(angles.map(occurrence).collect())
}

fn rectangular(pattern: &RectangularPatternDefinition) -> Result<Vec<Occurrence>, String> {
    let all = pattern.occurrences()?.into_iter();
    let millimeters = |axis, cell| expr_val(10.0 * pattern.distance_along(axis, cell), "mm");
    let occurrence = |one: crate::feature::extrusion_pattern::ExtrusionPatternOccurrence| {
        let [x, y] = one.offset;
        Occurrence {
            number: format!("{x},{y}"),
            motion: one.motion,
            sizes: vec![millimeters(0, [x, y]), millimeters(1, [x, y])],
        }
    };
    Ok(all.map(occurrence).collect())
}

/// The middle of the faces that the sources made.
fn source_center(part: &EvaluatedPart, sources: &[FeatureId]) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (part.scope(), part.document_guid());
    for body in part.evaluation().ordered_bodies() {
        let center = body.source_center(scope, guid, sources);
        if let Some(center) = center.map_err(|cause| wire_err("pattern source", cause))? {
            return Ok(center);
        }
    }
    Err(wire_err(
        format!("pattern sources {sources:?}"),
        "sources that have a face on a body",
    ))
}

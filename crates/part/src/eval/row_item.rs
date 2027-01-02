// SPDX-License-Identifier: GPL-2.0-only
//! What a row of the Model Browser is for a selection field (#4308).

use super::{
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
    section_pick::section_of,
    text_item::{is_text_item, only_text},
};
use crate::{document::PartDocument, kernel::sketch_prism::sketch_region_count};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

impl EvaluatedPart {
    /// Change a browser row into the item that a selector of `kind` takes. A row is
    /// `feature:<id>`, `sketch:<id>`, `body/<n>`, or an origin item such as `origin/axis/x`;
    /// a selected item such as `face:<key>` stays as it is when the selector takes it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let item = evaluated.row_item(&part, SelectorKind::Axis, "origin/axis/x");
    /// assert_eq!(item.unwrap(), "origin/axis/x");
    /// assert!(evaluated.row_item(&part, SelectorKind::Face, "origin/axis/x").is_err());
    /// ```
    pub fn row_item(
        &self,
        part: &PartDocument,
        kind: SelectorKind,
        row: &str,
    ) -> Result<String, DomainError> {
        let refused = |expected: &str| eval_err(format!("browser row {row:?}"), expected);
        if let Some(sketch) = row.strip_prefix("sketch:").filter(|id| !id.contains('/')) {
            let sketch = sketch.parse().map_err(|_| refused("sketch:<id>"))?;
            return self.sketch_row_item(part, kind, DocumentSketchId(sketch));
        }
        let datum = self.row_datum(part, row);
        let is_body = datum.is_none() && (row.starts_with("feature:") || row.starts_with("body/"));
        let item = datum.unwrap_or_else(|| row.to_owned());
        row_matches_kind(part, kind, &item, is_body)
            .then(|| selected_row(part, kind, item))
            .ok_or_else(|| refused(wanted_row(kind)))
    }

    /// The reference of a work feature: `feature:4` is, for example, `plane/4`.
    fn row_datum(&self, part: &PartDocument, row: &str) -> Option<String> {
        let number = row.strip_prefix("feature:");
        let mut names = self.datum_shapes(part).into_iter().map(|(name, _, _)| name);
        names.find(|name| match number {
            Some(number) => name.split_once('/').is_some_and(|(_, id)| id == number),
            None => name == row,
        })
    }

    fn sketch_row_item(
        &self,
        part: &PartDocument,
        kind: SelectorKind,
        sketch: DocumentSketchId,
    ) -> Result<String, DomainError> {
        let row = format!("sketch:{}", sketch.0);
        let refused = |expected: String| eval_err(format!("browser row {row:?}"), expected);
        match kind {
            SelectorKind::SketchEntity | SelectorKind::AnyEntity => Ok(row),
            SelectorKind::Profile | SelectorKind::Section => {
                self.sketch_profile_row_item(part, sketch, &row)
            }
            _ => Err(refused(wanted_row(kind).into())),
        }
    }

    fn sketch_profile_row_item(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
        row: &str,
    ) -> Result<String, DomainError> {
        let refused = |expected: String| eval_err(format!("browser row {row:?}"), expected);
        match self.profile_count(part, sketch)? {
            1 => Ok(format!("{row}/profile/0")),
            0 => only_text(part, sketch)
                .ok_or_else(|| refused("a sketch with a closed profile or one text".into())),
            count => Err(refused(format!(
                "a sketch with one closed profile, got {count}; select one in the window"
            ))),
        }
    }

    pub(super) fn profile_count(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
    ) -> Result<usize, DomainError> {
        let subject = || format!("sketch {} profiles", sketch.0);
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let solved = snapshot.require_converged_resolved_sketch_with_datums(sketch, &datums);
        let solved = solved.map_err(|cause| eval_err(subject(), cause))?;
        sketch_region_count(solved, default_part_policy())
            .map_err(|cause| eval_err(subject(), cause))
    }
}

const fn wanted_row(kind: SelectorKind) -> &'static str {
    match kind {
        SelectorKind::WorkPlane => "a work plane",
        SelectorKind::Axis => "a work axis",
        SelectorKind::Vertex => "a work point",
        SelectorKind::Body => "a body or a feature",
        SelectorKind::Face => "a face; select it in the window",
        SelectorKind::Edge => "an edge; select it in the window",
        SelectorKind::Curve => "an edge or a sketch curve; select it in the window",
        SelectorKind::Profile | SelectorKind::SketchEntity | SelectorKind::Section => "a sketch",
        SelectorKind::AnyEntity => "an item",
        SelectorKind::Boundary | SelectorKind::Place => "a work plane or a work point",
        SelectorKind::Occurrence => "an occurrence; select it in the window",
    }
}

/// A selected curve of a closed profile stands for the profile, as a click on it does.
fn selected_row(part: &PartDocument, kind: SelectorKind, item: String) -> String {
    match kind {
        SelectorKind::Section => section_of(part, item, None),
        _ => item,
    }
}

fn has_word(item: &str, words: &[&str]) -> bool {
    words.iter().any(|word| item.contains(word))
}

fn row_matches_kind(part: &PartDocument, kind: SelectorKind, item: &str, is_body: bool) -> bool {
    match kind {
        SelectorKind::WorkPlane => item.contains("plane/"),
        SelectorKind::Axis => item.contains("axis/"),
        SelectorKind::Vertex => item.contains("point/"),
        SelectorKind::Body => is_body,
        SelectorKind::Face => item.starts_with("face:"),
        SelectorKind::Edge => item.starts_with("edge:"),
        SelectorKind::SketchEntity => item.contains("/entity/"),
        SelectorKind::Profile => item.contains("/profile/") || is_text_item(part, item),
        SelectorKind::AnyEntity => true,
        SelectorKind::Section => has_word(item, &["/profile/", "/entity/", "edge:"]),
        SelectorKind::Curve => has_word(item, &["/entity/", "edge:"]),
        SelectorKind::Boundary => has_word(item, &["plane/", "point/", "face:"]),
        SelectorKind::Place => has_word(item, &["plane/", "point/"]),
        SelectorKind::Occurrence => false,
    }
}

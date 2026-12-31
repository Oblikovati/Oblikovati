// SPDX-License-Identifier: GPL-2.0-only
//! The panel fields that the rectangular and the circular pattern have in common: the irregular
//! members, the boundary, and the point that stands for an occurrence (#4432).
use super::{
    field::{choice, one_pick, picks, quantity},
    list_field::{StepSpec, Steps},
    panel_input::PanelInput,
    panel_values::{face_values, value_text},
    spec::{FieldBlueprint, InitialPanelValues, SectionBlueprint, sel_val},
    wire_helpers::{dto::decode_wire_ref, point_ref},
};
use crate::feature::{
    circular_pattern::CircularPatternPointRef, work_geometry::WorkPointReference,
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Dimension, DomainError};

/// The start of the selection item of one occurrence.
pub(crate) const OCCURRENCE: &str = "occurrence:";
/// The last inclusion of both patterns; it needs a point of the user.
pub(crate) const BY_POINT: &str = "Occurrence Base";
pub(crate) const CREATION_METHODS: &[&str] = &["Optimized", "Identical", "Adjust"];

pub(crate) const BOUNDARY: FieldBlueprint =
    picks("boundary", "Boundary", SelectorKind::Face, 0, Some(1));
pub(crate) const OFFSET: FieldBlueprint =
    quantity("boundary_offset", "Offset", Dimension::Length, "0 mm");
pub(crate) const OCCURRENCE_BASE: FieldBlueprint =
    one_pick("occurrence_base", BY_POINT, SelectorKind::Vertex);

/// The section with the creation method; it is closed because the default is good for most parts.
pub(crate) const fn advanced(fields: &'static [FieldBlueprint]) -> SectionBlueprint {
    SectionBlueprint {
        id: "advanced",
        title: "Advanced Properties",
        collapsed: true,
        fields,
    }
}

pub(crate) const fn extents(fields: &'static [FieldBlueprint]) -> SectionBlueprint {
    SectionBlueprint {
        id: "extents",
        title: "Extents",
        collapsed: true,
        fields,
    }
}

pub(crate) const fn creation_method(default: &'static str) -> FieldBlueprint {
    choice(
        "creation_method",
        "Creation Method",
        CREATION_METHODS,
        default,
    )
}

/// The rows of the irregular members: the field of the members, and the field of their size.
pub(crate) const fn irregular(
    add_label: &'static str,
    fields: &'static [&'static str],
    summary: fn(&InitialPanelValues) -> [String; 2],
) -> StepSpec {
    StepSpec {
        add_label,
        fields,
        titles: ["Members", "Value"],
        summary,
        is_optional: true,
        lists_one: true,
    }
}

/// The texts of one row, for example "1 Member" and "60 deg".
pub(crate) fn row_texts(row: &InitialPanelValues, [members, size]: [&str; 2]) -> [String; 2] {
    let count = match row.get(members) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    };
    let members = match count {
        0 => "Select Members".to_owned(),
        1 => "1 Member".to_owned(),
        count => format!("{count} Members"),
    };
    [members, row.get(size).map(value_text).unwrap_or_default()]
}

/// Show the rows of an existing pattern; the first one is open.
pub(crate) fn show_rows(
    values: &mut InitialPanelValues,
    (id, spec): (&str, &StepSpec),
    rows: Vec<InitialPanelValues>,
) {
    if !rows.is_empty() {
        let list = Steps {
            active: 0,
            steps: rows,
        };
        spec.show(id, values, &list);
    }
}

/// The boundary of the panel, before a pattern gives its own meaning to the inclusion.
pub(crate) struct BoundaryInput {
    pub(crate) face: Vec<u8>,
    pub(crate) offset_cm: f64,
    pub(crate) inclusion: String,
    pub(crate) base: Option<CircularPatternPointRef>,
}

impl PanelInput<'_> {
    /// The numbers of the selected occurrences, without the start of their items.
    pub(crate) fn occurrences(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        if items.is_empty() {
            return Err(self.refuse(id, "at least one occurrence of the pattern"));
        }
        let number = |item: &String| item.strip_prefix(OCCURRENCE).map(str::to_owned);
        let numbers: Option<Vec<_>> = items.iter().map(number).collect();
        numbers.ok_or_else(|| self.refuse(id, "occurrences of the pattern"))
    }

    /// A point that keeps its link to a work point.
    pub(crate) fn pattern_point(
        &mut self,
        id: &'static str,
    ) -> Result<Option<CircularPatternPointRef>, DomainError> {
        let Some(item) = self.optional_pick(id)? else {
            return Ok(None);
        };
        if item.contains(',') {
            let at = self.points(id)?;
            return Ok(at.first().copied().map(CircularPatternPointRef::Custom));
        }
        let link = point_ref(&item).map_err(|cause| self.refuse(id, cause))?;
        Ok(Some(match link {
            WorkPointReference::Origin => CircularPatternPointRef::OriginCenter,
            WorkPointReference::Feature(point) => CircularPatternPointRef::WorkPoint(point),
        }))
    }

    fn empty_boundary_result(
        &self,
        offset_cm: f64,
        inclusion: &str,
        first_inclusion: &str,
    ) -> Result<Option<BoundaryInput>, DomainError> {
        if offset_cm == 0.0 && inclusion == first_inclusion {
            return Ok(None);
        }
        Err(self.refuse("boundary", "a face for the offset and the inclusion"))
    }

    fn boundary_base(
        &mut self,
        inclusion: &str,
    ) -> Result<Option<CircularPatternPointRef>, DomainError> {
        if inclusion == BY_POINT {
            self.pattern_point("occurrence_base")
        } else {
            Ok(None)
        }
    }

    /// The boundary, or nothing. An offset or an inclusion has no effect without a face.
    pub(crate) fn pattern_boundary(
        &mut self,
        first_inclusion: &str,
    ) -> Result<Option<BoundaryInput>, DomainError> {
        let offset_cm = self.length_cm("boundary_offset")?;
        let inclusion = self.choice("inclusion")?;
        self.not_applicable(&["occurrence_base"]);
        if self.picks("boundary")?.is_empty() {
            return self.empty_boundary_result(offset_cm, &inclusion, first_inclusion);
        }
        let face = decode_wire_ref(&self.faces("boundary")?.remove(0), "boundary")?;
        let base = self.boundary_base(&inclusion)?;
        Ok(Some(BoundaryInput {
            face,
            offset_cm,
            inclusion,
            base,
        }))
    }
}

pub(crate) fn point_value(point: Option<CircularPatternPointRef>) -> PanelValue {
    let item = point.map(|point| match point {
        CircularPatternPointRef::OriginCenter => "origin/point/center".to_owned(),
        CircularPatternPointRef::WorkPoint(id) => format!("point/{}", id.0),
        CircularPatternPointRef::Custom(at) => super::panel_input::point_text(at),
    });
    sel_val(item.into_iter().collect())
}

pub(crate) fn boundary_value(face: &[u8]) -> PanelValue {
    face_values(&[face.to_vec()])
}

// SPDX-License-Identifier: GPL-2.0-only
//! The distances of an extrusion as lines in the model, which the user can drag (#4432).
use super::{
    COMMAND, SPEC,
    direction::{self, ASYMMETRIC},
    output,
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::{
        panel_input::PanelInput,
        spec::InitialPanelValues,
        surfacing_slices::{
            align_handles,
            object_scale::{self, ROTATIONAL_COMMAND},
        },
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

/// What the field of a handle holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleUnit {
    /// A length. The ratio gives it in cm.
    Length,
    /// The size of a tangent, a number without a unit.
    Number,
    /// The factor of the size of an object.
    Scale,
}

/// A handle whose end the user can also move around its base.
#[derive(Clone, Debug, PartialEq)]
pub struct HandleTurn {
    /// The panel field with the angle.
    pub field: &'static str,
    /// The axis of the turn. A positive angle is counterclockwise about it.
    pub axis: [f64; 3],
    /// The unit vector of the line at the angle 0.
    pub rest: [f64; 3],
}

/// One distance of the open panel: a line from the profile to the end of its side.
#[derive(Clone, Debug, PartialEq)]
pub struct DistanceHandle {
    /// The panel field with the distance.
    pub field: &'static str,
    /// The middle of the profile (cm).
    pub base: [f64; 3],
    /// The unit vector from the profile to the end.
    pub direction: [f64; 3],
    /// The length of the line (cm).
    pub length: f64,
    /// The distance in the field for each centimeter of the line.
    pub ratio: f64,
    pub unit: HandleUnit,
    pub turn: Option<HandleTurn>,
}

impl DistanceHandle {
    /// True when the field holds a length, and false for a number such as a scale.
    pub fn has_unit(&self) -> bool {
        self.unit == HandleUnit::Length
    }

    /// What a number without a unit is. A length tells it by its unit.
    pub fn word(&self) -> &'static str {
        match self.unit {
            HandleUnit::Length => "",
            HandleUnit::Number => "Tangent ",
            HandleUnit::Scale => "Scale ",
        }
    }
}

impl EvaluatedPart {
    /// The distances that the panel of `command` has for these values. A panel without a usable
    /// profile, or with a different end, has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let values = Default::default();
    /// let handles = part.distance_handles(&doc, "Create.Extrude", &values);
    /// assert!(handles.is_empty(), "the part has no profile");
    /// ```
    pub fn distance_handles(
        &self,
        doc: &PartDocument,
        command: &str,
        values: &InitialPanelValues,
    ) -> Vec<DistanceHandle> {
        let found = match command {
            COMMAND => handles(PanelInput::new(doc, self, &SPEC, values)),
            align_handles::COMMAND => {
                align_handles::handles(PanelInput::new(doc, self, &align_handles::SPEC, values))
            }
            ROTATIONAL_COMMAND => object_scale::handle::handles(doc, self, values),
            _ => return Vec::new(),
        };
        found.unwrap_or_default()
    }
}

fn handles(mut input: PanelInput<'_>) -> Result<Vec<DistanceHandle>, DomainError> {
    let Some((base, normal)) = profile_middle(&mut input)? else {
        return Ok(Vec::new());
    };
    let mut handles = Vec::new();
    for (field, extent, side, ratio) in sides(&mut input)? {
        if input.choice(extent)? != "Distance" {
            continue;
        }
        let direction = normal.map(|part| part * side);
        let length = input.length_cm(field)? / ratio;
        handles.push(distance_line(field, (base, direction), length, ratio));
    }
    Ok(handles)
}

fn distance_line(
    field: &'static str,
    (base, direction): Middle,
    length: f64,
    ratio: f64,
) -> DistanceHandle {
    DistanceHandle {
        field,
        base,
        direction,
        length,
        ratio,
        unit: HandleUnit::Length,
        turn: None,
    }
}

/// The field, its extent, its side of the sketch, and the sides that share the distance.
type Side = (&'static str, &'static str, f64, f64);

fn sides(input: &mut PanelInput<'_>) -> Result<Vec<Side>, DomainError> {
    let first = |side, ratio| ("distance", "extent", side, ratio);
    Ok(match direction::argument(input)? {
        Some("negative") => vec![first(-1.0, 1.0)],
        Some("symmetric") => vec![first(1.0, 2.0)],
        Some(ASYMMETRIC) => vec![first(1.0, 1.0), ("distance2", "extent2", -1.0, 1.0)],
        _ => vec![first(1.0, 1.0)],
    })
}

/// A place (cm) and the direction away from the sketch.
type Middle = ([f64; 3], [f64; 3]);

/// The middle of the first profile and the normal of its sketch. A start at a reference is not
/// at the profile.
fn profile_middle(input: &mut PanelInput<'_>) -> Result<Option<Middle>, DomainError> {
    if input.picks("profiles")?.is_empty() || input.choice("start")? != "Sketch Plane" {
        return Ok(None);
    }
    let arguments = output::profile_arguments(input)?;
    let (Some(index), Some(profile)) = (
        arguments.get("sketchIndex").and_then(|it| it.as_i64()),
        arguments
            .get("profileIndices")
            .and_then(|it| it[0].as_i64()),
    ) else {
        return Ok(None);
    };
    let sketch = input.doc.sketches().at_wire_index(index);
    let sketch = sketch
        .map_err(|cause| input.refuse("profiles", cause))?
        .id();
    middle_of(input, sketch, profile).map(Some)
}

fn middle_of(
    input: &PanelInput<'_>,
    sketch: DocumentSketchId,
    profile: i64,
) -> Result<Middle, DomainError> {
    let refuse = |cause: String| input.refuse("profiles", cause);
    let measured = input.doc.sketch_region_properties(sketch, profile, "low")?;
    let plane = input.part.sketch_plane(input.doc, sketch).map_err(refuse)?;
    let Some(&[x, y]) = measured.centroid.as_deref() else {
        return Err(refuse("a profile with a middle".into()));
    };
    let base = plane.to_model([x, y]);
    Ok((
        base.map_err(|cause| refuse(cause.to_string()))?,
        plane.normal(),
    ))
}

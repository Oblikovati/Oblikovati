// SPDX-License-Identifier: GPL-2.0-only
//! What a click gives to a tool that measures, and what the view shows of the locators (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorSlot, document::refused,
    measurement::LocatorReading, tool_of_command,
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    kernel::body_queries::locator_geometry::{edge_circle, edge_part_near, face_uv_near},
    vec3::add,
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Dimension, DomainError, Quantity, UnitsOfMeasure};

/// The view line, its visible parts, and the pick radius, as in `EvaluatedPart::pick_item`.
type SightArgs<'a> = ([[f64; 3]; 2], &'a [([f64; 2], bool)], [f64; 2]);

/// What the view draws of one locator, in centimeters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownLocator {
    pub id: u64,
    pub name: String,
    /// The user hid it, thus only the browser shows it.
    pub hidden: bool,
    /// A leader goes to a text also when nobody moved the text.
    pub is_note: bool,
    /// The values, such as "Distance: 5 mm", then the ends with their places, such as "Point Locator
    /// at 0 mm, 5 mm, 0 mm".
    pub details: Vec<String>,
    /// The name, the text, the place, and the measured place of each label.
    pub labels: Vec<(String, String, [f64; 3], [f64; 3])>,
    pub lines: Vec<Vec<[f64; 3]>>,
    pub marks: Vec<[f64; 3]>,
    /// Why the locator has no value now.
    pub problem: Option<String>,
}

impl EvaluatedPart {
    /// The anchor at the cursor for the item `index` of the tool `command`: `None` when nothing
    /// is there, and an error when the tool cannot use the item. The other arguments are as in
    /// [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[5.0, 5.0, 10.0], [0.0, 0.0, -1.0]];
    /// let sight = (line, [([0.0, 100.0], false)].as_slice(), [0.1, 0.0]);
    /// let found = evaluated.pick_locator_anchor(&part, ("Inspect.MeasureRadius", 0), sight);
    /// assert_eq!(found.unwrap(), None);
    /// ```
    pub fn pick_locator_anchor(
        &self,
        part: &PartDocument,
        (command, index): (&str, usize),
        sight: SightArgs<'_>,
    ) -> Result<Option<String>, DomainError> {
        let tool = tool_of_command(command);
        let slot = tool.and_then(|tool| tool.slots.get(index));
        let (slot, _) = slot.ok_or_else(|| {
            let subject = format!("item {index} of {command:?}");
            refused(subject, "an item that the tool needs")
        })?;
        let anchor = match slot {
            LocatorSlot::Place => self.place_anchor(part, sight)?,
            LocatorSlot::OnCurve => self.curve_anchor(part, sight)?,
            LocatorSlot::Circle => self.circle_anchor(part, sight)?,
            LocatorSlot::Target => self.target_anchor(part, sight)?,
        };
        Ok(anchor.map(|anchor| anchor.to_string()))
    }

    /// The smallest thing at the cursor: a point, then an edge, then a face.
    fn place_anchor(
        &self,
        part: &PartDocument,
        (line, spans, aperture): SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let point = self.pick_item(part, SelectorKind::Vertex, line, spans, aperture)?;
        if let Some(work) = point.filter(|item| item.contains('/')) {
            return Ok(Some(LocatorAnchor::Work(work)));
        }
        if let Some((key, _)) = self.pick_vertex(part, line, spans, aperture)? {
            return Ok(Some(LocatorAnchor::Vertex(key)));
        }
        if let Some(edge) = self.curve_anchor(part, (line, spans, aperture))? {
            return Ok(Some(edge));
        }
        self.surface_anchor(part, line, spans)
    }

    fn curve_anchor(
        &self,
        part: &PartDocument,
        (line, spans, aperture): SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let Some((item, at)) = self.pick_edge_item(part, line, spans, aperture)? else {
            return Ok(None);
        };
        let key = item.trim_start_matches("edge:");
        let place = self
            .locator_edge(key)
            .and_then(|edge| edge_part_near(&edge, at));
        let place = place.map_err(|cause| refused(item.clone(), &cause))?;
        Ok(Some(LocatorAnchor::OnEdge(key.to_owned(), place)))
    }

    fn circle_anchor(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let anchor = self.curve_anchor(part, sight)?;
        let Some(LocatorAnchor::OnEdge(key, _)) = &anchor else {
            return Ok(None);
        };
        let circle = self.locator_edge(key).and_then(|edge| edge_circle(&edge));
        match circle.map_err(|cause| refused("the curve".into(), &cause))? {
            Some(_) => Ok(anchor),
            None => Err(refused(
                "The selected curve is not a circle".into(),
                "a circle",
            )),
        }
    }

    fn surface_anchor(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let Some(pick) = self.pick_surface(part, line, spans)? else {
            return Ok(None);
        };
        let key = pick.face_key;
        let uv = self
            .locator_face(&key)
            .and_then(|face| face_uv_near(&face, pick.point));
        let uv = uv.map_err(|cause| refused(format!("face {key}"), &cause))?;
        Ok(Some(LocatorAnchor::OnFace(key, uv)))
    }

    fn target_anchor(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        if let Some(LocatorAnchor::OnEdge(key, _)) = self.curve_anchor(part, sight)? {
            return Ok(Some(LocatorAnchor::Edge(key)));
        }
        let surface = self.surface_anchor(part, sight.0, sight.1)?;
        Ok(surface.map(|anchor| match anchor {
            LocatorAnchor::OnFace(key, _) => LocatorAnchor::Face(key),
            other => other,
        }))
    }

    /// Measure each locator of `part` on the geometry that it has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.shown_locators(&part).is_empty());
    /// ```
    pub fn shown_locators(&self, part: &PartDocument) -> Vec<ShownLocator> {
        let units = part.parameters().units();
        let locators = part.extras.locators.iter();
        let show = |locator| ShownLocator::new(locator, self.read_locator(locator), units);
        locators.map(show).collect()
    }

    /// Measure the locator that `PartDocument::add_locator` adds for the same arguments. The
    /// document does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let at = ["origin/point/center".to_owned()];
    /// let view = [0.0, 0.0, -1.0];
    /// let shown = evaluated.preview_locator(&part, "Inspect.Annotate", &at, &[], view);
    /// assert_eq!(shown.unwrap().name, "Annotation1");
    /// assert!(part.locator_names().is_empty());
    /// ```
    pub fn preview_locator(
        &self,
        part: &PartDocument,
        command: &str,
        anchors: &[String],
        options: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<ShownLocator, DomainError> {
        let locator = part.draft_locator(command, anchors, options, view)?;
        let units = part.parameters().units();
        Ok(ShownLocator::new(
            &locator,
            self.read_locator(&locator),
            units,
        ))
    }
}

impl ShownLocator {
    fn new(
        locator: &Locator,
        reading: Result<LocatorReading, String>,
        units: &UnitsOfMeasure,
    ) -> Self {
        let mut shown = Self {
            id: locator.id,
            name: locator.name.clone(),
            hidden: locator.hidden,
            is_note: locator.kind == LocatorKind::Annotation,
            ..Self::default()
        };
        match reading {
            Ok(reading) => shown.take(locator, reading, units),
            Err(cause) => shown.problem = Some(cause),
        }
        shown
    }

    fn take(&mut self, locator: &Locator, reading: LocatorReading, units: &UnitsOfMeasure) {
        let ends = locator.anchors.iter().zip(&reading.marks);
        let ends = ends.map(|(anchor, at)| end_text(anchor, *at, units));
        let values = reading.values.iter();
        let values = values.map(|value| value.row_text(units, locator));
        self.details = values.chain(ends).collect();
        (self.lines, self.marks) = (reading.lines, reading.marks);
        self.labels.extend(reading.values.iter().map(|value| {
            let offset = locator.label_offsets.get(value.name).copied();
            let at = add(value.at, offset.unwrap_or_default());
            let text = value.text(units, locator);
            (value.name.to_owned(), text, at, value.at)
        }));
    }
}

fn end_text(anchor: &LocatorAnchor, at: [f64; 3], units: &UnitsOfMeasure) -> String {
    let shown = at.map(|part| {
        let length = units.display_rounded_expression(Quantity::new(part, Dimension::Length));
        length.unwrap_or_else(|cause| cause.to_string())
    });
    format!("{} at {}", anchor.point_name(), shown.join(", "))
}

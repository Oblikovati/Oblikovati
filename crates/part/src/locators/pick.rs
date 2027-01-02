// SPDX-License-Identifier: GPL-2.0-only
//! What a click gives to a tool that measures, and what the view shows of the locators (#4405).

use super::{
    Locator, LocatorAnchor, LocatorCache, LocatorKind, LocatorOptions, LocatorSlot,
    deviation_display::divide_comb,
    document::refused,
    list_field::{PICK, PICK_ALL},
    measurement::LocatorReading,
    paint::LocatorPaint,
    tool_of_command,
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    kernel::body_queries::{
        collect_unique_shapes,
        locator_geometry::{edge_circle, edge_part_near, face_uv_near},
    },
    vec3::add,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Dimension, DomainError, Quantity, UnitsOfMeasure};

/// The view line, its visible parts, and the pick radius, as in `EvaluatedPart::pick_item`.
pub(super) type SightArgs<'a> = ([[f64; 3]; 2], &'a [([f64; 2], bool)], [f64; 2]);

/// The command, the index of the wanted item, and the changed fields of the panel.
pub type LocatorItem<'a> = (&'a str, usize, &'a [(String, PanelValue)]);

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
    /// The place that the user can move along the measured curve.
    pub marker: Option<[f64; 3]>,
    /// The places of a check, each with the difference that is too large.
    pub stations: Vec<([f64; 3], Option<String>)>,
    /// The results of the edges, each at its place, and whether the edge passes.
    pub edges: Vec<([f64; 3], String, bool)>,
    /// The lines of a comb, each with whether the check passes there.
    pub comb: Vec<(Vec<[f64; 3]>, bool)>,
    /// The needles whose size is outside the display thresholds.
    pub grey: Vec<Vec<[f64; 3]>>,
    /// Why the locator has no value now.
    pub problem: Option<String>,
    /// The colors on the surfaces.
    pub paint: LocatorPaint,
}

fn whole(found: Option<LocatorAnchor>) -> Option<LocatorAnchor> {
    found.map(LocatorAnchor::whole)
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
    /// let found = evaluated.pick_locator_anchor(&part, ("Inspect.MeasureRadius", 0, &[]), sight);
    /// assert_eq!(found.unwrap(), None);
    /// ```
    pub fn pick_locator_anchor(
        &self,
        part: &PartDocument,
        (command, index, options): LocatorItem<'_>,
        sight: SightArgs<'_>,
    ) -> Result<Option<String>, DomainError> {
        let options = LocatorOptions::shown(options, part.parameters().units());
        let slot = tool_of_command(command).and_then(|tool| tool.slot(index, &options));
        let (slot, _) = slot.ok_or_else(|| {
            let subject = format!("item {index} of {command:?}");
            refused(subject, "an item that the tool needs")
        })?;
        let anchor = self.slot_anchor((*slot, PICK.chosen(&options)), part, sight)?;
        Ok(anchor.map(|anchor| anchor.to_string()))
    }

    fn slot_anchor(
        &self,
        (slot, wants): (LocatorSlot, &str),
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        match slot {
            LocatorSlot::Place => self.place_anchor(part, sight),
            LocatorSlot::OnCurve => self.curve_anchor(part, sight),
            LocatorSlot::AlongCurve => self.marker_anchor(part, sight),
            LocatorSlot::Circle => self.circle_anchor(part, sight),
            LocatorSlot::Target => self.target_anchor(part, sight),
            LocatorSlot::Curve => self.curve_anchor(part, sight).map(whole),
            LocatorSlot::Surface => self.surface_anchor(part, sight.0, sight.1).map(whole),
            LocatorSlot::Mesh | LocatorSlot::SurfaceOrMesh | LocatorSlot::Body => {
                self.whole_anchor(slot, part, sight)
            }
            LocatorSlot::PlaneOrObject => self.plane_or_object_anchor(part, sight, wants),
        }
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

    fn marker_anchor(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let anchor = self.curve_anchor(part, sight)?;
        let marker = anchor.map(|anchor| self.along_curve(anchor)).transpose();
        marker.map_err(|cause| refused("the curve".into(), &cause))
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

    pub(super) fn mesh_at(
        &self,
        part: &PartDocument,
        (line, spans, _): SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let Some(pick) = self.pick_surface(part, line, spans)? else {
            return Ok(None);
        };
        let mesh = self.mesh_anchor(&pick.face_key);
        mesh.map(Some).map_err(|cause| refused(cause, "a mesh"))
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
        let found = match self.curve_anchor(part, sight)? {
            None => self.surface_anchor(part, sight.0, sight.1)?,
            curve => curve,
        };
        Ok(found.map(LocatorAnchor::whole))
    }

    /// A curve, a work plane that no surface covers, a mesh, or a surface: the first one that the
    /// user `wants`. The sides of the triangles of a mesh are no curves.
    fn plane_or_object_anchor(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
        wants: &str,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let takes = |kind: &str| [PICK_ALL, kind].contains(&wants);
        let [mesh, curve] = self.mesh_or_curve(part, sight)?;
        let plane = self.work_plane_anchor(part, sight)?;
        let surface = match mesh {
            Some(_) => None,
            None => self.surface_anchor(part, sight.0, sight.1)?,
        };
        let kinds = ["Curve", "Plane", "Mesh", "Surface"];
        let found = kinds.into_iter().zip([curve, plane, mesh, surface]);
        let mut wanted = found.filter(|(kind, _)| takes(kind));
        let first = wanted.find_map(|(_, anchor)| anchor);
        Ok(first.map(LocatorAnchor::whole))
    }

    fn work_plane_anchor(
        &self,
        part: &PartDocument,
        (line, spans, aperture): SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let plane = self.pick_item(part, SelectorKind::WorkPlane, line, spans, aperture)?;
        let plane = plane.filter(|item| item.contains('/'));
        Ok(plane.map(LocatorAnchor::Work))
    }

    /// The mesh below the cursor, and the curve at the cursor that is not a side of its triangles.
    fn mesh_or_curve(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<[Option<LocatorAnchor>; 2], DomainError> {
        let below = self.pick_surface(part, sight.0, sight.1)?;
        let mesh = below.and_then(|pick| self.mesh_anchor(&pick.face_key).ok());
        let curve = self.curve_anchor(part, sight)?;
        let is_own = |curve: &LocatorAnchor| match &mesh {
            Some(mesh) => self.is_side_of(curve, mesh).unwrap_or(false),
            None => false,
        };
        let curve = curve.filter(|curve| !is_own(curve));
        Ok([mesh, curve])
    }

    fn is_side_of(&self, curve: &LocatorAnchor, mesh: &LocatorAnchor) -> Result<bool, String> {
        let (LocatorAnchor::OnEdge(edge, _), LocatorAnchor::Body(mesh)) = (curve, mesh) else {
            return Ok(false);
        };
        let (edge, mesh) = (self.locator_edge(edge)?, self.locator_body(mesh)?);
        let sides = collect_unique_shapes(&mesh, ShapeEnum::Edge, ShapeEnum::Shape)?;
        Ok(sides.iter().any(|side| side.is_same(&edge)))
    }

    /// The value of each locator of `part` on the geometry that it has now. A measurement stays until
    /// its own geometry changes.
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
        self.shown_locators_with(part, None)
    }

    /// As [`Self::shown_locators`], with the marker of one locator at a part (0 to 1) of the length of
    /// its curve. The document does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.shown_locators_with(&part, Some((7, 0.3))).is_empty());
    /// ```
    pub fn shown_locators_with(
        &self,
        part: &PartDocument,
        marker: Option<(u64, f64)>,
    ) -> Vec<ShownLocator> {
        self.shown_as(part, |locator| {
            let held = marker.filter(|(id, _)| *id == locator.id);
            held.map(|(_, at)| locator.with_marker(at))
        })
    }

    /// The value of each locator, or of the one that `instead` gives for it.
    pub(super) fn shown_as(
        &self,
        part: &PartDocument,
        instead: impl Fn(&Locator) -> Option<Locator>,
    ) -> Vec<ShownLocator> {
        let locators = part.extras.locators.iter();
        let mut cache = self.locator_cache();
        // The locator of the open tool has the next ID.
        let next = part.next_locator_id();
        cache.keep_only(|id| id == next || locators.clone().any(|locator| locator.id == id));
        let show = |locator: &Locator| {
            let changed = instead(locator);
            self.shown_now(part, changed.as_ref().unwrap_or(locator), &mut cache)
        };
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
        Ok(self.shown_now(part, &locator, &mut self.locator_cache()))
    }

    fn shown_now(
        &self,
        part: &PartDocument,
        locator: &Locator,
        cache: &mut LocatorCache,
    ) -> ShownLocator {
        let measured = self.with_visible_surfaces(part, locator);
        let reading = measured.and_then(|it| cache.read(self, &it));
        let units = locator.options.units(part.parameters().units());
        ShownLocator::new(locator, reading, &units)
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
        self.details = detail_rows(locator, &reading, units);
        self.labels.extend(reading.values.iter().map(|value| {
            let offset = locator.label_offsets.get(value.name).copied();
            let at = add(value.at, offset.unwrap_or_default());
            let text = value.text(units, locator);
            (value.name.to_owned(), text, at, value.at)
        }));
        let [needles, grey] = divide_comb(&locator.options, reading.needles);
        (self.lines, self.marks) = (reading.lines, reading.marks);
        self.lines.extend(needles);
        self.grey = grey;
        self.marker = reading.marker;
        (self.stations, self.edges) = (reading.stations, reading.edges);
        self.comb = reading.comb;
        self.paint = reading.paint;
        self.paint.legend = locator.paint_legend(units);
    }
}

fn detail_rows(locator: &Locator, reading: &LocatorReading, units: &UnitsOfMeasure) -> Vec<String> {
    let values = reading.values.iter();
    let values = values.map(|value| value.row_text(units, locator));
    let spans = reading.spans.iter();
    let spans = spans.map(|(name, ends)| format!("{name} from {}", ends_text(ends, units)));
    let mut rows: Vec<_> = values
        .chain(spans)
        .chain(limit_rows(reading, units))
        .collect();
    rows.extend(reading.notes.iter().cloned());
    rows.extend(locator.option_rows(units));
    if reading.spans.is_empty() && reading.places.is_empty() && reading.tolerance.is_none() {
        let ends = locator.anchors.iter().zip(&reading.marks);
        rows.extend(ends.map(|(anchor, at)| end_text(anchor, *at, units)));
    }
    rows
}

/// The place of each value that is at one place only, then the largest possible error.
fn limit_rows(reading: &LocatorReading, units: &UnitsOfMeasure) -> Vec<String> {
    let places = reading.places.iter();
    let places = places.map(|(name, at)| format!("{name} at {}", place_text(at, units)));
    let tolerance = reading.tolerance.map(|it| tolerance_text(it, units));
    let error = reading.value_error;
    let error = error.map(|(it, unit)| format!("Tolerance: {}", unit.text(it, units)));
    places.chain(tolerance).chain(error).collect()
}

fn end_text(anchor: &LocatorAnchor, at: [f64; 3], units: &UnitsOfMeasure) -> String {
    format!("{} at {}", anchor.point_name(), place_text(&at, units))
}

fn ends_text(ends: &[[f64; 3]; 2], units: &UnitsOfMeasure) -> String {
    ends.each_ref().map(|at| place_text(at, units)).join(" to ")
}

fn length_text(length: f64, units: &UnitsOfMeasure) -> String {
    amount_text(length, Dimension::Length, units)
}

fn place_text(at: &[f64; 3], units: &UnitsOfMeasure) -> String {
    at.map(|part| length_text(part, units)).join(", ")
}

pub(super) fn amount_text(amount: f64, dimension: Dimension, units: &UnitsOfMeasure) -> String {
    let shown = units.display_rounded_expression(Quantity::new(amount, dimension));
    shown.unwrap_or_else(|cause| cause.to_string())
}

/// The error in full steps of 1 um, and never less than it is.
fn tolerance_text(tolerance: f64, units: &UnitsOfMeasure) -> String {
    let steps = (tolerance / STEP_CM - LEAST_STEP).ceil().max(0.0);
    format!("Tolerance: {}", length_text(steps * STEP_CM, units))
}

const STEP_CM: f64 = 1.0e-4; // tol:display — 1 um, the last digit of a label in mm
/// A rounding error of the arithmetic is not a full step.
const LEAST_STEP: f64 = 1.0e-6; // tol:display — part of a step

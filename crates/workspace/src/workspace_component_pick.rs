// SPDX-License-Identifier: GPL-2.0-only
//! Pick what the active Assembly shows under a view line, and give the border of a picked item
//! (#4308).
//!
//! `occurrence/2` is a component of the assembly. `occurrence/2/face:<key>` is a face of its
//! part, and `occurrence/2/5/edge:<key>` is an edge of a part in a placed subassembly.

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_api::types::{WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_YZ_PLANE};
use oblikovati_assembly::{AssemblyLoadMode, EvaluatedAssembly, EvaluatedOccurrence};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::path::Path;

const COMPONENT: &str = "occurrence/";
/// Each origin plane of an assembly with its normal; each goes through the origin.
const ORIGIN_PLANES: [(&str, [f64; 3]); 3] = [
    (WORK_REF_YZ_PLANE, [1.0, 0.0, 0.0]),
    (WORK_REF_XZ_PLANE, [0.0, 1.0, 0.0]),
    (WORK_REF_XY_PLANE, [0.0, 0.0, 1.0]),
];

type Point = [f64; 3];
type Segments = Vec<[Point; 2]>;

/// The view line (point, unit direction), its visible parts, and the pick radius around it.
#[derive(Clone)]
pub(crate) struct ViewSight {
    pub(crate) line: [Point; 2],
    pub(crate) spans: Vec<([f64; 2], bool)>,
    pub(crate) aperture: [f64; 2],
}

impl ViewSight {
    /// This sight in the frame of a component, and the length there of one unit along the line.
    fn in_component(&self, placed: &EvaluatedOccurrence) -> (Self, f64) {
        let (line, stretch) = placed.line_in_component(self.line);
        let spans = self.spans.iter();
        let spans =
            spans.map(|([enter, leave], capped)| ([enter * stretch, leave * stretch], *capped));
        // The growth of the radius is a ratio of two lengths, thus a scale does not change it.
        let aperture = [self.aperture[0] * stretch, self.aperture[1]];
        let spans = spans.collect();
        (
            Self {
                line,
                spans,
                aperture,
            },
            stretch,
        )
    }

    /// The parallel sight through `at`, and how far `at` is along it.
    fn through(&self, at: Point) -> (Self, f64) {
        let [start, along] = self.line;
        let reach = reach_of(self.line, at);
        let beside: Point = std::array::from_fn(|i| at[i] - along[i] * reach - start[i]);
        let start = std::array::from_fn(|i| start[i] + beside[i]);
        let line = [start, along];
        (
            Self {
                line,
                ..self.clone()
            },
            reach,
        )
    }
}

/// The nearest face of the assembly at the cursor.
struct FrontFace<'a> {
    placed: &'a EvaluatedOccurrence,
    face_key: String,
    reach: f64,
}

impl<F: DocumentFiles> Workspace<F> {
    pub(crate) fn active_assembly(&self) -> Option<DocumentId> {
        let document = self.active_document()?;
        document.as_assembly().map(|_| document.id())
    }

    /// The item of `kind` at the cursor. A body stands for the component that has it.
    pub(crate) fn pick_component_item(
        &mut self,
        kind: SelectorKind,
        sight: &ViewSight,
    ) -> Result<Option<String>, WorkspaceError> {
        if is_sketch_kind(kind) {
            return self.sketch_item_of_assembly(kind, sight);
        }
        let shown = self.shown_components()?;
        if kind == SelectorKind::Edge {
            return self.edge_of_component(&shown, sight);
        }
        let front = self.front_face(&shown, sight)?;
        let is_plane = |front: &FrontFace<'_>| face_frame(front.placed, &front.face_key).is_some();
        let item = match kind {
            SelectorKind::Body | SelectorKind::AnyEntity => {
                front.map(|front| component_text(&front.placed.occurrence_path[..1]))
            }
            SelectorKind::Face => front.map(|front| face_text(&front)),
            SelectorKind::WorkPlane => front.filter(is_plane).map(|front| face_text(&front)),
            other => return Err(unknown_pick(other)),
        };
        Ok(item)
    }

    /// The item of a sketch that belongs to the assembly itself (#4428).
    fn sketch_item_of_assembly(
        &mut self,
        kind: SelectorKind,
        sight: &ViewSight,
    ) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_assembly()?;
        self.state.read_sketch_owner(id, |sketches, part| {
            sketches.pick_item(part, kind, sight.line, &sight.spans, sight.aperture)
        })
    }

    fn picked_assembly(&self) -> Result<DocumentId, WorkspaceError> {
        let id = self.active_assembly();
        id.ok_or_else(|| refused("pick of a component: expected an active Assembly".to_owned()))
    }

    /// Each component of the active Assembly that a view line (point, unit direction) goes
    /// through, from the front to the back, with the first point on it. `spans` are the visible
    /// parts of the line, as in [`Self::pick_active_surface`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.components_on_line(line, &[]).is_err());
    /// ```
    pub fn components_on_line(
        &mut self,
        line: [Point; 2],
        spans: &[([f64; 2], bool)],
    ) -> Result<Vec<(u64, Point)>, WorkspaceError> {
        let shown = self.shown_components()?;
        let sight = ViewSight {
            line,
            spans: spans.to_vec(),
            aperture: [0.0; 2],
        };
        let mut faces = Vec::new();
        for placed in &shown {
            faces.extend(self.face_of_component(placed, &sight)?);
        }
        faces.sort_by(|a, b| a.reach.total_cmp(&b.reach));
        let mut found: Vec<(u64, Point)> = Vec::new();
        for face in faces {
            let id = face.placed.occurrence_path[0];
            if found.iter().all(|(other, _)| *other != id) {
                let [start, along] = line;
                found.push((
                    id,
                    std::array::from_fn(|i| start[i] + along[i] * face.reach),
                ));
            }
        }
        Ok(found)
    }

    fn shown_components(&mut self) -> Result<Vec<EvaluatedOccurrence>, WorkspaceError> {
        let id = self.picked_assembly()?;
        self.shown_components_of(id)
    }

    pub(crate) fn shown_components_of(
        &mut self,
        id: DocumentId,
    ) -> Result<Vec<EvaluatedOccurrence>, WorkspaceError> {
        self.state.ensure_component_evaluated(id)?;
        let evaluated = self.evaluate_assembly(id)?;
        if evaluated.load_mode() == AssemblyLoadMode::Express {
            return Err(refused(
                "pick in an assembly in Express Mode: expected loaded components; use Load Full"
                    .to_owned(),
            ));
        }
        let shown = evaluated
            .occurrences()
            .iter()
            .filter(|placed| !placed.hidden);
        Ok(shown.cloned().collect())
    }

    fn front_face<'a>(
        &self,
        shown: &'a [EvaluatedOccurrence],
        sight: &ViewSight,
    ) -> Result<Option<FrontFace<'a>>, WorkspaceError> {
        let mut front: Option<FrontFace<'a>> = None;
        for placed in shown {
            let Some(face) = self.face_of_component(placed, sight)? else {
                continue;
            };
            if front.as_ref().is_none_or(|front| face.reach < front.reach) {
                front = Some(face);
            }
        }
        Ok(front)
    }

    fn face_of_component<'a>(
        &self,
        placed: &'a EvaluatedOccurrence,
        sight: &ViewSight,
    ) -> Result<Option<FrontFace<'a>>, WorkspaceError> {
        let (local, stretch) = sight.in_component(placed);
        let part = self.component_part(&placed.occurrence_path)?;
        let hit = placed.part.pick_surface(part, local.line, &local.spans)?;
        Ok(hit.map(|hit| FrontFace {
            placed,
            reach: reach_of(local.line, hit.point) / stretch,
            face_key: hit.face_key,
        }))
    }

    /// The nearest edge at the cursor that no other component covers.
    fn edge_of_component(
        &self,
        shown: &[EvaluatedOccurrence],
        sight: &ViewSight,
    ) -> Result<Option<String>, WorkspaceError> {
        let mut nearest: Option<(f64, String)> = None;
        for placed in shown {
            let Some((edge, at)) = self.edge_at(placed, sight)? else {
                continue;
            };
            let (beside, reach) = sight.through(at);
            let radius = sight.aperture[0] + sight.aperture[1] * reach.max(0.0);
            let front = self.front_face(shown, &beside)?;
            let is_seen = front.is_none_or(|front| front.reach >= reach - radius);
            if is_seen && nearest.as_ref().is_none_or(|(best, _)| reach < *best) {
                nearest = Some((reach, edge));
            }
        }
        Ok(nearest.map(|(_, edge)| edge))
    }

    /// The edge of one component at the cursor, and its position in the assembly.
    fn edge_at(
        &self,
        placed: &EvaluatedOccurrence,
        sight: &ViewSight,
    ) -> Result<Option<(String, Point)>, WorkspaceError> {
        let (local, _) = sight.in_component(placed);
        let part = self.component_part(&placed.occurrence_path)?;
        let (line, spans) = (local.line, &local.spans);
        let edge = placed
            .part
            .pick_edge_item(part, line, spans, local.aperture)?;
        let component = component_text(&placed.occurrence_path);
        Ok(edge.map(|(edge, at)| (format!("{component}/{edge}"), placed.point_in_assembly(at))))
    }

    /// The open part at the end of an occurrence path of the active assembly.
    fn component_part(&self, path: &[u64]) -> Result<&PartDocument, WorkspaceError> {
        let assembly = self.active_assembly();
        self.part_below(assembly.ok_or_else(|| missing_part(path))?, path)
    }

    fn part_below(
        &self,
        assembly: DocumentId,
        path: &[u64],
    ) -> Result<&PartDocument, WorkspaceError> {
        let missing = || missing_part(path);
        let mut id = assembly;
        for step in path {
            id = self.component_document(id, *step).ok_or_else(missing)?;
        }
        let part = self.document(id).and_then(|document| document.as_part());
        part.map(|part| part.document()).ok_or_else(missing)
    }

    fn component_document(&self, assembly: DocumentId, step: u64) -> Option<DocumentId> {
        let owner = self.document(assembly)?;
        let folder = owner.path().and_then(Path::parent);
        let mut rows = owner.as_assembly()?.document().occurrences().iter();
        let row = rows.find(|row| row.session_id == step)?;
        self.state.find_open_by_reference(&row.component, folder)
    }

    /// The border of a picked item in the assembly. An origin plane has none, because an assembly
    /// does not draw its origin planes.
    pub(crate) fn component_outline(&mut self, item: &str) -> Result<Segments, WorkspaceError> {
        if origin_plane(item).is_some() {
            return Ok(Segments::new());
        }
        let assembly = self.picked_assembly()?;
        if !item.starts_with(COMPONENT) {
            let outline =
                |sketches: &EvaluatedPart, part: &PartDocument| sketches.item_outline(part, item);
            return self.state.read_sketch_owner(assembly, outline);
        }
        let (path, geometry) = component_path(item)?;
        let shown = self.shown_components()?;
        let mut lines = Segments::new();
        for placed in &shown {
            if placed.occurrence_path.starts_with(&path) {
                lines.extend(self.outline_below(assembly, placed, geometry)?);
            }
        }
        Ok(lines)
    }

    /// The border of one item of a placed part, or of all its bodies.
    pub(crate) fn outline_below(
        &self,
        assembly: DocumentId,
        placed: &EvaluatedOccurrence,
        geometry: Option<&str>,
    ) -> Result<Segments, WorkspaceError> {
        let part = self.part_below(assembly, &placed.occurrence_path)?;
        let bodies = (0..placed.bodies.len()).map(|index| format!("body/{index}"));
        let items = geometry.map_or_else(|| bodies.collect(), |item| vec![item.to_owned()]);
        let mut lines = Segments::new();
        for item in items {
            let border = placed.part.item_outline(part, &item)?;
            let border = border.iter();
            lines.extend(border.map(|ends| ends.map(|at| placed.point_in_assembly(at))));
        }
        Ok(lines)
    }

    /// Change a row of the Model Browser into the item that a selector of `kind` takes.
    pub(crate) fn component_row_item(
        &mut self,
        kind: SelectorKind,
        row: &str,
    ) -> Result<String, WorkspaceError> {
        if is_sketch_kind(kind) {
            let id = self.picked_assembly()?;
            let item =
                |sketches: &EvaluatedPart, part: &PartDocument| sketches.row_item(part, kind, row);
            return self.state.read_sketch_owner(id, item);
        }
        let takes_plane = matches!(kind, SelectorKind::Face | SelectorKind::WorkPlane);
        let is_component = component_path(row).is_ok_and(|(_, geometry)| geometry.is_none());
        if (takes_plane && origin_plane(row).is_some())
            || (kind == SelectorKind::Body && is_component)
        {
            return Ok(row.to_owned());
        }
        Err(refused(format!(
            "selected item {row:?}: expected an item for a {kind:?} selector"
        )))
    }

    /// A position on a selected plane of the active assembly, and its unit normal. The item is an
    /// origin plane or a planar face of a component.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.item_plane("origin/plane/xy").unwrap()[1], [0.0, 0.0, 1.0]);
    /// assert!(ws.item_plane("occurrence/1").is_err(), "a component is not a plane");
    /// ```
    pub fn item_plane(&mut self, item: &str) -> Result<[[f64; 3]; 2], WorkspaceError> {
        if let Some(normal) = origin_plane(item) {
            return Ok([[0.0; 3], normal]);
        }
        let shown = self.shown_components()?;
        placed_plane(&shown, item).ok_or_else(|| {
            let expected = "expected a planar face or an origin plane";
            refused(format!("selected plane {item:?}: {expected}"))
        })
    }
}

/// The plane of a selected face in the assembly; none when the item is not a planar face.
fn placed_plane(shown: &[EvaluatedOccurrence], item: &str) -> Option<[Point; 2]> {
    let (path, geometry) = component_path(item).ok()?;
    let key = geometry?.strip_prefix("face:")?;
    let placed = shown.iter().find(|it| it.occurrence_path == path)?;
    let [origin, _, _, normal] = face_frame(placed, key)?;
    let origin = placed.point_in_assembly(origin);
    Some([origin, placed.normal_in_assembly(normal)])
}

/// The origin and the two axes in the assembly of a planar face of a shown component.
pub(crate) fn component_face_axes(
    evaluated: &EvaluatedAssembly,
    item: &str,
) -> Result<[Point; 3], WorkspaceError> {
    let (path, geometry) = component_path(item)?;
    let mut placed = evaluated.occurrences().iter();
    let placed = placed.find(|it| it.occurrence_path == path);
    let key = geometry.and_then(|geometry| geometry.strip_prefix("face:"));
    let frame = placed.zip(key);
    let frame = frame.and_then(|(placed, key)| Some((placed, face_frame(placed, key)?)));
    let (placed, [origin, x, y, _]) = frame.ok_or_else(|| {
        refused(format!(
            "selected plane {item:?}: expected a planar face of a component"
        ))
    })?;
    let start = placed.point_in_assembly(origin);
    let along = |axis: Point| {
        let end = placed.point_in_assembly(std::array::from_fn(|i| origin[i] + axis[i]));
        std::array::from_fn(|i| end[i] - start[i])
    };
    Ok([start, along(x), along(y)])
}

/// An item of a sketch or of the origin of the assembly, and not of a component.
fn is_sketch_kind(kind: SelectorKind) -> bool {
    use SelectorKind::{Axis, Profile, SketchEntity, Vertex};
    matches!(kind, Axis | Profile | SketchEntity | Vertex)
}

fn unknown_pick(kind: SelectorKind) -> WorkspaceError {
    refused(format!(
        "pick of {kind:?} in an assembly: expected a component, a face, or an edge"
    ))
}

fn reach_of([start, along]: [Point; 2], at: Point) -> f64 {
    (0..3).map(|i| (at[i] - start[i]) * along[i]).sum()
}

fn origin_plane(item: &str) -> Option<Point> {
    let mut planes = ORIGIN_PLANES.iter();
    planes
        .find(|(name, _)| *name == item)
        .map(|(_, normal)| *normal)
}

fn component_text(path: &[u64]) -> String {
    let steps: Vec<String> = path.iter().map(u64::to_string).collect();
    format!("{COMPONENT}{}", steps.join("/"))
}

fn face_text(front: &FrontFace<'_>) -> String {
    let component = component_text(&front.placed.occurrence_path);
    format!("{component}/face:{}", front.face_key)
}

/// The occurrence numbers of an item, and its geometry in the part when it has one.
fn component_path(item: &str) -> Result<(Vec<u64>, Option<&str>), WorkspaceError> {
    let refusal = || {
        refused(format!(
            "selected item {item:?}: expected \"occurrence/<number>\""
        ))
    };
    let mut rest = item.strip_prefix(COMPONENT);
    let mut path = Vec::new();
    while let Some(text) = rest {
        let (step, tail) = text
            .split_once('/')
            .map_or((text, None), |(a, b)| (a, Some(b)));
        let Ok(step) = step.parse() else { break };
        path.push(step);
        rest = tail;
    }
    if path.is_empty() {
        return Err(refusal());
    }
    Ok((path, rest))
}

/// The plane of a face in its part: origin, two axes, and the outward normal.
fn face_frame(placed: &EvaluatedOccurrence, key: &str) -> Option<[Point; 4]> {
    placed.part.planar_face_frame(&key_bytes(key)?)
}

fn key_bytes(hex: &str) -> Option<Vec<u8>> {
    let digits = hex.as_bytes().chunks(2);
    let byte = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    digits.map(byte).collect()
}

fn refused(reason: String) -> WorkspaceError {
    WorkspaceError::Invalid(reason)
}

fn missing_part(path: &[u64]) -> WorkspaceError {
    refused(format!(
        "component {path:?}: expected the path of an open Part"
    ))
}

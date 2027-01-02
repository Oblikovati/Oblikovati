// SPDX-License-Identifier: GPL-2.0-only
//! Rows of the Model browser from the wire DTOs of the active document.

use super::{DesktopRuntime, ProjectionKey};
use oblikovati_api::wire::{BodyInfo, OccurrenceInfo, OccurrencesResult, Sketch3DInfo, SketchInfo};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId, FeatureReadKey};
use oblikovati_gui::{
    GuiBrowserBody, GuiBrowserFeature, GuiBrowserOccurrence, GuiBrowserRelationship,
    GuiBrowserSketch, GuiModelBrowser, GuiOccurrencePath, GuiSketchLineStyle,
    declarative::model_browser::BrowserFeatureRow,
};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

pub(super) fn features(rows: &[BrowserFeatureRow]) -> Vec<GuiBrowserFeature> {
    rows.iter()
        .map(|row| GuiBrowserFeature {
            id: DatumFeatureId(row.id.raw()),
            name: row.name.clone(),
            suppressed: row.suppressed,
            // The cause of a failure is more important than the size of the feature.
            extended: match row.healthy {
                true => row.extended_name.clone(),
                false => Some(row.health_summary.clone()),
            },
            kind: browser_kind(row.kind),
            problem: (!row.healthy).then(|| row.health_summary.clone()),
        })
        .collect()
}

/// The browser and its Find dialog use the names of a group of features, not of each command.
fn browser_kind(label: &'static str) -> &'static str {
    match label {
        "Extrude" => return "Extrusion",
        "Revolve" => return "Revolution",
        _ => {}
    }
    for group in ["Work Plane", "Work Axis", "Work Point"] {
        if label.starts_with(group) {
            return group;
        }
    }
    label
}

/// The 2D sketches with their identities, in document order.
pub(super) fn sketches(
    infos: Vec<(DocumentSketchId, SketchInfo)>,
    consumers: &SketchConsumers,
) -> Vec<GuiBrowserSketch> {
    let rows = infos.into_iter();
    rows.map(|(id, info)| sketch_row(id, info, consumers.get(&id).copied()))
        .collect()
}

fn sketch_row(
    id: DocumentSketchId,
    info: SketchInfo,
    consumed_by: Option<DatumFeatureId>,
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: info.name.clone(),
        visible: info.visible,
        consumed_by,
        line_style: line_style(&info),
        dimensions_shown: true,
        inspection: Ok(info),
    }
}

/// The first feature that uses each 2D or 3D sketch. The browser puts the sketch below it.
pub(super) type SketchConsumers = BTreeMap<DocumentSketchId, DatumFeatureId>;

type SpatialChildEntry = (DocumentSketchId, String);
type SpatialSketchEntry = (DocumentSketchId, bool, Vec<SpatialChildEntry>);

/// The 3D sketches with their identities and child surface-curve rows; both lists are in document order.
pub(super) fn spatial_sketches(
    infos: Vec<Sketch3DInfo>,
    entries: &[SpatialSketchEntry],
    consumers: &SketchConsumers,
) -> Vec<GuiBrowserSketch> {
    let mut rows = Vec::with_capacity(entries.len());
    for (info, (id, _, children)) in infos.into_iter().zip(entries) {
        let parent = spatial_sketch_row(*id, info, consumers.get(id).copied());
        let children = children
            .iter()
            .map(|(id, name)| spatial_child_browser_row(*id, name, &parent));
        let children: Vec<_> = children.collect();
        rows.push(parent);
        rows.extend(children);
    }
    rows
}

fn spatial_sketch_row(
    id: DocumentSketchId,
    info: Sketch3DInfo,
    consumed_by: Option<DatumFeatureId>,
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: info.name.clone(),
        visible: info.visible,
        consumed_by,
        line_style: GuiSketchLineStyle {
            color: hex_color(&info.color),
            ..GuiSketchLineStyle::default()
        },
        dimensions_shown: info.dimensions_visible,
        inspection: Ok(spatial_info(info)),
    }
}

/// A curve of a 3D sketch has its row at each place where the sketch has one.
fn spatial_child_browser_row(
    id: DocumentSketchId,
    name: &str,
    parent: &GuiBrowserSketch,
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: name.to_owned(),
        visible: parent.visible,
        consumed_by: parent.consumed_by,
        line_style: GuiSketchLineStyle::default(),
        dimensions_shown: false,
        inspection: Ok(child_info(name, parent)),
    }
}

fn child_info(name: &str, parent: &GuiBrowserSketch) -> SketchInfo {
    SketchInfo {
        name: name.to_owned(),
        plane: "3D".into(),
        visible: parent.visible,
        shared: parent.is_shared(),
        healthy: true,
        ..SketchInfo::default()
    }
}

/// The browser knows a 3D sketch by the plane "3D".
fn spatial_info(info: Sketch3DInfo) -> SketchInfo {
    SketchInfo {
        index: info.index,
        name: info.name,
        plane: "3D".into(),
        visible: info.visible,
        entity_count: info.entity_count,
        dof: info.dof,
        editing: info.editing,
        healthy: info.healthy,
        shared: info.shared,
        color: info.color,
        defer_updates: info.defer_updates,
        ..SketchInfo::default()
    }
}

fn line_style(info: &SketchInfo) -> GuiSketchLineStyle {
    GuiSketchLineStyle {
        color: hex_color(&info.color),
        line_type: (!info.line_type.is_empty()).then(|| info.line_type.clone()),
        weight: (info.line_weight > 0.0).then_some(info.line_weight as f32),
        scale: None,
    }
}

fn hex_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    let [_, red, green, blue] = value.to_be_bytes();
    Some([red, green, blue])
}

/// Put each body below Solid Bodies, Surface Bodies, or Curve Bodies.
pub(super) fn sort_bodies(browser: &mut GuiModelBrowser, infos: Vec<BodyInfo>) {
    for info in infos {
        let group = match (info.solid, info.faces) {
            (true, _) => &mut browser.bodies,
            (false, 0) => &mut browser.curve_bodies,
            (false, _) => &mut browser.surface_bodies,
        };
        group.push(body(info));
    }
}

fn body(info: BodyInfo) -> GuiBrowserBody {
    GuiBrowserBody {
        name: info.name,
        feature: DatumFeatureId(info.feature_id),
        key: info.key,
        index: info.index,
        visible: info.visible,
        faces: usize::try_from(info.faces).unwrap_or(0),
        appearance: info.style,
        physical: None,
    }
}

/// A constraint or a joint of the open assembly.
pub(super) type Relationship = (GuiBrowserRelationship, [u64; 2]);

/// Each component shows its relationships below its row, as the Relationships folder does for all.
pub(super) fn occurrences(
    key: &ProjectionKey,
    placed: Option<OccurrencesResult>,
    relationships: &[Relationship],
) -> Vec<GuiBrowserOccurrence> {
    let placed = placed.and_then(|result| result.occurrences);
    let placed = placed.unwrap_or_default();
    let ids: Vec<u64> = placed.iter().map(|info| info.id).collect();
    let mut rows = level(key, &Vec::new(), placed);
    for (row, id) in rows.iter_mut().zip(ids) {
        let own = relationships
            .iter()
            .filter(|(_, sides)| sides.contains(&id));
        row.relationships = own.map(|own| seen_from(id, own)).collect();
    }
    rows
}

/// The row below a component knows the component on the other side; 0 is the assembly.
fn seen_from(component: u64, (row, sides): &Relationship) -> GuiBrowserRelationship {
    let other = sides.iter().find(|side| **side != component && **side != 0);
    GuiBrowserRelationship {
        other_half: other.copied(),
        ..row.clone()
    }
}

/// The API gives no structure and no document of a component, thus they come from the workspace.
pub(super) fn show_facts(
    rows: &mut [GuiBrowserOccurrence],
    structures: Vec<[String; 2]>,
    documents: Vec<[String; 2]>,
) {
    let facts = structures.into_iter().zip(documents);
    for (row, ([default, own], [state, file])) in rows.iter_mut().zip(facts) {
        row.bom_default = default;
        row.bom_override = own;
        row.model_state = state;
        row.file = file;
    }
}

/// `Default (Purchased)`, or the own structure of the component.
pub(in crate::runtime) fn structure_text([default, own]: &[String; 2]) -> String {
    let word = if own.is_empty() { default } else { own };
    let mut letters = word.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    let word: String = first.into_iter().chain(letters).collect();
    match own.is_empty() {
        true => format!("Default ({word})"),
        false => word,
    }
}

/// Each component of the assembly as a selected item, with the path of its row.
pub(super) fn component_items(
    key: &ProjectionKey,
    placed: Option<&OccurrencesResult>,
) -> Vec<(String, GuiOccurrencePath)> {
    let placed = placed.and_then(|result| result.occurrences.as_deref());
    let rows = placed.unwrap_or_default().iter().enumerate();
    let step = |ordinal| vec![(key.document.raw(), key.generation, ordinal)];
    rows.map(|(ordinal, row)| (format!("occurrence/{}", row.id), step(ordinal)))
        .collect()
}

/// The API does not tell the document of a nested component. Thus each step of the path names
/// the open assembly, and the ordinals make the path unique.
fn level(
    key: &ProjectionKey,
    owner: &GuiOccurrencePath,
    placed: Vec<OccurrenceInfo>,
) -> Vec<GuiBrowserOccurrence> {
    placed
        .into_iter()
        .enumerate()
        .map(|(ordinal, mut info)| {
            let mut path = owner.clone();
            path.push((key.document.raw(), key.generation, ordinal));
            let children = level(key, &path, info.children.take().unwrap_or_default());
            occurrence(path, info, children)
        })
        .collect()
}

type Row = GuiBrowserOccurrence;

fn occurrence(path: GuiOccurrencePath, info: OccurrenceInfo, children: Vec<Row>) -> Row {
    Row {
        path,
        component: component_name(&info.name).to_owned(),
        name: info.name,
        suppressed: info.suppressed,
        hidden: !info.visible,
        disabled: !info.enabled,
        grounded: info.grounded,
        virtual_: info.virtual_,
        children,
        ..Row::default()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The consumer of each sketch of the active part, 2D and 3D in the same way.
    /// The view validates each consumer, thus only a feature with a row is permitted.
    pub(super) fn sketch_consumers(&self, rows: &[GuiBrowserFeature]) -> SketchConsumers {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let mut consumers = SketchConsumers::new();
        for feature in part.map_or(&[][..], |part| part.document().features().features()) {
            for key in feature.reads().keys() {
                if let FeatureReadKey::Sketch(sketch) = *key {
                    let first = consumers.entry(DocumentSketchId(sketch));
                    first.or_insert(DatumFeatureId(feature.id().0));
                }
            }
        }
        consumers.retain(|_, feature| rows.iter().any(|row| row.id == *feature));
        consumers
    }

    /// Populate each top-level occurrence row with the unsuppressed UCS features of its part (#4433).
    pub(super) fn populate_occurrence_ucs(&self, rows: &mut [GuiBrowserOccurrence]) {
        let Some(asm) = self
            .workspace
            .active_document()
            .and_then(|doc| doc.as_assembly())
        else {
            return;
        };
        let occs = asm.document().occurrences();
        for (row, occ) in rows.iter_mut().zip(occs) {
            row.ucs = self.occurrence_ucs_rows(occ.session_id);
        }
    }

    fn occurrence_ucs_rows(&self, occurrence: u64) -> Vec<(DatumFeatureId, String)> {
        let Ok(Some(doc_id)) = self.workspace.document_of_component(occurrence) else {
            return Vec::new();
        };
        let Some(part) = self
            .workspace
            .documents()
            .get(&doc_id)
            .and_then(|doc| doc.as_part())
        else {
            return Vec::new();
        };
        part.document()
            .features()
            .features()
            .iter()
            .filter(|f| !f.suppressed() && f.definition().kind() == "ucs")
            .map(|f| (DatumFeatureId(f.id().0), f.name().to_owned()))
            .collect()
    }
}

/// `Bolt:2` is the second placement of `Bolt`.
fn component_name(occurrence: &str) -> &str {
    match occurrence.rsplit_once(':') {
        Some((component, number)) if number.parse::<u32>().is_ok() => component,
        _ => occurrence,
    }
}

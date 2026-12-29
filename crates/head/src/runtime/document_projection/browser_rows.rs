// SPDX-License-Identifier: GPL-2.0-only
//! Rows of the Model browser from the wire DTOs of the active document.

use super::{DesktopRuntime, ProjectionKey};
use oblikovati_api::wire::{BodyInfo, OccurrenceInfo, OccurrencesResult, Sketch3DInfo, SketchInfo};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{
    GuiBrowserBody, GuiBrowserFeature, GuiBrowserOccurrence, GuiBrowserRelationship,
    GuiBrowserSketch, GuiModelBrowser, GuiOccurrencePath, GuiSketchLineStyle,
    declarative::model_browser::BrowserFeatureRow,
};
use oblikovati_workspace::DocumentFiles;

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
            perf_summary: None,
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

const BLOCK_INSTANCE_CHILD_TAG: u64 = 1 << 62;

pub(super) type BlockInstanceChildEntry = (DocumentSketchId, String);

/// Stable synthetic browser row identity for one placed 2D sketch block instance.
pub(super) fn block_instance_row_id(sketch: DocumentSketchId, entity: u64) -> DocumentSketchId {
    DocumentSketchId(
        BLOCK_INSTANCE_CHILD_TAG | ((sketch.0 & 0x000F_FFFF) << 24) | (entity & 0x00FF_FFFF),
    )
}

/// Build `(row_id, "Def:Ordinal")` entries for all placed block instances of one 2D sketch.
pub(super) fn block_instance_entries<'a>(
    sketch_id: DocumentSketchId,
    instances: impl IntoIterator<Item = (u64, &'a str, Option<u64>)>,
) -> Vec<BlockInstanceChildEntry> {
    let mut per_def: std::collections::BTreeMap<&'a str, u64> = std::collections::BTreeMap::new();
    instances
        .into_iter()
        .map(|(entity_id, def, ordinal)| {
            let next = per_def.entry(def).or_insert(0);
            *next += 1;
            let ord = ordinal.unwrap_or(*next);
            (
                block_instance_row_id(sketch_id, entity_id),
                format!("{def}:{ord}"),
            )
        })
        .collect()
}

/// The 2D sketches with their identities and placed block-instance rows, in document order.
pub(super) fn sketches(
    infos: Vec<(DocumentSketchId, SketchInfo, Vec<BlockInstanceChildEntry>)>,
    features: &[GuiBrowserFeature],
) -> Vec<GuiBrowserSketch> {
    let mut rows = Vec::with_capacity(infos.len());
    for (id, info, block_children) in infos {
        let (visible, plane) = (info.visible, info.plane.clone());
        rows.push(sketch_row(id, info, features));
        for (child_id, child_name) in block_children {
            rows.push(block_instance_browser_row(
                child_id,
                &child_name,
                &plane,
                visible,
            ));
        }
    }
    rows
}

fn sketch_row(
    id: DocumentSketchId,
    info: SketchInfo,
    features: &[GuiBrowserFeature],
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: info.name.clone(),
        visible: info.visible,
        consumed_by: consumer(&info, features),
        line_style: line_style(&info),
        dimensions_shown: true,
        inspection: Ok(info),
    }
}

fn block_instance_browser_row(
    id: DocumentSketchId,
    name: &str,
    plane: &str,
    visible: bool,
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: name.to_owned(),
        visible,
        consumed_by: None,
        line_style: GuiSketchLineStyle::default(),
        dimensions_shown: false,
        inspection: Ok(block_instance_sketch_info(name, plane, visible)),
    }
}

fn block_instance_sketch_info(name: &str, plane: &str, visible: bool) -> SketchInfo {
    SketchInfo {
        name: name.to_owned(),
        plane: plane.to_owned(),
        visible,
        healthy: true,
        ..SketchInfo::default()
    }
}

type SpatialChildEntry = (DocumentSketchId, String);
type SpatialSketchEntry = (DocumentSketchId, bool, Vec<SpatialChildEntry>);

/// The 3D sketches with their identities and child surface-curve rows; both lists are in document order.
pub(super) fn spatial_sketches(
    infos: Vec<Sketch3DInfo>,
    entries: &[SpatialSketchEntry],
) -> Vec<GuiBrowserSketch> {
    let mut rows = Vec::with_capacity(entries.len());
    for (info, (id, _, children)) in infos.into_iter().zip(entries) {
        let visible = info.visible;
        rows.push(spatial_sketch_row(*id, info));
        for (child_id, child_name) in children {
            rows.push(spatial_child_browser_row(*child_id, child_name, visible));
        }
    }
    rows
}

fn spatial_sketch_row(id: DocumentSketchId, info: Sketch3DInfo) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id,
        name: info.name.clone(),
        visible: info.visible,
        consumed_by: None,
        line_style: GuiSketchLineStyle {
            color: hex_color(&info.color),
            ..GuiSketchLineStyle::default()
        },
        dimensions_shown: info.dimensions_visible,
        inspection: Ok(spatial_info(info)),
    }
}

fn spatial_child_browser_row(id: DocumentSketchId, name: &str, visible: bool) -> GuiBrowserSketch {
    let info = SketchInfo {
        name: name.to_owned(),
        plane: "3D".into(),
        visible,
        healthy: true,
        ..SketchInfo::default()
    };
    GuiBrowserSketch {
        id,
        name: name.to_owned(),
        visible,
        consumed_by: None,
        line_style: GuiSketchLineStyle::default(),
        dimensions_shown: false,
        inspection: Ok(info),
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

/// A shared sketch stays at the top level although a feature uses it.
fn consumer(info: &SketchInfo, features: &[GuiBrowserFeature]) -> Option<DatumFeatureId> {
    if info.shared || info.owned_by.is_empty() {
        return None;
    }
    let owner = features.iter().find(|row| row.name == info.owned_by)?;
    Some(owner.id)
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

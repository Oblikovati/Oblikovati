// SPDX-License-Identifier: GPL-2.0-only
//! The names of the picks in the selection fields of the open panel (#4405).
//!
//! A pick is a reference key. The user knows the name of its feature from the Model Browser.

use super::{DesktopRuntime, part_panel_picks::selector_fields};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{ComponentItem, GeometryKind, ModelItem};
use oblikovati_gui::{GuiBrowserOccurrence, GuiModelBrowser, GuiOccurrencePath};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

/// The mark before the name of a picked view in a drawing panel: `view:VIEW:2`.
const DRAWING_VIEW: &str = "view:";

/// The picks of each field that has one.
type FieldPicks = BTreeMap<String, Vec<String>>;

/// What the names in the panel came from. A document that changes can give a feature a new name.
#[derive(Default, PartialEq)]
pub(super) struct NamedPicks {
    picks: FieldPicks,
    generation: Option<u64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the open panel the names of its picks when they are different from the last frame.
    pub(super) fn name_panel_picks(&mut self) {
        let document = self.workspace.active_document();
        let now = NamedPicks {
            generation: document.map(|document| document.generation()),
            picks: self.panel_picks(),
        };
        if now == self.frame.named_picks {
            return;
        }
        let names = self.names_of_picks(&now.picks);
        self.note_free_boundaries();
        self.note_query_inputs(now.picks.values().flatten());
        self.shell.property_panel_mut().show_pick_names(names);
        self.frame.named_picks = now;
    }

    fn panel_picks(&self) -> FieldPicks {
        let spec = self.shell.property_panel().active_spec();
        let fields = spec.map(selector_fields).unwrap_or_default();
        let picks = fields.into_iter().map(|field| {
            let items = self.selected_items(&field.id);
            (field.id, items)
        });
        picks.filter(|(_, items)| !items.is_empty()).collect()
    }

    fn names_of_picks(&mut self, picks: &FieldPicks) -> FieldPicks {
        if picks.is_empty() {
            return FieldPicks::new();
        }
        // Without the bodies the field still shows the kind of each pick.
        let bodies = self.listed_bodies().unwrap_or_default();
        self.refresh_document_projection();
        let projection = &self.frame.projection;
        let known = KnownNames {
            bodies: &bodies,
            browser: projection.browser(),
            components: projection.components(),
        };
        let named = |items: &Vec<String>| items.iter().map(|item| known.of(item)).collect();
        let picks = picks.iter();
        picks
            .map(|(id, items)| (id.clone(), named(items)))
            .collect()
    }
}

struct KnownNames<'a> {
    bodies: &'a [BodyInfo],
    browser: Option<&'a GuiModelBrowser>,
    components: &'a [(String, GuiOccurrencePath)],
}

impl KnownNames<'_> {
    fn of(&self, item: &str) -> String {
        match ModelItem::of(item) {
            ModelItem::Origin(origin) => origin.label().to_owned(),
            ModelItem::FeatureRow(id) => self.feature(id),
            ModelItem::WorkFeature(_, id) => self.feature(id),
            ModelItem::SketchRow(id) => self.sketch(id),
            ModelItem::Geometry(it) => self.geometry((it.kind, it.key)),
            ModelItem::Component(path, part) => self.component(&path, part),
            ModelItem::Other(text) => self.other(text),
        }
    }

    fn feature(&self, id: u64) -> String {
        let mut rows = self.browser.into_iter().flat_map(|it| &it.features);
        let row = rows.find(|row| row.id.0 == id);
        row.map_or_else(|| format!("Feature {id}"), |row| row.name.clone())
    }

    fn sketch(&self, id: u64) -> String {
        let mut rows = self.browser.into_iter().flat_map(|it| &it.sketches);
        let row = rows.find(|row| row.id.0 == id);
        row.map_or_else(|| format!("Sketch {id}"), |row| row.name.clone())
    }

    /// The name of the owner is sufficient for its only edge or face.
    fn geometry(&self, geometry: (GeometryKind, &str)) -> String {
        let kind = kind_word(geometry.0);
        let mut bodies = self.bodies.iter();
        let found = bodies.find_map(|body| Some((body, place_in(body, geometry)?)));
        match found {
            None => kind.to_owned(),
            Some((body, None)) => owner_name(body),
            Some((body, Some(number))) => format!("{}: {kind} {number}", owner_name(body)),
        }
    }

    fn component(&self, path: &[u64], part: Option<ComponentItem<'_>>) -> String {
        let name = self.component_name(path);
        let name = name.unwrap_or_else(|| "Component".to_owned());
        match part {
            None => name,
            Some(ComponentItem::Origin(origin)) => format!("{name}: {}", origin.label()),
            Some(ComponentItem::Geometry(it)) => format!("{name}: {}", kind_word(it.kind)),
            Some(ComponentItem::Other(text)) => format!("{name}: {}", self.other(text)),
        }
    }

    fn component_name(&self, path: &[u64]) -> Option<String> {
        let steps: Vec<_> = path.iter().map(u64::to_string).collect();
        let item = format!("{}{}", ModelItem::COMPONENT_PREFIX, steps.join("/"));
        let (_, row) = self.components.iter().find(|(it, _)| *it == item)?;
        name_in_tree(&self.browser?.occurrences, row)
    }

    /// `body/2`, a view of a drawing, and the parts of a sketch: `sketch:4/profile/0`.
    fn other(&self, text: &str) -> String {
        if let Some(index) = text.strip_prefix("body/") {
            let mut bodies = self.bodies.iter();
            let body = bodies.find(|body| body.index.to_string() == index);
            return body.map_or_else(|| text.to_owned(), owner_name);
        }
        if let Some(view) = text.strip_prefix(DRAWING_VIEW) {
            return view.to_owned();
        }
        let part = self.part_of_sketch(text);
        part.or_else(|| self.iso_curve(text))
            .or_else(|| self.bare_key(text))
            .unwrap_or_else(|| unknown_name(text))
    }

    /// `iso:u:0.5:<face key>`, a curve inside a surface.
    fn iso_curve(&self, text: &str) -> Option<String> {
        let (direction, rest) = text.strip_prefix("iso:")?.split_once(':')?;
        let (at, face) = rest.split_once(':')?;
        let surface = self.geometry((GeometryKind::Face, face));
        let direction = direction.to_uppercase();
        Some(format!("{surface}: Isoparametric {direction} {at}"))
    }

    /// Some features keep the key of an edge, a face, or a body without its kind.
    fn bare_key(&self, key: &str) -> Option<String> {
        let kinds = [GeometryKind::Edge, GeometryKind::Face, GeometryKind::Body];
        let mut parts = kinds.map(|kind| (kind, key)).into_iter();
        let is_known =
            |it: &(GeometryKind, &str)| self.bodies.iter().any(|b| place_in(b, *it).is_some());
        parts.find(is_known).map(|part| self.geometry(part))
    }

    fn part_of_sketch(&self, text: &str) -> Option<String> {
        let (sketch, part) = text.strip_prefix("sketch:")?.split_once('/')?;
        let (kind, number) = part.split_once('/')?;
        let number: u64 = number.parse().ok()?;
        let name = self.sketch(sketch.parse().ok()?);
        Some(match kind {
            "profile" => format!("{name}: Profile {}", number + 1),
            "entity" => format!("{name}: Curve {number}"),
            _ => format!("{name}: {kind} {number}"),
        })
    }
}

/// An open feature can hold the key of an item that it changed itself, and then no body of the part
/// has this key. The digits of a key tell nothing to the user, and their long line moved the fields
/// of Move Bodies out of the panel (#4405).
fn unknown_name(text: &str) -> String {
    /// No name that a user gives is as long as the shortest key.
    const KEY_DIGITS: usize = 32;
    let is_key = text.len() >= KEY_DIGITS && text.bytes().all(|digit| digit.is_ascii_hexdigit());
    if is_key { "Geometry" } else { text }.to_owned()
}

fn name_in_tree(rows: &[GuiBrowserOccurrence], path: &GuiOccurrencePath) -> Option<String> {
    let mut rows = rows.iter();
    rows.find_map(|row| match row.path == *path {
        true => Some(row.name.clone()),
        false => name_in_tree(&row.children, path),
    })
}

fn owner_name(body: &BodyInfo) -> String {
    match body.feature_name.is_empty() {
        true => body.name.clone(),
        false => body.feature_name.clone(),
    }
}

/// The number of an edge or a face in its body; `None` inside when the body has no other one.
fn place_in(body: &BodyInfo, (kind, picked): (GeometryKind, &str)) -> Option<Option<usize>> {
    let keys = match kind {
        GeometryKind::Face => body.face_keys.as_deref()?,
        GeometryKind::Edge => body.edge_keys.as_deref()?,
        GeometryKind::Body => return (body.key == picked).then_some(None),
        GeometryKind::Vertex => return None,
    };
    let at = keys.iter().position(|key| key == picked)?;
    Some((keys.len() > 1).then_some(at + 1))
}

const fn kind_word(kind: GeometryKind) -> &'static str {
    match kind {
        GeometryKind::Face => "Face",
        GeometryKind::Edge => "Edge",
        GeometryKind::Vertex => "Vertex",
        GeometryKind::Body => "Body",
    }
}

#[cfg(test)]
#[path = "pick_names_tests.rs"]
mod tests;

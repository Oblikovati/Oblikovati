// SPDX-License-Identifier: GPL-2.0-only
//! The selections of a panel as the references of the API.
//!
//! A selection item is a reference key (`face:<hex>`, `edge:<hex>`, or only the hex digits), a
//! position (`body/0/face/3`), a sketch (`sketch:2/profile/1`), or a datum (`origin/axis/z`).
use super::PanelInput;
use crate::{
    feature::{sketch_sweep::planar_sweep_paths, work_axis::WorkAxisReference},
    features::wire_helpers::{
        ResolvedPlaneRef, axis_ref,
        dto::{decode_wire_ref, resolve_body_selector},
        resolve_origin_or_work_plane,
    },
    kernel::{NamedSolid, body_queries::hex_key},
    sketch::SketchEntityId,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::{Value, json};

const SKETCH_ITEM: &str = "sketch:<id>, sketch:<id>/profile/<n>, or sketch:<id>/entity/<n>";

/// A sketch of a selection: its identity, and the index that an API request needs (#4437).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PickedSketch {
    pub(crate) id: DocumentSketchId,
    pub(crate) index: i64,
}

/// A sketch, or one item of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SketchPick {
    pub(crate) sketch: PickedSketch,
    pub(crate) item: Option<(String, u64)>,
}

/// What a tool changes: one body, or faces of a body, as reference keys.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TargetPick {
    Body(String),
    Faces(Vec<String>),
}

/// A line in space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PickedAxis {
    pub(crate) origin: [f64; 3],
    pub(crate) direction: [f64; 3],
}

fn is_plane(item: &str) -> bool {
    item.starts_with("plane/") || item.starts_with("origin/plane/")
}

impl PanelInput<'_> {
    pub(crate) fn picks(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        match self.value(id)? {
            PanelValue::Selection(items) => Ok(items),
            _ => Err(self.refuse(id, "a selection")),
        }
    }

    /// The only item of a selection, or nothing.
    pub(crate) fn optional_pick(
        &mut self,
        id: &'static str,
    ) -> Result<Option<String>, DomainError> {
        let mut items = self.picks(id)?;
        match items.len() {
            0 | 1 => Ok(items.pop()),
            count => Err(self.refuse(id, format!("one selected item, got {count}"))),
        }
    }

    pub(crate) fn single_pick(&mut self, id: &'static str) -> Result<String, DomainError> {
        let item = self.optional_pick(id)?;
        item.ok_or_else(|| self.refuse(id, "one selected item"))
    }

    pub(crate) fn required_picks(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.picks(id)?;
        match items.is_empty() {
            true => Err(self.refuse(id, "at least one selected item")),
            false => Ok(items),
        }
    }

    pub(crate) fn faces(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.required_picks(id)?;
        let mut keys = items.iter().map(|item| self.face_key(id, item));
        keys.by_ref().collect()
    }

    pub(crate) fn edges(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        let items = self.required_picks(id)?;
        let mut keys = items.iter().map(|item| self.entity_key(id, item, "edge"));
        keys.by_ref().collect()
    }

    pub(crate) fn face_key(&self, id: &str, item: &str) -> Result<String, DomainError> {
        self.entity_key(id, item, "face")
    }

    pub(crate) fn body_or_faces(&mut self, id: &'static str) -> Result<TargetPick, DomainError> {
        let is_face = |item: &String| item.starts_with("face:") || item.contains("/face/");
        if self.required_picks(id)?.iter().any(is_face) {
            return self.faces(id).map(TargetPick::Faces);
        }
        match self.bodies(id)?.as_slice() {
            [body] => Ok(TargetPick::Body(hex_key(body))),
            _ => Err(self.refuse(id, "one body, or faces of one body")),
        }
    }

    /// A plane keeps its reference (`plane/4`, `origin/plane/xy`); a planar face becomes its key.
    pub(crate) fn plane_ref(&mut self, id: &'static str) -> Result<String, DomainError> {
        let item = self.single_pick(id)?;
        match is_plane(&item) {
            true => Ok(item),
            false => self.face_key(id, &item),
        }
    }

    /// A plane that the feature follows; a planar face is not possible, because it has no link.
    pub(crate) fn work_plane_ref(&mut self, id: &'static str) -> Result<String, DomainError> {
        let item = self.single_pick(id)?;
        match is_plane(&item) {
            true => Ok(item),
            false => Err(self.refuse(id, "a work plane or an origin plane")),
        }
    }

    /// The normal of a plane that [`Self::plane_ref`] made.
    pub(crate) fn plane_normal(&self, id: &str, plane: &str) -> Result<[f64; 3], DomainError> {
        if is_plane(plane) {
            return match resolve_origin_or_work_plane(self.doc, plane, id)? {
                ResolvedPlaneRef::Origin(origin) => Ok(origin.frame().1),
                ResolvedPlaneRef::WorkPlane(plane) => Ok(self.part.datum_plane(plane)?.normal()),
            };
        }
        let key = decode_wire_ref(plane, id)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let mut bodies = self.part.evaluation().ordered_bodies();
        let normal = bodies.find_map(|body| body.face_plane(scope, guid, &key).ok());
        let normal = normal.map(|plane| plane.normal());
        normal.ok_or_else(|| self.refuse(id, "a planar face or a plane"))
    }

    pub(super) fn entity_key(
        &self,
        id: &str,
        item: &str,
        kind: &str,
    ) -> Result<String, DomainError> {
        let item = item.trim();
        if let Some(position) = item.strip_prefix("body/") {
            return self.key_at(id, position, kind);
        }
        let key = item.strip_prefix(&format!("{kind}:")).unwrap_or(item);
        decode_wire_ref(key, id).map(|key| hex_key(&key))
    }

    fn key_at(&self, id: &str, position: &str, kind: &str) -> Result<String, DomainError> {
        let refuse = || self.refuse(id, format!("body/<n>/{kind}/<n> of an existing {kind}"));
        let (body, entity) = position
            .split_once(&format!("/{kind}/"))
            .ok_or_else(refuse)?;
        let body: usize = body.parse().map_err(|_| refuse())?;
        let entity: usize = entity.parse().map_err(|_| refuse())?;
        let body = self.part.evaluation().ordered_bodies().nth(body);
        let keys = self.entity_keys(id, body.ok_or_else(refuse)?, kind)?;
        keys.get(entity).map(|key| hex_key(key)).ok_or_else(refuse)
    }

    fn entity_keys(
        &self,
        id: &str,
        body: &NamedSolid,
        kind: &str,
    ) -> Result<Vec<Vec<u8>>, DomainError> {
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let keys = match kind {
            "face" => body.face_reference_keys(scope, guid),
            _ => body.edge_reference_keys(scope, guid),
        };
        keys.map_err(|cause| self.refuse(id, cause))
    }

    /// The reference keys of the selected bodies.
    pub(crate) fn bodies(&mut self, id: &'static str) -> Result<Vec<Vec<u8>>, DomainError> {
        let items = self.required_picks(id)?;
        let keys = items.iter();
        keys.map(|item| resolve_body_selector(self.part, item, id))
            .collect()
    }

    /// The references of the selected bodies for a request; no selection is an empty list.
    pub(crate) fn body_keys(&mut self, id: &'static str) -> Result<Vec<String>, DomainError> {
        if self.picks(id)?.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.bodies(id)?.iter().map(|key| hex_key(key)).collect())
    }

    pub(crate) fn single_body(&mut self, id: &'static str) -> Result<Vec<u8>, DomainError> {
        self.single_pick(id)?;
        Ok(self.bodies(id)?.remove(0))
    }

    /// The position of each selected body in the part.
    pub(crate) fn body_indices(&mut self, id: &'static str) -> Result<Vec<usize>, DomainError> {
        let keys = self.bodies(id)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let position = |key: &Vec<u8>| {
            let mut bodies = self.part.evaluation().ordered_bodies();
            let is_key = |body: &NamedSolid| {
                let own = body.body_reference_key(scope, guid);
                own.is_ok_and(|own| own == key.as_slice())
            };
            let index = bodies.position(is_key);
            index.ok_or_else(|| self.refuse(id, "a body that is in the part now"))
        };
        keys.iter().map(position).collect()
    }

    pub(crate) fn body_index(&mut self, id: &'static str) -> Result<usize, DomainError> {
        self.single_pick(id)?;
        Ok(self.body_indices(id)?[0])
    }

    /// The numbers of the features that a pattern or a mirror copies.
    ///
    /// A body stands for the feature that made it.
    pub(crate) fn source_features(&mut self, id: &'static str) -> Result<Value, DomainError> {
        let items = self.required_picks(id)?;
        let sources = items.iter().map(|item| self.source_feature(id, item));
        let sources: Result<Vec<u64>, DomainError> = sources.collect();
        Ok(json!(sources?))
    }

    fn source_feature(&self, id: &str, item: &str) -> Result<u64, DomainError> {
        let expected = "feature:<id>, body:<feature id>, body/<n>, or a feature name";
        let refuse = || self.refuse(id, expected);
        if let Some(index) = item.strip_prefix("body/") {
            let index: usize = index.parse().map_err(|_| refuse())?;
            return self
                .part
                .live_body_slots()
                .get(index)
                .map(|s| s.0.0)
                .ok_or_else(refuse);
        }
        self.unique_feature_id(item).ok_or_else(refuse)
    }

    fn unique_feature_id(&self, item: &str) -> Option<u64> {
        let number = item
            .strip_prefix("feature:")
            .or_else(|| item.strip_prefix("body:"));
        let mut same = self
            .doc
            .features()
            .features()
            .iter()
            .filter(|f| match number {
                Some(number) => number.parse() == Ok(f.id().0),
                None => f.name() == item,
            });
        match (same.next(), same.next()) {
            (Some(only), None) => Some(only.id().0),
            _ => None,
        }
    }

    /// One item of a sketch. A selection with no item means the only sketch of the part.
    pub(crate) fn sketch_picks(
        &mut self,
        id: &'static str,
    ) -> Result<Vec<SketchPick>, DomainError> {
        let items = self.picks(id)?;
        if items.is_empty() {
            return self.only_sketch(id).map(|pick| vec![pick]);
        }
        let picks = items.iter();
        picks.map(|item| self.sketch_pick(id, item)).collect()
    }

    fn only_sketch(&self, id: &str) -> Result<SketchPick, DomainError> {
        match self.doc.sketches().sketches() {
            [only] => Ok(SketchPick {
                sketch: self.picked_sketch(id, only.id())?,
                item: None,
            }),
            all => {
                let expected = format!("a selected sketch; the part has {}", all.len());
                Err(self.refuse(id, expected))
            }
        }
    }

    fn picked_sketch(
        &self,
        field: &str,
        id: DocumentSketchId,
    ) -> Result<PickedSketch, DomainError> {
        let index = self.doc.sketches().path_index(id);
        let index = index.map_err(|cause| self.refuse(field, cause))?;
        Ok(PickedSketch { id, index })
    }

    pub(super) fn sketch_pick(&self, id: &str, item: &str) -> Result<SketchPick, DomainError> {
        let refuse = || self.refuse(id, SKETCH_ITEM);
        let text = item.trim().strip_prefix("sketch:").ok_or_else(refuse)?;
        let mut parts = text.splitn(3, '/');
        let sketch = parts.next().and_then(|text| text.parse().ok());
        let sketch = self.picked_sketch(id, DocumentSketchId(sketch.ok_or_else(refuse)?))?;
        let item = match (parts.next(), parts.next()) {
            (None, _) => None,
            (Some(kind), Some(number)) => {
                Some((kind.to_owned(), number.parse().map_err(|_| refuse())?))
            }
            _ => return Err(refuse()),
        };
        Ok(SketchPick { sketch, item })
    }

    /// The sketch and the profile numbers of a selection; all profiles are in one sketch.
    pub(crate) fn profiles(
        &mut self,
        id: &'static str,
    ) -> Result<(PickedSketch, Vec<u64>), DomainError> {
        let picks = self.sketch_picks(id)?;
        let sketch = picks[0].sketch;
        if picks.iter().any(|pick| pick.sketch != sketch) {
            return Err(self.refuse(id, "profiles of one sketch"));
        }
        let number = |pick: &SketchPick| match &pick.item {
            None => Ok(0),
            Some((kind, number)) if kind == "profile" => Ok(*number),
            Some(_) => Err(self.refuse(id, "a profile, not another sketch item")),
        };
        let profiles: Result<Vec<u64>, DomainError> = picks.iter().map(number).collect();
        Ok((sketch, profiles?))
    }

    pub(crate) fn profile(&mut self, id: &'static str) -> Result<(PickedSketch, u64), DomainError> {
        match self.profiles(id)? {
            (sketch, profiles) if profiles.len() == 1 => Ok((sketch, profiles[0])),
            (_, profiles) => {
                let expected = format!("one profile, got {}", profiles.len());
                Err(self.refuse(id, expected))
            }
        }
    }

    /// The sketch, the name of the argument, and the number of a profile or of a text.
    pub(crate) fn profile_or_text(
        &mut self,
        id: &'static str,
    ) -> Result<(PickedSketch, &'static str, u64), DomainError> {
        let picks = self.sketch_picks(id)?;
        if let [SketchPick { sketch, item }] = picks.as_slice()
            && let Some((kind, number)) = item
            && kind == "entity"
        {
            return Ok((*sketch, "textEntity", *number));
        }
        let (sketch, profile) = self.profile(id)?;
        Ok((sketch, "profileIndex", profile))
    }

    /// The sketch and the number of the path that has all selected curves.
    pub(crate) fn sweep_paths(
        &mut self,
        id: &'static str,
    ) -> Result<Vec<(PickedSketch, usize)>, DomainError> {
        let picks = self.sketch_picks(id)?;
        let mut paths = Vec::with_capacity(picks.len());
        for pick in &picks {
            paths.push((pick.sketch, self.path_number(id, pick)?));
        }
        paths.dedup();
        Ok(paths)
    }

    pub(crate) fn sweep_path(
        &mut self,
        id: &'static str,
    ) -> Result<(PickedSketch, usize), DomainError> {
        self.required_picks(id)?;
        let paths = self.sweep_paths(id)?;
        match paths.as_slice() {
            [only] => Ok(*only),
            _ => Err(self.refuse(id, "curves of one path")),
        }
    }

    fn path_number(&self, id: &str, pick: &SketchPick) -> Result<usize, DomainError> {
        let Some((kind, number)) = &pick.item else {
            return Ok(0);
        };
        if kind != "entity" {
            return Err(self.refuse(id, "sketch:<id> or sketch:<id>/entity/<n>"));
        }
        let sketch = self.doc.sketches().get(pick.sketch.id);
        let sketch = sketch.map_err(|cause| self.refuse(id, cause))?;
        let curve = SketchEntityId(*number);
        let paths = planar_sweep_paths(sketch.geometry());
        let mut paths = paths.iter();
        let number = paths.position(|path| path.iter().any(|part| part.curve == curve));
        number.ok_or_else(|| self.refuse(id, "a curve that is a part of a path"))
    }

    /// The selected datum axis, or `default` when there is no selection.
    pub(crate) fn axis_or(
        &mut self,
        id: &'static str,
        default: &str,
    ) -> Result<PickedAxis, DomainError> {
        let item = self.optional_pick(id)?;
        let item = item.unwrap_or_else(|| default.to_owned());
        self.datum_axis(id, &item)
    }

    pub(crate) fn axis(&mut self, id: &'static str) -> Result<PickedAxis, DomainError> {
        let item = self.single_pick(id)?;
        self.datum_axis(id, &item)
    }

    fn datum_axis(&self, id: &str, item: &str) -> Result<PickedAxis, DomainError> {
        let at_origin = |direction| PickedAxis {
            origin: [0.0; 3],
            direction,
        };
        let feature = match axis_ref(item).map_err(|cause| self.refuse(id, cause))? {
            WorkAxisReference::OriginX => return Ok(at_origin([1.0, 0.0, 0.0])),
            WorkAxisReference::OriginY => return Ok(at_origin([0.0, 1.0, 0.0])),
            WorkAxisReference::OriginZ => return Ok(at_origin([0.0, 0.0, 1.0])),
            WorkAxisReference::Feature(feature) => feature,
        };
        let line = self.part.datum_axis(feature);
        let line = line.map_err(|cause| self.refuse(id, cause))?;
        Ok(PickedAxis {
            origin: line.origin(),
            direction: line.direction(),
        })
    }
}

/// Multiply a direction by a length.
pub(crate) fn along(direction: [f64; 3], length: f64) -> [f64; 3] {
    direction.map(|component| component * length)
}
